#!/usr/bin/env python3
"""Перевіряє, що `validate_callable_sid` і `compile_sid_call` покривають одне й те саме.

**Навіщо.** `compile_sid_call` завершується `panic!("unsupported SID8 call…")`.
Коментар у коді каже: список у `validate_callable_sid` мусить збігатися з гілками
диспетчера, інакше валідатор пропустить тотожність, на якій компілятор упаде.

Доти цю відповідність тримали очима. Два списки по 13 тотожностей, рознесені на
400 рядків, — рівно той випадок, де дрейф непомітний, а наслідок гучний.

Перевірка статична: читає `src/compiler.rs` і порівнює множини координат.

    python3 scripts/check_sid_dispatch_sync.py

Код виходу 1, якщо множини розійшлися.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "src" / "compiler.rs"

# `DomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap()))`
COORD = re.compile(
    r"DomainIdentity::D(\d)\(sens::\w+::from_word\(\s*sens::Bit\d::new\(0b([01]+)\)"
)


def block(text: str, start_marker: str, end_marker: str) -> str:
    start = text.index(start_marker)
    end = text.index(end_marker, start)
    return text[start:end]


def main() -> int:
    if not SOURCE.exists():
        print(f"немає {SOURCE}", file=sys.stderr)
        return 2
    text = SOURCE.read_text(encoding="utf-8")

    validator = block(text, "fn validate_callable_sid", "\n}")
    dispatch = block(text, "fn compile_sid_call", "panic!")

    allowed = {f"D{domain}:{bits}" for domain, bits in COORD.findall(validator)}
    handled = {f"D{domain}:{bits}" for domain, bits in COORD.findall(dispatch)}

    if not allowed or not handled:
        print("не знайдено жодної координати — змінився формат коду", file=sys.stderr)
        return 2

    problems = []
    missing = sorted(handled - allowed)
    if missing:
        problems.append(
            "диспетчер обробляє, а валідатор пропускає (→ panic!): " + ", ".join(missing)
        )
    extra = sorted(allowed - handled)
    if extra:
        problems.append(
            "валідатор дозволяє, а диспетчер не має гілки (→ panic!): " + ", ".join(extra)
        )

    print(f"валідатор: {len(allowed)}, диспетчер: {len(handled)}")
    if problems:
        print("ПОРУШЕНЬ:", len(problems))
        for problem in problems:
            print("  " + problem)
        return 1
    print("OK: списки збігаються — panic! недосяжний для провалідованих тотожностей")
    return 0


if __name__ == "__main__":
    sys.exit(main())
