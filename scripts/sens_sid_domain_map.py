#!/usr/bin/env python3
"""Generate a conservative candidate map from legacy byte tokens to SENS domains.

This is an inventory aid only. It does not rewrite tokens, admit callables, or
grant backend mechanism permission. For each old byte, collect every historic
surface alias from the flat registry, then find all exact coordinates matching
any alias in SENS lib/domains. If aliases point to multiple coordinates, keep
the conflict visible.

The scanner recognises both upstream-qualified and CML-local macro paths:
sens::sid!, sens::sens!, crate::sid!, crate::sens!, cml::sid!, cml::sens!,
and unqualified sid!/sens!. The path changed during carrier isolation, but
the legacy literals must remain visible in the inventory.

Usage:
    python3 scripts/sens_sid_domain_map.py
    python3 scripts/sens_sid_domain_map.py --tsv docs/sid-domain-map.tsv

SENS clone lookup: SENS_CLONE, external/sens, or ../sens.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

LITERAL = re.compile(
    r"(?:[A-Za-z_][A-Za-z0-9_]*::)*(?:sid|sens)!\s*\(\s*([01]{8})\s*\)"
)
LEGACY_ROW = re.compile(r"^\s*\(([01]{8})\s")
DOMAIN_ROW = re.compile(r"^\s*\(([01]{1,11})\s")
# `sym` навмисно ВИКЛЮЧЕНО: це шорткат, а не унікальне імʼя. `+` є `sym` і в
# D6 (`max`), і в D7 (символ тексту), тож зіставлення за ним дає хибну
# неоднозначність — `plus` (D5:01010) перетворювався на «три кандидати».
# `sym` і переклади (`ук`/`укр`/`san`) ВИКЛЮЧЕНО зі зіставлення за замовчуванням.
# `sym` — шорткат (`+` є і в D6 `max`, і в D7 як символ), а переклади
# перетинаються між доменами: `остача` є `ук` і для D6 `remainder`, і для
# D8 `mod`, через що `mod` виглядав неоднозначним, хоч `en mod` є лише в D8.
# Канонічне імʼя — `en`; саме за ним і зіставляємо.
PROJECTION = re.compile(r"\((en)\s+([^()]*)\)")


def find_sens() -> Path | None:
    env = os.environ.get("SENS_CLONE")
    candidates = ([Path(env)] if env else []) + [
        ROOT / "external" / "sens",
        ROOT.parent / "sens",
    ]
    for candidate in candidates:
        if (candidate / ".git").exists():
            return candidate
    return None


def row_surfaces(line: str) -> set[str]:
    """Read all textual aliases in the known language/symbol columns."""
    values: set[str] = set()
    for match in PROJECTION.finditer(line):
        raw = match.group(2).strip()
        if not raw or raw == "()":
            continue
        value = raw[1:-1] if raw.startswith('"') and raw.endswith('"') else raw
        value = value.strip()
        if value and value != "()":
            values.add(value)
    return values


def cml_literals() -> set[str]:
    """Unique eight-bit tokens across old and CML-local macro spellings."""
    found: set[str] = set()
    for base in ("src", "tests", "examples", "benches"):
        root = ROOT / base
        if not root.exists():
            continue
        for path in root.rglob("*.rs"):
            source = path.read_text(encoding="utf-8", errors="replace")
            found.update(LITERAL.findall(source))
    return found


def legacy_surfaces(sens: Path) -> dict[str, set[str]]:
    """Historic byte to alias set from the old flat row; not semantic authority."""
    flat = sens / "lib" / "surface" / "semantic-registry.flat.lisp"
    output: dict[str, set[str]] = {}
    for line in flat.read_text(encoding="utf-8").splitlines():
        match = LEGACY_ROW.match(line)
        if match:
            output[match.group(1)] = row_surfaces(line)
    return output


def domain_ladder(sens: Path) -> dict[str, set[str]]:
    """Surface text to every exact coordinate found in the SENS domain ladder."""
    output: dict[str, set[str]] = {}
    domains = sens / "lib" / "domains"
    for path in sorted(domains.glob("d*.lisp")):
        domain = path.stem.upper()
        for line in path.read_text(encoding="utf-8").splitlines():
            match = DOMAIN_ROW.match(line)
            if not match:
                continue
            coordinate = f"{domain}:{match.group(1)}"
            for surface in row_surfaces(line):
                output.setdefault(surface, set()).add(coordinate)
    return output


def main(argv: list[str]) -> int:
    sens = find_sens()
    if sens is None:
        print(
            "SENS clone not found (SENS_CLONE, external/sens, or ../sens)",
            file=sys.stderr,
        )
        return 2

    revision = subprocess.run(
        ["git", "-C", str(sens), "rev-parse", "--short", "HEAD"],
        capture_output=True,
        text=True,
        check=False,
    )
    if revision.returncode != 0:
        print("could not determine SENS revision", file=sys.stderr)
        return 2

    legacy = legacy_surfaces(sens)
    ladder = domain_ladder(sens)
    rows: list[tuple[str, str, str, str]] = []

    for literal in sorted(cml_literals()):
        surfaces = legacy.get(literal, set())
        candidates: set[str] = set()
        for surface in surfaces:
            candidates.update(ladder.get(surface, set()))

        ordered = sorted(candidates)
        status = (
            "one candidate"
            if len(ordered) == 1
            else "decision required"
            if len(ordered) > 1
            else "no match"
        )
        rows.append(
            (
                literal,
                "; ".join(sorted(surfaces)) or "—",
                "; ".join(ordered) or "—",
                status,
            )
        )

    lines = [
        f"# SENS {revision.stdout.strip()} — candidate map only; no admission or rewrite",
        "legacy_byte\tlegacy_surfaces\tall_domain_candidates\tstatus",
    ]
    lines.extend("\t".join(row) for row in rows)
    result = "\n".join(lines) + "\n"

    if "--tsv" in argv:
        try:
            index = argv.index("--tsv")
            output = Path(argv[index + 1])
        except (ValueError, IndexError):
            print("--tsv requires an output path", file=sys.stderr)
            return 2
        output.write_text(result, encoding="utf-8")
        print(f"wrote {output} ({len(rows)} literals)")
    else:
        print(result, end="")

    one = sum(row[3] == "one candidate" for row in rows)
    ambiguous = sum(row[3] == "decision required" for row in rows)
    missing = sum(row[3] == "no match" for row in rows)
    print(
        f"\n# one candidate: {one}, decision required: {ambiguous}, no match: {missing}",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
