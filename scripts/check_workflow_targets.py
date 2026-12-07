#!/usr/bin/env python3
"""Шукає у workflow посилання на файли, яких немає — ні в CML, ні в SENS.

Навіщо. Частина кроків виконується після `cd ../sens-supported` або
`cd external/sens`, тож шлях належить SENS, а не CML. Простий пошук «файлу
немає» дає десятки хибних тривог і привчає ігнорувати перевірку.

Тут відсіюються три джерела шуму:
- **коментарі** (рядок починається з `#`);
- **проби існування** (`[[ -f ... ]]`, `test -f ...`) — вони й створені для
  випадку «немає»;
- **шляхи SENS** — якщо файл є в клоні SENS, це не поломка CML.

Лишаються лише виконувані посилання (`python3 X`, `bash X`, `./X`), чиєї цілі
немає ніде.

Обмеження: не відслідковує `cd` усередині кроку — тому шлях SENS приймається
як «є в SENS», а не «виконується з правильного каталогу».
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REF = re.compile(r'\b((?:scripts|tests|benchmarks|tools)/[\w./-]+\.(?:py|sh|rs|zig|lisp|json|tsv))')
EXEC = r'(python3|bash|sh|node|\./)\s+{}'


def find_sens() -> Path | None:
    env = os.environ.get("SENS_CLONE")
    for cand in ([Path(env)] if env else []) + [ROOT / "external" / "sens",
                                                ROOT.parent / "sens"]:
        if (cand / ".git").exists():
            return cand
    return None


def main() -> int:
    sens = find_sens()
    if sens is None:
        print("немає клону SENS — перевірка шляхів SENS неможлива", file=sys.stderr)
        return 2

    problems: list[tuple[str, int, str]] = []
    checked = 0
    for f in sorted((ROOT / ".github/workflows").glob("*.yml")):
        for i, line in enumerate(f.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            s = line.strip()
            if s.startswith("#") or s.startswith("[[") or s.startswith("test -f"):
                continue
            for rel in REF.findall(line):
                if not re.search(EXEC.format(re.escape(rel)), s):
                    continue
                checked += 1
                if (ROOT / rel).exists() or (sens / rel).exists():
                    continue
                problems.append((f.name, i, rel))

    print(f"клон SENS: {sens}")
    print(f"виконуваних посилань перевірено: {checked}")
    if not problems:
        print("OK: усі цілі існують — у CML або в SENS")
        return 0
    print(f"\nЦІЛЕЙ НЕМАЄ НІДЕ: {len(problems)}", file=sys.stderr)
    for n, i, rel in problems:
        print(f"  {n}:{i} → {rel}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
