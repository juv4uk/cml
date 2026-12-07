#!/usr/bin/env python3
"""Перевіряє, що кожне `crate::X` посилається на реально задекларований модуль.

Навіщо. У CML траплялося посилання на модуль, якого немає в репозиторії: файл
існував у чийсьому робочому дереві, але ніколи не був закомічений. `ls` його
показував, `git ls-files` — ні. Такий код не компілюється, і без `cargo`
локально це не видно.

Перевірка статична: збирає всі `mod X;` (включно з `pub mod`) і всі `crate::X`,
і звіряє. Не потребує тулчейну.

Обмеження (свідомі): не розуміє `#[path = "..."]`, не розрізняє `crate::X` як
модуль від `crate::X` як реекспортованого імені. Тому можливі хибні тривоги —
їх треба дивитися очима, а не глушити винятками.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "src"
MOD_DECL = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;", re.M)
CRATE_REF = re.compile(r"(?<!\$)\bcrate::(\w+)")
EXPORTED_MACRO = re.compile(r"#\[macro_export\]\s*\n\s*macro_rules!\s*(\w+)")


def main() -> int:
    sources = sorted(SRC.rglob("*.rs"))
    declared: set[str] = set()
    for path in sources:
        text = path.read_text(encoding="utf-8")
        declared.update(MOD_DECL.findall(text))
        # `#[macro_export] macro_rules! x` теж живе в корені крейта, тож
        # `crate::x!` — валідне посилання, хоч `mod x;` і немає.
        declared.update(EXPORTED_MACRO.findall(text))

    used: dict[str, set[str]] = {}
    for path in sources:
        for name in CRATE_REF.findall(path.read_text(encoding="utf-8")):
            used.setdefault(name, set()).add(path.name)

    missing = {name: files for name, files in used.items() if name not in declared}

    print(f"перевірено файлів: {len(sources)}")
    print(f"задекларовано модулів: {len(declared)}")
    print(f"різних crate:: посилань: {len(used)}")

    if not missing:
        print("OK: усі crate:: посилання вказують на задекларовані модулі")
        return 0

    print(f"\nПОСИЛАННЯ НА НЕЗАДЕКЛАРОВАНІ МОДУЛІ: {len(missing)}", file=sys.stderr)
    for name, files in sorted(missing.items()):
        print(f"  crate::{name} ← {', '.join(sorted(files)[:3])}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
