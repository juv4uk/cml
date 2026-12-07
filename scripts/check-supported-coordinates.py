#!/usr/bin/env python3
"""Перевірити, що кожна підтримувана операція CML має координату в SENS 12.

НАВІЩО. `contracts/cml-operations.lisp` обіцяє, які операції CML підтримує.
Після переходу на контракт 12 обіцянка має сенс лише тоді, коли операції є
рядок у ратифікованих таблицях SENS. Операція зі `status . supported`, якої
немає в експорті, — це обіцянка, яку компілятор не може виконати.

ПРАВИЛО. Для кожної операції зі статусом `supported` її `semantic-id` мусить
або мати рядок у `contracts/sens-exact-domain-export-v1.tsv` напряму, або бути
названим аліасом у `contracts/legacy-slot-map.tsv` (який сам звіряється з
експортом скриптом `check-slot-map.py`).

Статуси `partial` і `compatibility` не перевіряються на підтримку: вони й не
обіцяють повної роботи. Але операції без координати серед них виводяться
окремо — щоб було видно, чого саме бракує.

Код виходу:
    0 — усі `supported` мають координату
    1 — є `supported` без координати
"""
from __future__ import annotations

import csv
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OPS = ROOT / "contracts" / "cml-operations.lisp"
MAP = ROOT / "contracts" / "legacy-slot-map.tsv"
EXPORT = ROOT / "contracts" / "sens-exact-domain-export-v1.tsv"

ENTRY = re.compile(
    r"\(\(canonical-name\s+\.\s+\"([^\"]+)\"\)(.*?)\)\s*\n\s*\(\(canonical-name",
    re.S,
)


def parse_operations() -> list[dict[str, str]]:
    text = OPS.read_text(encoding="utf-8")
    operations: list[dict[str, str]] = []
    for match in re.finditer(
        r"\(\(canonical-name\s+\.\s+\"([^\"]+)\"\)(.*?)(?=\(\(canonical-name|\Z)",
        text,
        re.S,
    ):
        name, body = match.group(1), match.group(2)
        sid = re.search(r'\(semantic-id\s+\.\s+"([^"]+)"\)', body)
        status = re.search(r"\(status\s+\.\s+([a-z-]+)\)", body)
        operations.append(
            {
                "name": name,
                "sid": sid.group(1) if sid else "",
                "status": status.group(1) if status else "",
            }
        )
    return operations


def coordinate_slots() -> set[str]:
    """Слоти, для яких карта підтверджує координату в експорті."""
    if not MAP.exists():
        return set()
    with MAP.open(encoding="utf-8") as handle:
        return {row["slot"] for row in csv.DictReader(handle, delimiter="\t")}


def main() -> int:
    operations = parse_operations()
    slots = coordinate_slots()
    export_ids = set()
    with EXPORT.open(encoding="utf-8") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            export_ids.add((row["domain"], row["bits"]))

    supported = [op for op in operations if op["status"] == "supported"]
    missing = [op for op in supported if op["sid"] not in slots]
    unsupported_without_coordinate = [
        op for op in operations if op["status"] != "supported" and op["sid"] not in slots
    ]

    print(f"операцій у контракті: {len(operations)}")
    print(f"  supported: {len(supported)}")
    print(f"  слотів із підтвердженою координатою: {len(slots)}")
    print(f"  рядків у експорті SENS: {len(export_ids)}")

    if unsupported_without_coordinate:
        print("без координати (не обіцяють підтримки — це нормально):", file=sys.stderr)
        for op in unsupported_without_coordinate:
            print(f"  {op['sid']} {op['name']} ({op['status']})", file=sys.stderr)

    if missing:
        print("ПОРУШЕННЯ: supported без координати в SENS 12:", file=sys.stderr)
        for op in missing:
            print(f"  {op['sid']} {op['name']}", file=sys.stderr)
        print(
            "Кожна така операція — обіцянка, яку компілятор не може виконати.",
            file=sys.stderr,
        )
        return 1

    print("усі supported-операції мають координату в SENS 12")
    return 0


if __name__ == "__main__":
    sys.exit(main())
