#!/usr/bin/env python3
"""Одна команда: чи тримається поверхня збірки CML без `cargo`.

Збирає воєдино чотири перевірки, які інакше треба памʼятати поодинці:

1. `crate::X` вказує на задекларований `mod X;` (викликає check_crate_modules);
2. `include_str!`/`include_bytes!` мають ціль на gitlink-ревізії SENS;
3. цілі з `Cargo.toml` (`[[test]]`, `[[bin]]`, `[[bench]]`, `[[example]]`)
   вказують на реальні файли — і явним шляхом, і неявним;
4. `#[path = "..."]` атрибути вказують на реальні файли.

**Чого не доводить:** що код компілюється. Типи, трейти й запозичення перевіряє
лише `cargo`. Це фільтр грубих поломок, не заміна компілятору.
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"


def run(script: str) -> bool:
    r = subprocess.run([sys.executable, str(SCRIPTS / script)], capture_output=True, text=True)
    last = (r.stdout.strip().splitlines() or [""])[-1]
    print(f"  {script}: {last or 'без виводу'}")
    return r.returncode == 0


def cargo_targets() -> list[str]:
    problems: list[str] = []
    toml = ROOT / "Cargo.toml"
    if not toml.exists():
        return problems
    text = toml.read_text(encoding="utf-8")

    for rel in re.findall(r'path\s*=\s*"([^"]+\.rs)"', text):
        if not (ROOT / rel).exists():
            problems.append(f"Cargo.toml → {rel} (немає файлу)")

    dirs = {"test": "tests", "bin": "src/bin", "bench": "benches", "example": "examples"}
    for kind, default in dirs.items():
        for m in re.finditer(rf"\[\[{kind}\]\]\s*\n((?:(?!\[\[).)*)", text, re.S):
            block = m.group(1)
            if re.search(r'path\s*=', block):
                continue
            name = re.search(r'name\s*=\s*"([^"]+)"', block)
            if not name:
                continue
            n = name.group(1)
            if not any((ROOT / default / c).exists()
                       for c in (f"{n}.rs", f"{n}/main.rs")):
                problems.append(f"[[{kind}]] {n} → немає {default}/{n}.rs")
    return problems


def path_attrs() -> list[str]:
    problems: list[str] = []
    for f in sorted((ROOT / "src").rglob("*.rs")):
        for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]', f.read_text(encoding="utf-8")):
            if not (f.parent / m.group(1)).resolve().exists():
                problems.append(f"{f.relative_to(ROOT)} → #[path] {m.group(1)}")
    return problems


def main() -> int:
    print("поверхня збірки CML:")
    ok = True
    ok &= run("check_crate_modules.py")
    ok &= run("check_include_targets.py")
    ok &= run("check_no_118_or_sid8.py")
    ok &= run("check_sid_dispatch_sync.py")
    ok &= run("check_domain_coordinates.py")

    extra = cargo_targets() + path_attrs()
    if extra:
        ok = False
        print(f"  Cargo/атрибути: {len(extra)} проблем")
        for e in extra:
            print(f"    {e}", file=sys.stderr)
    else:
        print("  Cargo/атрибути: OK")

    print("\nOK" if ok else "\nЄ ПРОБЛЕМИ", "— памʼятайте: це не компіляція" if ok else "")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
