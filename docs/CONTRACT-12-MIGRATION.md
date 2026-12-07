# Міграція CML на SENS Contract 12.0: обсяг і правило відображення

<!-- SPDX-License-Identifier: SEE LICENSE IN LICENSE -->

**Статус:** план, не виконано. Складено 2026-12-07 за вимірами, не за
припущеннями.

## 1. Що змінив Contract 12

Шапка `crates/sens/src/sens.rs` на 12.0:

> The `sens!` macro belonged to the historical exact-eight carrier. **It is
> removed**: the canonical semantic identity is the exact-domain carrier
> `CoreDomainIdentity` (D1–D9). No historical eight-bit carrier remains in the
> runtime.

| Що | 11.8 (`d0787a40`) | 12.0 (`a78e1e92`) |
| :--- | ---: | ---: |
| `crates/sens/src/sens.rs` | 5 335 Б, `macro_rules! sens`, `Sens8` | **338 Б**, лише `pub use CoreDomainIdentity` |
| `crates/sens/src/sid.rs` | існує (`Sid8`, `sid!`) | **відсутній** |
| `semantic_id_for_admitted_surface` | `-> Option<Sens8>` | `-> Option<CoreDomainIdentity>` |
| `lib/surface/semantic-registry.lisp` | 26 904 Б, headerless-рядки | **919 Б**, вказівник на `lib/domains/*.lisp` |
| закон `compiler-lowering-role-from-laws` | є | **немає** |

## 2. Правило відображення — виведене з таблиць, не вигадане

Усі літерали в CML — **8-бітні**. Перевірив кожен із чотирьох найчастіших проти
`lib/domains/d1..d11.lisp` на 12.0:

| Літерал | Входжень | Домен |
| :--- | ---: | :--- |
| `01011001` | 11 | **D8** |
| `00001100` | 10 + 7 | **D8** |
| `00001101` | 6 | **D8** |
| `00100111` | 5 | **D8** |

Кожен знайдено рівно в одній таблиці — **D8**, бо 8 бітів і є ширина D8. Отже
відображення механічне: `sens::sid!(XXXXXXXX)` → точна тотожність домену D8 із
тими самими бітами.

**Це не рішення про семантику, а читання таблиць.** Саме тому воно придатне для
автоматичної міграції.

## 3. Обсяг

| Що | Кількість |
| :--- | ---: |
| Літеральні `sid!`/`sens!` з бітами | **146** |
| Згадки типу `Sid8`/`Sens8` | **58** |
| Файлів | **12** |

Найбільше: `lower.rs` (40), `compiler.rs` (32), `c_backend.rs` (29),
`compute.rs` (26), `canon.rs` (16), `semantic.rs` (15), `upstream_sid_bridge.rs` (11).

## 3.1 Стратегія, яка робить міграцію перевірюваною вже зараз

**Ключовий факт:** `CoreDomainIdentity` і `domain_identity.rs` існують **і на
11.8, і на 12.0**. Тобто CML може перейти на точну доменну тотожність, **не
рухаючи пін**.

Це змінює порядок:

1. Міграція типів і літералів виконується на **поточному** піні (11.8).
2. CI на 11.8 **компілює** її — тобто дає справжню перевірку, якої локально
   немає (`static.rust-lang.org` не в allowlist, `cargo` відсутній).
3. Лише після зеленого CI пін рухається на 12.0, де лишаються два інші
   блокери (`build.rs` під реєстр-вказівник і закон у `compiler-nucleus.lisp`).

**Що вже перевірено без компілятора:** перетворення не ламає синтаксис. Скрипт
застосовано до копії, усі **77** `.rs` розібрано `tree-sitter-rust` —
**0 синтаксичних помилок**.

**Що це не доводить:** що код збирається. Типи, наявність `sens::d8` і
`const`-контекст перевірить лише `cargo`.

## 4. Чому не виконано

1. **Немає `cargo`** у середовищі — 146 правок у 12 файлах без компілятора це
   гарантована поломка, а не міграція.
2. **Конструктор не перевірений.** Шлях існує (`DomainIdentity::from_source_word`
   const, `BinarySourceWord`), але чи складається він у `const`-контексті замість
   макроса — покаже лише компілятор.
3. **Два інші блокери** (`build.rs` під реєстр-вказівник, відсутній закон у
   `compiler-nucleus.lisp`) теж потребують прогону.

## 5. Порядок роботи, коли буде тулчейн

1. Додати в CML один `const fn d8(bits: u16) -> CoreDomainIdentity` як заміну
   макроса — одна точка правди для 146 входжень.
2. Замінити `Sid8`/`Sens8` на `CoreDomainIdentity` (58 місць).
3. Переписати `build.rs` під реєстр-вказівник: він мусить читати
   `lib/domains/*.lisp`, а не headerless-рядки.
4. Відновити або замінити закон `compiler-lowering-role-from-laws`.
5. Перегенерувати `compiler-nucleus-identity-corpus-v1.tsv`.
6. Кожен крок — `cargo test`, і лише після зеленого наступний.
7. Аж потім піднімати `build-source`/`supported-pin` на 12.0.
