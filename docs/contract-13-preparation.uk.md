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
| `tests/**` | весь чинний Contract 12 набір та legacy fixtures | усі старі тести стають history; новий Contract 13 suite створюється окремо з replacement witnesses |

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

## Перехід усіх старих тестів до історії

Contract 13 не використовує тести попередніх контрактів як нормативний acceptance-набір. Усі старі CML unit/integration/target tests, fixtures, golden outputs та workflow evidence зберігаються в історичному шарі `tests/history/contract-12/**` (або окремому historical snapshot для inline test modules), із початковим SHA та provenance.

Новий `tests/contract-13/**` формується окремо з requirements: whole-program export validation, exact identity, law/proof/admission, backend mechanism, negative input, reproducibility та target-specific witness. Кожний старий обов'язковий інваріант має новий Contract 13 witness до того, як старий тест вилучається з default CI. У CI Contract 13 немає прихованого запуску старих Contract 12 tests.

Не видаляти історичні source/tests або журнали. Для кожного перенесення вести `migration-map.tsv`: old test path/name, old SHA, archived path, new requirement, new test/witness, CI run. Inline `#[cfg(test)]` модулі не можна просто вимкнути без snapshot і replacement test.

## Пов'язані задачі

- [SENS #6491](https://github.com/juv4uk/sens/pull/6491) — native reader доменних таблиць, prerequisite.
- [SENS #6383](https://github.com/juv4uk/sens/issues/6383) — один translator із повною драбиною і runtime selection.
- [SENS #6359](https://github.com/juv4uk/sens/issues/6359) — whole-program default translator (не перемикати default до parity/benchmark/owner approval).
- [SENS #6413](https://github.com/juv4uk/sens/issues/6413) — чинна розбіжність legacy mint і Zig translator.
- [CML #664](https://github.com/juv4uk/cml/issues/664) — compatibility consumer для export v2.
- [CML #687](https://github.com/juv4uk/cml/issues/687) — input loader / exact identity.
- [CML #723](https://github.com/juv4uk/cml/issues/723) — обов'язковий exact-head cargo verification.

Жоден пункт не означає, що відповідний агент уже запущений або що перевірки вже пройшли.

## Фактичні блокери compiler integration · exact master snapshot

Це інвентар механізму, а не заява про готовність:

- CML standard CLI path і далі використовує CML-owned parser → MacroExpander → lowerer → backend. Він компілює CML/Lisp frontend, а не доводить компіляцію української SENS-програми.
- Поточний SENS lowerer у src/sens_current_lowering.rs має CURRENT_COMPILER_CLOSURE_SIZE = 9 — фіксовану closure D3/D4. Це вузький nucleus witness, не general whole-program compiler.
- src/compiler.rs ще містить hard-coded whitelist callable DomainIdentity для legacy Ir::Sid / backend dispatch. Цей список не можна переносити в Contract 13 як другу семантичну таблицю; CML має споживати лише SENS-verified lowering role + proof/admission і мапити їх на backend mechanism.
- src/sens_compiler_export.rs читає compiler-semantic-input/1. Він не є майбутнім compiler-program/1 і не може сам визначити його schema. До producer handoff лишається тільки compatibility reader.
- CML #723 залишається P0: exact master SHA + pinned external/sens gitlink, submodule init, cargo check --locked --all-targets і cargo test --locked із збереженими логами. Успішний Cargo build не замінює end-to-end compiler witness.

Жоден із цих блокерів не виправляється створенням CML-owned domain table, surface parser або callable registry. Спочатку SENS має передати узгоджений і verified whole-program artifact; лише після цього CML додає вузький consumer/backend lane з окремими позитивними й негативними тестами. До такого handoff не змінювати supported pin, не видаляти Contract-12 reader і не заявляти C13 compatibility.

