#!/usr/bin/env python3
"""Кожна доменна координата в CML мусить існувати в драбині SENS.

**Навіщо.** Після переходу на Contract 12 CML будує тотожності явно:

    sens::DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101000).unwrap()))

Якщо `0b101000` не існує в `lib/domains/d6.lisp`, код **скомпілюється** — бо
`from_word` приймає будь-яке слово потрібної ширини. Помилка буде не в збірці, а в
поведінці: компілятор посилатиметься на неіснуючу поверхню.

Статична перевірка ловить це до збірки.

    python3 scripts/check_domain_coordinates.py

Потрібен клон SENS: `$SENS_CLONE`, `external/sens` або сусідній `../sens`.
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

COORD = re.compile(
    r"DomainIdentity::D(\d)\(sens::\w+::from_word\(\s*sens::Bit\d::new\(0b([01]+)\)"
)


def find_sens() -> Path | None:
    env = os.environ.get("SENS_CLONE")
    candidates = ([Path(env)] if env else []) + [
        ROOT / "external" / "sens",
        ROOT.parent / "sens",
    ]
    for candidate in candidates:
        if (candidate / "lib" / "domains").is_dir():
            return candidate
    return None


def ladder(sens: Path) -> dict[str, set[str]]:
    out: dict[str, set[str]] = {}
    for path in sorted((sens / "lib" / "domains").glob("d*.lisp")):
        coords = set()
        for line in path.read_text(encoding="utf-8").splitlines():
            match = re.match(r"^\s*\(([01]+)\s", line)
            if match:
                coords.add(match.group(1))
        out[path.stem.upper()] = coords
    return out


def main() -> int:
    sens = find_sens()
    if sens is None:
        print("немає клону SENS — перевірку пропущено", file=sys.stderr)
        return 0

    domains = ladder(sens)
    problems: list[str] = []
    total = 0

    for base in ("src", "tests"):
        for path in (ROOT / base).rglob("*.rs"):
            text = path.read_text(encoding="utf-8", errors="replace")
            for domain, bits in COORD.findall(text):
                total += 1
                key = f"D{domain}"
                if key not in domains:
                    problems.append(f"{path.relative_to(ROOT)}: домену {key} немає в драбині")
                elif bits not in domains[key]:
                    problems.append(
                        f"{path.relative_to(ROOT)}: {key}:{bits} відсутня в lib/domains/{key.lower()}.lisp"
                    )

    print(f"координат у коді: {total}, доменів у драбині: {len(domains)}")
    if problems:
        print(f"ПОРУШЕНЬ: {len(problems)}")
        for problem in problems:
            print("  " + problem)
        return 1
    print("OK: усі координати існують у драбині SENS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
