#!/usr/bin/env python3
"""Механічна частина міграції CML на SENS Contract 12.0.

**Не запускайте наосліп.** Цей скрипт робить перетворення, яке треба перевірити
`cargo test` — у середовищі, де його написано, Rust-тулчейну немає
(`static.rust-lang.org` не в allowlist), тому жодна правка не скомпільована.

Що робить Contract 12 (шапка `crates/sens/src/sens.rs` на 12.0):

    The `sens!` macro belonged to the historical exact-eight carrier. It is
    removed: the canonical semantic identity is the exact-domain carrier
    `CoreDomainIdentity`. No historical eight-bit carrier remains.

Правило відображення **виведене з таблиць доменів**, а не вигадане: усі літерали
в CML 8-бітні, і 8 бітів — це ширина D8. Кожен із перевірених літералів
(`01011001`, `00001100`, `00001101`, `00100111`) знайдено рівно в одній таблиці
`lib/domains/*.lisp` — D8.

Використання:

    python3 scripts/migrate_contract12_identity.py --check   # лише звіт
    python3 scripts/migrate_contract12_identity.py --apply   # внести правки
    cargo test                                              # обовʼязково

Після зеленого `cargo test` — піднімати `build-source`/`supported-pin` на 12.0.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

SRC = Path("src")
LITERAL = re.compile(r"sens::(?:sid|sens)!\(([01]+)\)")
LEGACY_TYPE = re.compile(r"\b(?:Sid8|Sens8)\b")
EXPECTED_WIDTH = 8  # 8 бітів = D8; див. docstring


def plan() -> list[tuple[Path, str, str]]:
    """Повертає список (файл, що, на що) без жодного запису."""
    changes: list[tuple[Path, str, str]] = []
    for path in sorted(SRC.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in LITERAL.finditer(text):
            bits = match.group(1)
            if len(bits) != EXPECTED_WIDTH:
                raise SystemExit(
                    f"НЕПЕРЕДБАЧЕНА ШИРИНА у {path}: sens::sid!({bits}) — "
                    f"{len(bits)} бітів, очікували {EXPECTED_WIDTH} (D8). "
                    "Розширте правило лише після звірки з lib/domains/*.lisp."
                )
            changes.append((path, match.group(0), f"sens::d8(0b{bits})"))
        for match in LEGACY_TYPE.finditer(text):
            changes.append((path, match.group(0), "CoreDomainIdentity"))
    return changes


def main(argv: list[str]) -> int:
    changes = plan()
    by_kind: dict[str, int] = {}
    for _, old, new in changes:
        kind = "літерал sid!/sens!" if old.startswith("sens::") else "тип Sid8/Sens8"
        by_kind[kind] = by_kind.get(kind, 0) + 1

    print("Заплановані зміни:")
    for kind, count in sorted(by_kind.items()):
        print(f"  {kind}: {count}")
    print(f"  файлів: {len({p for p, _, _ in changes})}")

    if "--check" in argv or "--apply" not in argv:
        print("\n(dry-run; для застосування — --apply, потім cargo test)")
        return 0

    touched: dict[Path, str] = {}
    for path, old, new in changes:
        text = touched.get(path) or path.read_text(encoding="utf-8")
        touched[path] = text.replace(old, new)
    for path, text in touched.items():
        path.write_text(text, encoding="utf-8")
    print(f"\nзаписано файлів: {len(touched)}")
    print("ТЕПЕР ОБОВʼЯЗКОВО: cargo test — без нього це не міграція, а набір правок.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
