#!/usr/bin/env python3
"""Синтаксична перевірка C-шаблону з `src/c_backend.rs` через pycparser.

Навіщо: у середовищі агента немає C-компілятора, а C-шаблон — це той код, який
потрапляє в кожну скомпільовану програму. Після переходу адресації на пару
(ширина, біти) його треба перевіряти хоч синтаксично.

ЯК: витягуємо `const RUNTIME`, вибираємо не-WASI гілку `#if`, прибираємо
коментарі й preprocessor-директиви, підставляємо заглушки для типів і
inttypes-макросів — і парсимо pycparser'ом.

ЧОГО НЕ РОБИТЬ: не перевіряє типи, не лінкує, не виконує. Це фільтр перед
`cc`, не його заміна.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

try:
    from pycparser import c_parser
except ImportError:
    print("C-TEMPLATE-SYNTAX: SKIP (немає pycparser; pip install pycparser)")
    sys.exit(0)

STUB = """
typedef unsigned char uint8_t;
typedef unsigned short uint16_t;
typedef unsigned int uint32_t;
typedef unsigned long uint64_t;
typedef long int64_t;
typedef int int32_t;
typedef unsigned long size_t;
typedef struct _IO_FILE FILE;
"""


def extract_runtime(source: str) -> str:
    start = source.find('const RUNTIME: &str = r##"')
    if start < 0:
        raise SystemExit("C-TEMPLATE-SYNTAX: FAIL (не знайдено const RUNTIME)")
    start += len('const RUNTIME: &str = r##"')
    end = source.find('"##', start)
    return source[start:end]


def strip_preprocessor(text: str) -> str:
    """Прибирає `#if defined(__wasi__)` … `#else` … `#endif`, лишаючи не-WASI гілку."""
    out: list[str] = []
    in_wasi = False
    for line in text.split("\n"):
        stripped = line.strip()
        if stripped.startswith("#if defined(__wasi__)"):
            in_wasi = True
            continue
        if in_wasi and stripped.startswith("#else"):
            in_wasi = False
            continue
        if in_wasi and stripped.startswith("#endif"):
            in_wasi = False
            continue
        if in_wasi:
            continue
        if stripped.startswith("#"):
            continue
        out.append(line)
    return "\n".join(out)


def substitute_unknown_macros(text: str) -> str:
    text = re.sub(r"PRId(?:32|64)", '"ld"', text)
    text = re.sub(r"PRIu(?:32|64)", '"lu"', text)
    text = re.sub(r"PRIi(?:32|64)", '"li"', text)
    text = text.replace("INT32_MIN", "(-2147483647-1)")
    text = text.replace("INT32_MAX", "2147483647")
    text = text.replace("INT64_MIN", "(-9223372036854775807LL-1)")
    text = text.replace("INT64_MAX", "9223372036854775807LL")
    text = text.replace("SIZE_MAX", "((size_t)-1)")
    text = text.replace("STDERR_FILENO", "2")
    return text


def main() -> int:
    source = Path("src/c_backend.rs").read_text(encoding="utf-8")
    c = extract_runtime(source)
    c = strip_preprocessor(c)
    c = re.sub(r"/\*.*?\*/", "", c, flags=re.S)
    c = re.sub(r"//[^\n]*", "", c)
    c = substitute_unknown_macros(c)

    parser = c_parser.CParser()
    try:
        ast = parser.parse(STUB + c, filename="c_backend_runtime.c")
    except Exception as error:  # pycparser кидає власний ParseError
        print("C-TEMPLATE-SYNTAX: FAIL")
        print(f"  {error}")
        return 1

    print(f"C-TEMPLATE-SYNTAX: PASS ({len(ast.ext)} оголошень верхнього рівня)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
