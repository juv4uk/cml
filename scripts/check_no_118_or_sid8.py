#!/usr/bin/env python3
"""Запобіжник: не дає повернутися до піна 11.8 і до 8-бітного носія SID8.

**Навіщо.** Власник заблокував підтримку 11.8 (2026-12-07): CML переведено на SENS
Contract 12.0, де `Sid8`/`Sens8`/`sid!`/`sens!` видалені, а плоский 8-бітний
реєстр замінено драбиною доменів. Без запобіжника наступний агент може непомітно
повернути або старий пін, або старий носій — обидва вже не мають сенсу.

**Дві перевірки, різної природи:**

1. **Піни — тверда заборона.** Жодне поле піна не може вказувати на ревізію
   11.8. Порушення = код 1, без допусків.

2. **Носій SID8 — храповик.** Код ще не мігровано: 8-бітні імена лишаються в
   місцях виклику, доки триває міграція. Тому перевірка не «нуль», а «не більше
   за базову лінію». Кожне зменшення базової лінії закріплюється — рахунок може
   лише падати.

   Заборона «нуль негайно» зробила б перевірку червоною з першого дня, а
   перевірка, що завжди червона, перестає читатися. Храповик блокує саме
   **повернення**, а не роботу.

Оновлення базової лінії — лише вниз, разом із комітом, який справді зменшив
рахунок. Підняти базову лінію означає дозволити регресію.
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Ревізії SENS, що несуть Contract 11.8. Додавати сюди можна, прибирати — ні:
# це список того, до чого повертатися заборонено.
FORBIDDEN_REVISIONS = {
    "d0787a40fcea36501747732aa61b6de19fe29c70",  # SENS 11.8
    "2986ad677b7f5f14378fce04630041c38be5ea48",  # проміжний 11.8-стан
}

PIN_FIELDS = re.compile(
    r"\((build-source-sha|supported-pin-sha|observed-current-sha|"
    r"sens-build-source-sha|observed-sens-sha|revision-sha)\s*[.\s]\s*\"([a-f0-9]{40})\""
)

# Храповик БЕЗ вписаних чисел: порівнюємо робоче дерево з HEAD.
#
# Перша редакція тримала базову лінію константою — і вона застаріла за години,
# бо код мігрують кілька агентів одночасно. Константа вимагала ручного
# оновлення після кожного чужого коміту й давала хибні тривоги.
#
# Тепер база — сам HEAD: перевірка падає, лише якщо **поточна зміна** додала
# вживань. Це саме те, що треба блокувати: не «скільки всього», а «чи не зросло
# від того, що було».
CARRIER_NAMES = ("sens::sid!", "sens::sens!", "Sid8", "Sens8")
CARRIER = {name: re.compile(re.escape(name)) for name in CARRIER_NAMES}


def count_in(text: str) -> dict[str, int]:
    return {name: len(pattern.findall(text)) for name, pattern in CARRIER.items()}


def head_counts() -> dict[str, int]:
    """Рахунок у HEAD — база для храповика."""
    totals = dict.fromkeys(CARRIER_NAMES, 0)
    listing = subprocess.run(
        ["git", "-C", str(ROOT), "ls-tree", "-r", "--name-only", "HEAD", "src", "tests"],
        capture_output=True, text=True,
    )
    for rel in listing.stdout.splitlines():
        if not rel.endswith(".rs"):
            continue
        blob = subprocess.run(["git", "-C", str(ROOT), "show", f"HEAD:{rel}"],
                              capture_output=True, text=True)
        for name, n in count_in(blob.stdout).items():
            totals[name] += n
    return totals


def scan_carrier() -> dict[str, int]:
    counts = dict.fromkeys(CARRIER_NAMES, 0)
    for base in ("src", "tests"):
        # Скануємо не лише Rust: заборонені ревізії живуть і в контрактах
        # (`.lisp`) та workflow. Перша редакція читала тільки `*.rs` — і
        # пропустила `(commit . 2986ad67…)` в `contracts/semantic-export-consumer.lisp`.
        for ext in ("*.rs", "*.lisp", "*.yml", "*.toml"):
            for path in (ROOT / base).rglob(ext):
                text = path.read_text(encoding="utf-8", errors="replace")
                for name, carrier in CARRIER.items():
                    counts[name] += len(carrier.findall(text))
    return counts


def main() -> int:
    problems: list[str] = []

    for name in ("upstream-revisions.lisp", "compatibility.lisp",
                 "contracts/upstream-machine-form-bridge.lisp"):
        path = ROOT / name
        if not path.exists():
            continue
        for match in PIN_FIELDS.finditer(path.read_text(encoding="utf-8")):
            field, sha = match.group(1), match.group(2)
            if sha in FORBIDDEN_REVISIONS:
                problems.append(f"{name}: {field} = {sha[:8]} — ревізія Contract 11.8 заборонена")

    # Заборонені ревізії — у ВСІХ кодових і конфігураційних файлах, не лише в
    # трьох пінових. Раніше перевірялись тільки `upstream-revisions.lisp`,
    # `compatibility.lisp` і міст — і пропустили `(commit . 2986ad67…)` у
    # `contracts/semantic-export-consumer.lisp`.
    #
    # Історичні заміри (`виміряно …`, дата в рядку) не рахуються: це provenance,
    # а не чинне посилання. Вони живуть у `.md`; у коді й контрактах — заборона.
    HISTORICAL = ("виміряно", "історичне", "historical", "11.8 мав")
    for base in ("src", "tests", "contracts", "scripts", ".github"):
        root = ROOT / base
        if not root.exists():
            continue
        for ext in ("*.rs", "*.lisp", "*.yml", "*.toml"):
            for path in root.rglob(ext):
                for lineno, line in enumerate(
                        path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
                    if any(mark in line for mark in HISTORICAL):
                        continue
                    for sha in FORBIDDEN_REVISIONS:
                        if sha in line:
                            problems.append(
                                f"{path.relative_to(ROOT)}:{lineno} — ревізія Contract 11.8 {sha[:8]}"
                            )

    # Узгодженість каналів ЗБІРКИ. `observed-current` сюди НЕ входить: він за
    # задумом стежить за верхівкою SENS і рухається окремо від піна збірки.
    # Перша редакція цієї перевірки вимагала рівності всіх шести полів — і дала
    # хибну тривогу, щойно `observed-current` законно зрушив уперед.
    BUILD_CHANNELS = ("build-source-sha", "supported-pin-sha",
                      "sens-build-source-sha", "revision-sha")
    declared: dict[str, str] = {}
    for name in ("upstream-revisions.lisp", "compatibility.lisp",
                 "contracts/upstream-machine-form-bridge.lisp"):
        path = ROOT / name
        if not path.exists():
            continue
        for match in PIN_FIELDS.finditer(path.read_text(encoding="utf-8")):
            if match.group(1) in BUILD_CHANNELS:
                declared[f"{name}:{match.group(1)}"] = match.group(2)
    unique = set(declared.values())
    if len(unique) > 1:
        problems.append(
            "канали збірки розходяться: "
            + ", ".join(f"{k}={v[:8]}" for k, v in sorted(declared.items()))
        )

    counts = scan_carrier()
    base = head_counts()
    for name, count in counts.items():
        if count > base[name]:
            problems.append(
                f"носій {name}: {count} > {base[name]} у HEAD — поточна зміна додала вживань"
            )

    print("заборонені ревізії перевірено:", len(FORBIDDEN_REVISIONS))
    for name, count in counts.items():
        print(f"  {name}: {count} (у HEAD {base[name]})")

    if not problems:
        print("OK: пін 11.8 не повернуто, носій SID8 не зріс")
        return 0

    print(f"\nПОРУШЕНЬ: {len(problems)}", file=sys.stderr)
    for p in problems:
        print(f"  {p}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
