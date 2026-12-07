#!/usr/bin/env python3
"""Перевірка, що два джерела правди не розійшлися.

`capability-matrix.lisp` — авторитет для CI-гейтів і per-backend контрактів.
`compatibility.lisp` і `claim-authority.lisp` — другорядні, але їх читають люди
й тести.

У грудні 2026 ці файли розійшлися на три місяці: compatibility.lisp заявляв
Contract 5.0 і 6.0 як «not implemented», тоді як код і тести вже існували.
Ніщо цього не ловило, бо кожен файл перевірявся окремо.

Цей скрипт ловить саме розходження. Він не судить, який файл правильний.

Запуск: python3 scripts/check-contract-sources-agree.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def read(name: str) -> str:
    for candidate in (name, name.replace(".lisp", ".my")):
        path = ROOT / candidate
        if path.exists():
            return path.read_text(encoding="utf-8")
    raise SystemExit(f"FAIL: {name} не знайдено (перевірено також .my)")


def pair_after(text: str, marker: str, where: str) -> tuple[int, int]:
    idx = text.find(marker)
    if idx < 0:
        raise SystemExit(f"FAIL: {where}: маркер `{marker}` не знайдено")
    rest = text[idx + len(marker):]
    end = rest.find(")")
    if end < 0:
        raise SystemExit(f"FAIL: {where}: пара після `{marker}` не закрита")
    nums = [int(tok) for tok in rest[:end].split() if tok.isdigit()]
    if len(nums) < 2:
        raise SystemExit(f"FAIL: {where}: очікувалась пара (MAJOR MINOR) після `{marker}`")
    return nums[0], nums[1]


def status_of(text: str, label: str) -> str:
    idx = text.find(label)
    if idx < 0:
        raise SystemExit(f"FAIL: {label} не знайдено")
    window = text[idx: idx + 400]
    s = window.find("(status . ")
    if s < 0:
        raise SystemExit(f"FAIL: {label} без поля status")
    rest = window[s + len("(status . "):]
    return rest[: rest.find(")")].strip()


def s_expr_depth(text: str) -> int:
    """Глибина дужок поза рядками й коментарями. 0 = збалансовано."""
    depth = 0
    in_str = in_comment = escaped = False
    for ch in text:
        if in_comment:
            if ch == "\n":
                in_comment = False
            continue
        if in_str:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_str = False
            continue
        if ch == ";":
            in_comment = True
        elif ch == '"':
            in_str = True
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
    return depth


CONTRACT_FILES = (
    "compatibility.lisp",
    "capability-matrix.lisp",
    "claim-authority.lisp",
    "compute-contract.lisp",
)


# Шляхи, які декларація згадує як місце реалізації чи доказу.
REFERENCED_PATH = re.compile(
    r"(?<![\w/.-])((?:src|tests|contracts|scripts)/[\w./-]+\.(?:rs|lisp|my|py|toml))"
)


def referenced_paths(text: str) -> list[str]:
    """Витягує шляхи з полів `implemented-in` і `verified`.

    Свідомо не чіпає зовнішні артефакти без слеша (напр. `conformance.my`):
    вони лежать поза цим репозиторієм, і вимога їх існування тут була б хибною.
    """
    found: list[str] = []
    for field in ("implemented-in", "verified"):
        for match in re.finditer(rf"\({field}\b(.*?)\)\s*\)", text, re.S):
            found.extend(REFERENCED_PATH.findall(match.group(1)))
    return sorted(set(found))


def main() -> int:
    matrix = read("capability-matrix.lisp")
    compat = read("compatibility.lisp")

    failures = []

    # 1. Глобальне число мусить бути однаковим.
    from_matrix = pair_after(matrix, "(global-contract . (", "capability-matrix.lisp")
    from_compat = pair_after(compat, "(contract . (", "compatibility.lisp")
    if from_matrix != from_compat:
        failures.append(
            f"глобальний контракт: матриця {from_matrix}, compatibility {from_compat}"
        )

    # 2. Матриця не може казати, що C-бекенд має названі помилки 3.0,
    #    а compatibility — що 3.0 голий unsupported.
    if "Contract 3.0 named errors" in matrix:
        st = status_of(compat, "contract-3.0-gap")
        if st == "unsupported":
            failures.append(
                "матриця каже, що C-бекенд має названі помилки 3.0, "
                "а compatibility заявляє `unsupported`"
            )

    # 2b. Якщо матриця в global-admission записує можливість як partial/supported,
    #     compatibility не може заявляти її як unsupported. Саме це розійшлося
    #     на три місяці для 5.0 і 6.0.
    for matrix_label, compat_label in (
        ("reader-decimal-comma-5.0", "contract-5.0-decimal-separator"),
        ("canon-binder-reservation-6.0", "contract-6.0-canon-reservation"),
        ("reader-apostrophe-4.0", "contract-4.0-reader"),
    ):
        try:
            matrix_status = status_of(matrix, matrix_label)
        except SystemExit:
            continue
        if matrix_status == "unsupported":
            continue
        try:
            compat_status = status_of(compat, compat_label)
        except SystemExit:
            continue
        if compat_status == "unsupported":
            failures.append(
                f"{compat_label}: матриця каже `{matrix_status}`, "
                f"а compatibility заявляє `unsupported`"
            )

    # 2c. observed-upstream-contract мусить бути однаковим у compatibility
    #     і claim-authority: файли зливаються в один текст, і розбіжність
    #     читається людьми, навіть коли тест її не бачить.
    try:
        authority = read("claim-authority.lisp")
    except SystemExit:
        authority = ""
    if authority:
        obs_compat = pair_after(compat, "(observed-upstream-contract . (", "compatibility.lisp")
        obs_auth = pair_after(authority, "(observed-upstream-contract . (", "claim-authority.lisp")
        if obs_compat != obs_auth:
            failures.append(
                f"observed-upstream-contract: compatibility {obs_compat}, "
                f"claim-authority {obs_auth}"
            )

    # 3. Кожна часткова заявка мусить містити `partial`, інакше вона
    #    мовчки піднімає авторитет (правило contract_claim_authority_test.rs).
    for label in (
        "contract-3.0-gap",
        "contract-5.0-decimal-separator",
        "contract-6.0-canon-reservation",
    ):
        st = status_of(compat, label)
        if "partial" not in st and st != "unsupported" and "subset" not in st:
            failures.append(
                f"{label}: статус `{st}` не містить partial/unsupported/subset — "
                "це мовчки піднімає глобальну заявку"
            )

    # 4. Кожен контрактний файл мусить бути валідним S-виразом. Файл, який
    #    читають лише як текст, може роками мати зайву дужку й ніхто не бачить.
    for name in CONTRACT_FILES:
        try:
            text = read(name)
        except SystemExit:
            continue
        depth = s_expr_depth(text)
        if depth != 0:
            failures.append(f"{name}: незбалансовані дужки, глибина {depth}")

    # 5. Кожен шлях, на який посилається `implemented-in` / `verified`, мусить
    #    існувати. Раніше цього ніхто не перевіряв: запис міг роками вказувати
    #    на видалений файл, а статус `partial-implemented-pending-ci` проходив
    #    за побудовою — жодна перевірка не вимагала, щоб обіцяне підвищення
    #    колись відбулося.
    referenced = referenced_paths(read("compatibility.lisp"))
    missing = [path for path in referenced if not (ROOT / path).exists()]
    for path in missing:
        failures.append(
            f"compatibility.lisp: посилається на неіснуючий файл `{path}`"
        )

    # 6. Проєкції C-бекенду в згенерованому контракті мусять збігатися з тим,
    #    що оголошує генератор `build.rs`, і називати реальні функції.
    #    Раніше тут стояло шість імен (`prim_atom`, `prim_equalp`, …), яких у
    #    `src/c_backend.rs` не існувало: контракт описував бекенд, якого немає,
    #    і жодна перевірка цього не ловила.
    build_rs = read("build.rs")
    operations = read("contracts/cml-operations.lisp")
    backend_src = read("src/c_backend.rs")
    declared = set(
        re.findall(r'\("c", "([^"]+)"\)', build_rs)
    )
    emitted = set(
        re.findall(r'\(c \. "([^"]+)"\)', operations)
    )
    if declared != emitted:
        only_declared = sorted(declared - emitted)[:5]
        only_emitted = sorted(emitted - declared)[:5]
        failures.append(
            "build.rs і contracts/cml-operations.lisp розійшлися: "
            f"лише в генераторі {only_declared}, лише в контракті {only_emitted}"
        )
    # Позначки не є іменами функцій — їх не перевіряємо на наявність.
    C_NOTES = {
        "unsupported",
        "if-else-chain",
        "env_tuple_closure",
        "frontend_macro_expand",
        "top_level_def",
    }
    for name in sorted(emitted - C_NOTES):
        for part in name.split("/"):
            if part not in backend_src:
                failures.append(
                    f"contracts/cml-operations.lisp: C-проєкція `{name}` "
                    f"посилається на `{part}`, якого немає в src/c_backend.rs"
                )

    # 7. Кожне поле операції мусить бути однаковим у генераторі й контракті.
    #    `cml-operations.lisp` генерується `build.rs`, але лежить у дереві
    #    джерел і комітиться руками. Якщо правити лише один бік, наступна
    #    збірка поверне інше — і жоден тест цього не побачить.
    FIELD_SPECS = [
        (r'canonical_name: "([^"]+)"', "(canonical-name . \"{}\")"),
        (r'cml_ir_projection: "([^"]+)"', "(cml-ir-projection . \"{}\")"),
        (r'formal_action: "([^"]+)"', "(formal-action . \"{}\")"),
        (r'status: "([^"]+)"', "(status . {})"),
        (r'authority_owner: "([^"]+)"', "(authority-owner . \"{}\")"),
        (r'provenance_witness: "([^"]+)"', "(provenance-witness . \"{}\")"),
    ]
    # Порівнюємо КІЛЬКІСТЬ, а не наявність: значення `supported` трапляється
    # 24 рази, і перевірка «чи є хоч одне» не помітила б, що одне з них
    # замінене на `partial`. Саме так і виглядав перший варіант цієї перевірки.
    for pattern, template in FIELD_SPECS:
        from collections import Counter
        want = Counter(re.findall(pattern, build_rs))
        got = Counter()
        for value, count in want.items():
            got[value] = operations.count(template.format(value))
        for value, count in want.items():
            if got[value] != count:
                failures.append(
                    f"contracts/cml-operations.lisp: поле {template.format(value)[:44]} "
                    f"трапляється {got[value]} разів, а в build.rs — {count}"
                )

    if failures:
        print("CONTRACT-SOURCES-AGREE: FAIL")
        for f in failures:
            print(f"  - {f}")
        return 1

    print("CONTRACT-SOURCES-AGREE: PASS")
    print(f"  глобальний контракт: {from_matrix} в обох файлах")
    return 0


if __name__ == "__main__":
    sys.exit(main())
