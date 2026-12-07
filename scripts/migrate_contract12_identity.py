#!/usr/bin/env python3
"""Переводить місця виклику CML на сумісний шар `crate::sens_compat`.

**Попередня редакція цього скрипта була неправильною — і це виправлення.**

Вона замінювала `sens::sid!(XXXXXXXX)` на пряму побудову тотожності D8, виходячи
з того, що 8 бітів = ширина D8. **Це хибне припущення.** Восьмибітний `Sid8` був
**плоским номером слота 0…255**, а не адресою в драбині доменів: числа збігаються
випадково (`car` = слот 5, але D3 `100` = 4). Механічна заміна дала б код, який
компілюється й бреше.

Правильний шлях уже є в репозиторії — `src/sens_compat.rs`: він дає ті самі імена
поверх нової API, а кожна гілка в ньому є **явним твердженням про координату**,
звіреним із `lib/domains/dN.lisp` на піні Contract 12.0.

Тому цей скрипт робить лише **заміну шляху** — семантику власнює шар, не скрипт:

    sens::sid!(X)  ->  crate::sens_compat::sid!(X)
    sens::sens!(X) ->  crate::sens_compat::sens!(X)
    sens::Sid8     ->  crate::sens_compat::Sid8
    sens::Sens8    ->  crate::sens_compat::Sens8

Використання:

    python3 scripts/migrate_contract12_identity.py --check
    python3 scripts/migrate_contract12_identity.py --apply
    cargo test
"""
from __future__ import annotations

import sys
from pathlib import Path

SRC = Path("src")
REWRITES = [
    ("sens::sid!", "crate::sens_compat::sid!"),
    ("sens::sens!", "crate::sens_compat::sens!"),
    ("sens::Sid8", "crate::sens_compat::Sid8"),
    ("sens::Sens8", "crate::sens_compat::Sens8"),
]


def main(argv: list[str]) -> int:
    counts = {old: 0 for old, _ in REWRITES}
    files: dict[Path, str] = {}
    for path in sorted(SRC.rglob("*.rs")):
        if path.name in {"sens_compat.rs", "sens_legacy_identity.rs"}:
            continue  # сам шар і його джерело не переписуємо
        text = path.read_text(encoding="utf-8")
        original = text
        for old, new in REWRITES:
            n = text.count(old)
            if n:
                counts[old] += n
                text = text.replace(old, new)
        if text != original:
            files[path] = text

    print("Заплановані заміни шляху:")
    for old, n in counts.items():
        if n:
            print(f"  {old}: {n}")
    print(f"  файлів: {len(files)}")

    if "--apply" not in argv:
        print("\n(dry-run; для застосування — --apply, потім cargo test)")
        return 0

    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    print(f"\nзаписано файлів: {len(files)}")
    print("ТЕПЕР ОБОВʼЯЗКОВО: cargo test.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
