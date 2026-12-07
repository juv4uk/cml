#!/usr/bin/env python3
"""Генерує карту «8-бітний літерал CML → координата в драбині доменів SENS».

**Навіщо.** Агенти вжеdvічі робили висновок «координати немає», перевіривши лише
плоский реєстр (`semantic-registry.flat.lisp`) — проєкцію для зовнішніх
споживачів. Джерело істини — `lib/domains/d1..d11.lisp`. Ця карта будується **з
драбини**, а не з проєкції, і сама знаходить відповідники за `en`-назвою.

**Чому скрипт, а не таблиця.** Вписана таблиця старіє за години: код мігрують
кілька агентів одночасно. Скрипт читає поточний стан і дає той самий результат
на будь-якому коміті.

Використання:

    python3 scripts/sens_sid_domain_map.py            # таблиця у stdout
    python3 scripts/sens_sid_domain_map.py --tsv FILE # записати

Потрібен клон SENS: `$SENS_CLONE`, `external/sens` або сусідній `../sens`.
"""
from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LITERAL = re.compile(r"sens::(?:sid|sens)!\(([01]+)\)")


def find_sens() -> Path | None:
    env = os.environ.get("SENS_CLONE")
    for cand in ([Path(env)] if env else []) + [ROOT / "external" / "sens",
                                                ROOT.parent / "sens"]:
        if (cand / ".git").exists():
            return cand
    return None


def cml_literals() -> set[str]:
    found: set[str] = set()
    for base in ("src", "tests"):
        for path in (ROOT / base).rglob("*.rs"):
            found |= set(LITERAL.findall(path.read_text(encoding="utf-8", errors="replace")))
    return found


def surfaces(sens: Path) -> dict[str, str]:
    """8-бітний id → en-поверхня, з проєкції (вона й визначає нумерацію)."""
    flat = sens / "lib/surface/semantic-registry.flat.lisp"
    out: dict[str, str] = {}
    for line in flat.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\s*\(([01]{1,11})\s", line)
        if not m:
            continue
        en = re.search(r"\(en ([^)]+)\)", line)
        if en:
            out[m.group(1)] = en.group(1).strip()
    return out


def ladder(sens: Path) -> dict[str, list[str]]:
    """en-поверхня → координати в драбині доменів (джерело істини)."""
    out: dict[str, list[str]] = {}
    for path in sorted((sens / "lib/domains").glob("d*.lisp")):
        dom = path.stem.upper()
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"^\s*\(([01]+)\s", line)
            if not m:
                continue
            en = re.search(r"\(en ([^)]+)\)", line)
            if en:
                out.setdefault(en.group(1).strip(), []).append(f"{dom}:{m.group(1)}")
    return out


def main(argv: list[str]) -> int:
    sens = find_sens()
    if sens is None:
        print("немає клону SENS ($SENS_CLONE, external/sens або ../sens)", file=sys.stderr)
        return 2
    rev = subprocess.run(["git", "-C", str(sens), "rev-parse", "--short", "HEAD"],
                         capture_output=True, text=True).stdout.strip()

    surf, lad = surfaces(sens), ladder(sens)
    rows = []
    for lit in sorted(cml_literals()):
        name = surf.get(lit)
        cand = lad.get(name, []) if name else []
        status = "готово" if len(cand) == 1 else ("рішення" if len(cand) > 1 else "не знайдено")
        rows.append((lit, name or "—", "; ".join(cand) or "—", status))

    lines = [f"# SENS {rev} — згенеровано scripts/sens_sid_domain_map.py",
             "literal\ten\tcandidates\tstatus"]
    lines += ["\t".join(r) for r in rows]
    text = "\n".join(lines) + "\n"

    if "--tsv" in argv:
        out = Path(argv[argv.index("--tsv") + 1])
        out.write_text(text, encoding="utf-8")
        print(f"записано {out} ({len(rows)} рядків)")
    else:
        print(text, end="")

    ready = sum(1 for r in rows if r[3] == "готово")
    print(f"\n# готово: {ready}, рішення: {sum(1 for r in rows if r[3]=='рішення')}, "
          f"не знайдено: {sum(1 for r in rows if r[3]=='не знайдено')}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
