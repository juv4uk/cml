#!/usr/bin/env python3
"""Перевіряє, що кожен `include_str!`/`include_bytes!` має ціль на піні.

Навіщо. `include_str!("../external/sens/...")` компілюється лише тоді, коли файл
реально є в чекауті сабмодуля. Якщо його немає на закріпленій ревізії — збірка
падає, і без `cargo` локально це не видно.

Перевірка не потребує ініціалізованого сабмодуля: шляхи під `external/sens/`
звіряються з деревом SENS на gitlink-ревізії через `git cat-file`.

Обмеження: розуміє лише літеральні шляхи (не `concat!`/змінні).
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "src"
def find_sens() -> Path | None:
    """Знаходить клон SENS: сабмодуль, сусідній каталог або $SENS_CLONE."""
    import os
    env = os.environ.get("SENS_CLONE")
    candidates = ([Path(env)] if env else []) + [ROOT / "external" / "sens",
                                                 ROOT.parent / "sens"]
    for cand in candidates:
        if (cand / ".git").exists():
            return cand
    return None


SENS = find_sens()
PATTERN = re.compile(r'include_(?:str|bytes)!\("([^"]+)"\)')


def gitlink() -> str | None:
    r = subprocess.run(["git", "-C", str(ROOT), "ls-files", "-s", "external/sens"],
                       capture_output=True, text=True)
    parts = r.stdout.split()
    return parts[1] if len(parts) >= 2 else None


def in_sens_pin(rev: str, rel: str) -> bool:
    r = subprocess.run(["git", "-C", str(SENS), "cat-file", "-e", f"{rev}:{rel}"],
                       capture_output=True)
    return r.returncode == 0


def main() -> int:
    rev = gitlink()
    if rev is None:
        print("не вдалося визначити gitlink external/sens", file=sys.stderr)
        return 2
    if SENS is None:
        print("немає клону SENS (сабмодуль, сусідній каталог або $SENS_CLONE)",
              file=sys.stderr)
        return 2

    total = 0
    missing: list[tuple[str, str]] = []
    for path in sorted(SRC.rglob("*.rs")):
        for m in PATTERN.finditer(path.read_text(encoding="utf-8")):
            total += 1
            rel = m.group(1)
            if "external/sens/" in rel:
                sub = rel.split("external/sens/", 1)[1]
                if not in_sens_pin(rev, sub):
                    missing.append((str(path), rel))
            else:
                target = (path.parent / rel).resolve()
                if not target.exists():
                    missing.append((str(path), rel))

    print(f"gitlink: {rev}")
    print(f"include_*!: {total}")
    if not missing:
        print("OK: усі цілі існують")
        return 0
    print(f"\nВІДСУТНІ ЦІЛІ: {len(missing)}", file=sys.stderr)
    for f, rel in missing:
        print(f"  {f} → {rel}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
