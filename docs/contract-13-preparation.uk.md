# Підготовка CML до SENS Contract 13

**Статус: PREPARATION NOTE · НЕ ОГОЛОШУЄ СУМІСНІСТЬ З CONTRACT 13.**  
Чинний supported pin та Contract 12 лишаються незмінними до окремого migration PR.

## Межа відповідальності

- SENS володіє людським reader-ом, domain tables, точними ідентичностями, визначеннями функцій, законами, доказами та допуском.
- CML володіє compiler AST/IR, оптимізацією, target lowering і backend-механізмами.
- CML не копіює повну драбину доменів, не визначає семантику з English/українських назв, не вгадує callability за присутністю рядка і не перетворює TritStream у власну таблицю значень.
- CML отримує від SENS одну перевірену whole-program typed representation. TritStream — окремий канонічний програмний артефакт SENS, а не джерело compiler semantics для CML.

## Поточні ділянки для підготовки

| Ділянка | Поточна роль | Ціль Contract 13 |
|---|---|---|
| `src/sens_compiler_export.rs` | читає `compiler-semantic-input/1` | додати окрему версію whole-program export; v1/v2 лишити compatibility readers |
| `src/sens_domain_bridge.rs` | перевіряє exact identity, role, law/proof і pin | зберегти fail-closed верифікацію; ніколи не виводити роль самостійно |
| `src/exact_domain_export.rs` | читає vendored TSV v1 | позначити як legacy consumer після появи SENS-owned program export |
| `src/compiler.rs`, `src/ast.rs`, `src/ir.rs` | містять перехідні identity/callable paths і target lowering | зберігати exact DomainIdentity; замінити hard-coded семантичні списки на перевірені ролі SENS |
| `tests/**` | поточні Contract 12 та historical SID8/T5 fixtures | розділити стабільні semantic laws і transport-specific history |

Не змінювати producer SENS із CML. Не додавати CML-owned mirror таблиць. Не повертати byte aliases, SID8/Sens8 або fallback на старі координати.

## Новий whole-program input (робоча назва `compiler-program/1`)

Очікувані властивості майбутнього SENS export:

- версія та digest цілого артефакту;
- одна програма з контекстом та точним порядком форм;
- кожна identity містить domain + width + bits;
- SENS-перевірені signature, lowering role, law/proof references, semantic/admission status і provenance;
- явні вимоги до механізмів і target-independent result types;
- жодних surface-name-only dispatch, host byte IDs чи inferred roles.

**CML лише декодує транспорт і перевіряє authority.** Потім він створює приватний compiler IR та прив'язує допущену роль до підтриманого backend mechanism. Невідомі schema, невідомий law/proof, stale pin, неактивний status, невідома роль або відсутній backend mechanism — окрема структурована помилка.

Schema не фіксувати до погодження з SENS Contract 13 proposal; `compiler-semantic-input/2` (#664) лишається окремим compatibility кроком, не автоматичною заміною майбутнього формату.

## Першочергові перевірки

1. Exact-head baseline на поточному `master`: `git submodule update --init --recursive`, `cargo check --all-targets`, `cargo test`. Поточна задача [#723](https://github.com/juv4uk/cml/issues/723) документує відсутність цієї перевірки після Contract 12.
2. Відтворити причини червоного CI на поточному SHA, не переносити висновок зі старого коміту.
3. Для кожного export version: positive valid request, stale/mismatched authority, altered domain/width/bits, unknown role, missing law/proof, non-admitted entry, unsupported mechanism.
4. Довести, що D3:`001` і D4:`0001` — різні ідентичності, навіть за збігу payload.
5. Backend conformance перевіряти за тим самим SENS semantic witness, але окремо для кожного заявленого target.
6. Лише після нового consumer green змінювати CML supported pin або прибирати compatibility reader.

## Власність файлів / координація

- **SENS producer**: `lib/domains/**`, SENS reader, translator, export generator. CML може читати та рев'ювати, але не змінює їх.
- **CML consumer**: `src/sens_compiler_export.rs`, `src/sens_domain_bridge.rs`, `src/exact_domain_export.rs`, відповідні consumer tests.
- **CML compiler integration**: `src/compiler.rs`, `src/ast.rs`, `src/ir.rs`, target-specific tests. Не змінює SENS meaning.
- **CI owner**: чинні workflow файли; ніяких дублюючих pipeline.
- **Integrator**: синхронізує pins, перевіряє exact SHA та зводить два репозиторії після окремого handoff.

Один активний writer на кожен набір файлів. Будь-який handoff фіксує source issue, target issue, файли, базовий SHA, candidate SHA, перевірки та відомі RED. Статус `DONE` можливий лише після merge і успішного exact-head CI.

## Пов'язані задачі

- [SENS #6491](https://github.com/juv4uk/sens/pull/6491) — native reader доменних таблиць, prerequisite.
- [SENS #6383](https://github.com/juv4uk/sens/issues/6383) — один translator із повною драбиною і runtime selection.
- [SENS #6359](https://github.com/juv4uk/sens/issues/6359) — whole-program default translator (не перемикати default до parity/benchmark/owner approval).
- [SENS #6413](https://github.com/juv4uk/sens/issues/6413) — чинна розбіжність legacy mint і Zig translator.
- [CML #664](https://github.com/juv4uk/cml/issues/664) — compatibility consumer для export v2.
- [CML #687](https://github.com/juv4uk/cml/issues/687) — input loader / exact identity.
- [CML #723](https://github.com/juv4uk/cml/issues/723) — обов'язковий exact-head cargo verification.

Жоден пункт не означає, що відповідний агент уже запущений або що перевірки вже пройшли.
