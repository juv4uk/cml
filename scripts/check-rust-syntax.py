#!/usr/bin/env python3
"""Синтаксична перевірка всіх Rust-файлів через tree-sitter.

Навіщо: у середовищі агента немає `cargo` і `rustc`, тож звичайна перевірка
збіркою недоступна. tree-sitter ловить синтаксичні помилки (незбалансовані
дужки, обірвані вирази, зіпсовані макроси) — тобто саме той клас дефектів,
який з'являється після масових замін.

ЧОГО ВІН НЕ РОБИТЬ: не перевіряє типи, не резолвить імена, не ловить
неіснуючі функції. Це не заміна `cargo build`, а фільтр перед ним.

Залежність: `pip install tree_sitter tree_sitter_rust`.
"""
from __future__ import annotations

import glob
import sys

try:
    import tree_sitter
    import tree_sitter_rust
except ImportError:
    print("RUST-SYNTAX: SKIP (немає tree_sitter; pip install tree_sitter tree_sitter_rust)")
    sys.exit(0)

LANG = tree_sitter.Language(tree_sitter_rust.language())
PARSER = tree_sitter.Parser(LANG)


def errors_of(source: str) -> list[tuple[int, str]]:
    tree = PARSER.parse(source.encode())
    found: list[tuple[int, str]] = []

    def walk(node) -> None:
        if node.type == "ERROR" or node.is_missing:
            found.append((node.start_point[0] + 1, node.type))
        for child in node.children:
            walk(child)

    walk(tree.root_node)
    return found


def main() -> int:
    files = sorted(
        glob.glob("src/**/*.rs", recursive=True)
        + glob.glob("tests/*.rs")
        + glob.glob("integration/**/*.rs", recursive=True)
        + ["build.rs"]
    )
    failures = []
    for path in files:
        try:
            source = open(path, encoding="utf-8", errors="replace").read()
        except OSError as error:
            failures.append((path, 0, str(error)))
            continue
        for line, kind in errors_of(source)[:3]:
            failures.append((path, line, kind))

    if failures:
        print("RUST-SYNTAX: FAIL")
        for path, line, kind in failures:
            print(f"  - {path}:{line} {kind}")
        return 1

    print(f"RUST-SYNTAX: PASS ({len(files)} файлів)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
