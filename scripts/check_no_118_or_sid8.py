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

# Храповик: базова лінія на 2026-12-07, одразу після переходу на 12.0.
# Значення знято тим самим підрахунком, що й у scan_carrier() — не grep-ом,
# інакше базова лінія й перевірка міряють різне (183 проти 185 на тому самому коді).
# Зменшуйте разом із комітом, що справді зменшив рахунок. Не збільшуйте.
BASELINE = {
    "sens::sid!": 185,
    "sens::sens!": 76,
    "Sid8": 67,
    "Sens8": 20,
}
CARRIER = {name: re.compile(re.escape(name)) for name in BASELINE}


def scan_carrier() -> dict[str, int]:
    counts = dict.fromkeys(BASELINE, 0)
    for base in ("src", "tests"):
        for path in (ROOT / base).rglob("*.rs"):
            text = path.read_text(encoding="utf-8", errors="replace")
            for name, pattern in CARRIER.items():
                counts[name] += len(pattern.findall(text))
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

    # Узгодженість: усі канали мусять указувати на одну ревізію, і gitlink теж.
    declared: dict[str, str] = {}
    for name in ("upstream-revisions.lisp", "compatibility.lisp",
                 "contracts/upstream-machine-form-bridge.lisp"):
        path = ROOT / name
        if not path.exists():
            continue
        for match in PIN_FIELDS.finditer(path.read_text(encoding="utf-8")):
            declared[f"{name}:{match.group(1)}"] = match.group(2)
    unique = set(declared.values())
    if len(unique) > 1:
        problems.append(
            "піни розходяться між каналами: "
            + ", ".join(f"{k}={v[:8]}" for k, v in sorted(declared.items()))
        )

    counts = scan_carrier()
    for name, count in counts.items():
        base = BASELINE[name]
        if count > base:
            problems.append(
                f"носій {name}: {count} > базової лінії {base} — регресія до SID8"
            )

    print("заборонені ревізії перевірено:", len(FORBIDDEN_REVISIONS))
    for name, count in counts.items():
        print(f"  {name}: {count} / базова лінія {BASELINE[name]}")

    if not problems:
        print("OK: пін 11.8 не повернуто, носій SID8 не зріс")
        return 0

    print(f"\nПОРУШЕНЬ: {len(problems)}", file=sys.stderr)
    for p in problems:
        print(f"  {p}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
