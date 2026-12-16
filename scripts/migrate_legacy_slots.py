#!/usr/bin/env python3
"""Показати (або застосувати) перехід від спадкових 8-бітних слотів CML
до точних доменних тотожностей SENS.

НАВІЩО. `crate::sid!(XXXXXXXX)` будує `LegacyByteToken` — непрозорий
8-бітний байт, який не несе ні домену, ні ширини. Контракт 12 таких не має:
тотожність — це (домен, точні біти). Цей скрипт переписує місця виклику на
`crate::exact!(Dn, 0b<bits>)` за картою `contracts/legacy-slot-map.tsv`.

ЗВІДКИ КАРТА. Кожен рядок карти — це слот, чия тотожність **збіглася** з
рядком exact-domain export, зіставленим ЗА ПОВЕРХНЕЮ (не за бітами).
Слоти без збігу в карту не входять і в коді лишаються як є — вони мусять
або відмовити на компіляції, або отримати рішення власника.

Без `--apply` нічого не змінює: лише показує, скільки місць буде переписано
і які саме слоти лишаться без відповідника.

Код виходу:
    0 — усі вживані слоти вкриті картою
    2 — є слоти без відповідника (перелік у stderr)
"""
from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAP_PATH = ROOT / "contracts" / "legacy-slot-map.tsv"
CALL = re.compile(r"(?:crate|cml)::sid!\(\s*(\d{8})\s*\)")


def load_map() -> dict[str, tuple[str, str]]:
    mapping: dict[str, tuple[str, str]] = {}
    for index, line in enumerate(MAP_PATH.read_text(encoding="utf-8").splitlines()):
        if index == 0:
            continue  # заголовок
        cells = line.split("\t")
        if len(cells) < 3:
            continue
        mapping[cells[0]] = (cells[1], cells[2])
    return mapping


def sources() -> list[pathlib.Path]:
    files = list((ROOT / "src").rglob("*.rs")) + list((ROOT / "tests").rglob("*.rs"))
    build = ROOT / "build.rs"
    if build.exists():
        files.append(build)
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="справді переписати файли")
    args = parser.parse_args()

    mapping = load_map()
    total = 0
    by_slot: dict[str, int] = {}
    unmapped: dict[str, int] = {}
    touched: list[str] = []

    for path in sources():
        text = path.read_text(encoding="utf-8")
        original = text

        def replace(match: re.Match[str]) -> str:
            slot = match.group(1)
            by_slot[slot] = by_slot.get(slot, 0) + 1
            if slot not in mapping:
                unmapped[slot] = unmapped.get(slot, 0) + 1
                return match.group(0)
            domain, bits = mapping[slot]
            return f"crate::exact!({domain}, 0b{bits})"

        text = CALL.sub(replace, text)
        if text != original:
            total += sum(by_slot.values()) - sum(unmapped.values())
            if args.apply:
                path.write_text(text, encoding="utf-8")
            touched.append(str(path.relative_to(ROOT)))

    print(f"карта: {len(mapping)} слотів")
    print(f"вживаних слотів у коді: {len(by_slot)}")
    print(f"місць виклику всього: {sum(by_slot.values())}")
    print(f"переписано б: {sum(by_slot.values()) - sum(unmapped.values())}")
    print(f"файлів торкнулося б: {len(touched)}")

    if unmapped:
        print("БЕЗ ВІДПОВІДНИКА В КАРТІ (лишаються як є):", file=sys.stderr)
        for slot, count in sorted(unmapped.items()):
            print(f"  {slot}: {count} місць", file=sys.stderr)
        return 2

    if args.apply:
        print("ЗАСТОСОВАНО")
    else:
        print("СУХИЙ ПРОГІН — нічого не змінено (додайте --apply)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
