#!/usr/bin/env python3
"""Перевірити карту «спадковий слот → точна доменна координата» проти експорту SENS.

НАВІЩО. Міграція CML на контракт 12 замінила спадкові 8-бітні слоти точними
координатами. Без перевірки кожна заміна — питання довіри. Цей скрипт робить
її доказом: кожен рядок карти мусить відповідати рядку
`contracts/sens-exact-domain-export-v1.tsv`, який SENS згенерував із
ратифікованих таблиць.

ЩО ПЕРЕВІРЯЄТЬСЯ:

  1. Кожна координата з карти ІСНУЄ в експорті (домен + біти).
  2. Ширина домену збігається з довжиною бітів.
  3. Поверхня з карти збігається з поверхнею експорту (українська або
     англійська) — щоб не можна було підмінити координату мовчки.
  4. Немає двох слотів з однаковою координатою (крім явних аліасів).

Код виходу:
    0 — карта узгоджена з експортом
    1 — є розбіжність (перелік у stderr)
"""
from __future__ import annotations

import csv
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAP_PATH = ROOT / "contracts" / "legacy-slot-map.tsv"
EXPORT_PATH = ROOT / "contracts" / "sens-exact-domain-export-v1.tsv"

# Слоти, які навмисно вказують на ту саму координату, що й інший слот
# (compatibility-аліаси). Кожен такий випадок мусить бути названий явно.
KNOWN_ALIASES = {
    "00001011": "00001001",  # def -> define (D4 0011)
}


def load_export() -> dict[tuple[str, str], dict[str, str]]:
    table: dict[tuple[str, str], dict[str, str]] = {}
    with EXPORT_PATH.open(encoding="utf-8") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            table[(row["domain"], row["bits"])] = row
    return table


def main() -> int:
    export = load_export()
    problems: list[str] = []
    seen: dict[tuple[str, str], str] = {}
    seen_slots: set[str] = set()
    checked = 0

    with MAP_PATH.open(encoding="utf-8") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            slot = row["slot"]
            key = (row["domain"], row["bits"])
            checked += 1

            exported = export.get(key)
            if exported is None:
                problems.append(
                    f"{slot}: координата {row['domain']}:{row['bits']} відсутня в експорті SENS"
                )
                continue

            if len(row["bits"]) != int(exported["width"]):
                problems.append(
                    f"{slot}: довжина бітів {len(row['bits'])} != ширини домену {exported['width']}"
                )

            surfaces = {exported["surface_uk"], exported["surface_en"]}
            if row["surface_uk"] not in surfaces and row["surface_en"] not in surfaces:
                problems.append(
                    f"{slot}: поверхня {row['surface_en']!r}/{row['surface_uk']!r} "
                    f"не збігається з експортом "
                    f"({exported['surface_en']!r}/{exported['surface_uk']!r})"
                )

            if key in seen:
                alias_of = KNOWN_ALIASES.get(slot)
                if alias_of is None or alias_of not in seen_slots:
                    problems.append(
                        f"{slot}: координата {key[0]}:{key[1]} вже зайнята слотом {seen[key]}"
                    )
            else:
                seen[key] = slot
            seen_slots.add(slot)

    print(f"рядків у карті: {checked}")
    print(f"рядків в експорті: {len(export)}")
    print(f"унікальних координат: {len(seen)}")

    if problems:
        print("РОЗБІЖНОСТІ:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return 1

    print("карта узгоджена з експортом SENS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
