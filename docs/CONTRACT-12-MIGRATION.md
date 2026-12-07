# Міграція CML на SENS Contract 12.0

**Статус:** план і межі міграції; повна підтримка не реалізована. Перевірено 2026-12-07.

## Канонічні факти · стан після pin-move

- SENS Contract 12.0 normative authority blob: `c0732b6403dfaf653415d3b13de94ad35a11202c`; root `language-contract.lisp` blob: `1f4a1bb167c518b31c735249b2a05834c6cb254d`. SENS `main` observed HEAD at this checkpoint: `2c6f25b7164ad1f979e0190e5a412c31f409df1c`.
- **CML усі build pins уже переведені на SENS 12.0** у owner-directed commit `6fc5a5b09ec5f25929a5063b93ca2ad4d4a9ebdd`: `build-source`, `supported-pin`, `observed-current`, `sens-build-source`, `observed-sens` і `external/sens` gitlink — `a1438816cd3fa4490e592a69dcc2b9084f68d960`. Заборонено повертати 11.8 лише для зеленого CI; очікуваний RED має залишатися видимим до порту.
- CML Cargo graph синхронізований із SENS 12 package `sens 0.42.3` у `Cargo.lock` (commit `05bf7fc650fac54dbe48d5add99d4201f5c0c2ee`). Dependency resolution не доводить, що CML root compiler компілюється.
- `compatibility.lisp` навмисно лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`; pin move не є заявою повної Contract-12 сумісності.
- `sens-cml-export.contract` та `semantic-registry.flat.lisp` є inventory/projection артефактами. Вони не замінюють SENS-owned `DomainIdentity`, law, proof, provenance або compiler admission.
- Останній CML `master` на момент запису: `cf7f0fc74ae4b7757b98e2a2338d7640da47cdc5`. SENS authority owner і CML compiler implementer залишаються різними межами відповідальності.

## Чому не можна зробити масову заміну SID8

Історичний `Sid8` — плоский слот старого реєстру, а не пара `(domain, bits)`. Його довжина не доводить належність до D8, а числове значення не можна інтерпретувати як координату домену. Тому:

- Заборонено перетворювати `sens::sid!(XXXXXXXX)` на `D8(XXXXXXXX)` або на інший домен за таблицею legacy slot → domain.
- `CoreDomainIdentity` — обмежена callable-підмножина, а не універсальний контейнер D1–D11. Його не можна розширити через alias або трактувати як `DomainIdentity`.
- `DomainIdentity` має зберігати точну ширину, payload і домен. Додатково потрібні SENS-owned law/proof/authority provenance і окремий CML mechanism status.
- `defmacro` не має підтвердженої координати в чинній драбині й лишається fail-closed. `equalp?`, `not-greaterp?` та `not-lessp?` мають окремі exact-Q записи, але їхні історичні восьмибітні поля самі по собі не є Contract-12 `DomainIdentity`; не виводити домен або викличність із цих значень без SENS-owned typed rule/proof.

`src/sens_legacy_identity.rs`, `src/contract12.rs` і `scripts/migrate_contract12_identity.py` вилучені, оскільки містили або могли відтворити legacy slot → domain crosswalk. Поточний `src/sens_compat.rs` — CML-local `LegacyByteToken(u8)` із внутрішніми історичними aliases `Sid8`/`Sens8` та `crate::sid!`/`crate::sens!`; він більше не делегує до upstream SENS macros/types і не є 11.8 build lane. Носій збережений лише для історичного byte transport/fixtures: він не має домену чи ширини та не може конвертуватися в `DomainIdentity`/`CoreDomainIdentity`.

## Поточна межа

- Механічне upstream API від'єднання завершене: у `src/` і `tests/` більше немає `sens::sid!`/`sens::sens!`; старі байти збережені тільки як CML-local `LegacyByteToken` у внутрішніх compatibility fixtures. Це не видаляє byte-based `Expr::Sid`/`Ir::Sid` з root AST/IR.
- `src/ast.rs` уже має `Expr::DomainIdentity(sens::DomainIdentity)` поряд із legacy `Expr::Sid`; `src/ir.rs` і стандартний lowerer ще не мають повного exact-domain виконуваного шляху. Голий `DomainIdentity` fail-closed, доки не є SENS-verified call/role/law/proof/provenance та не зв'язаний із CML-private mechanism.
- Commit `a511e49a71ab256c9bcdc55078ecd1cd112d79cc` у `src/upstream_sid_bridge.rs` переносить exact `DomainIdentity` без втрати ширини й відхиляє `ExprKind::Sid` у current bridge. Це структурний прогрес, але не доказ production CLI або всіх backends.
- Окремий typed producer/consumer `compiler-semantic-input/1` та `sens_current_lowering` перевіряють вузький 9-запитний D3/D4 compiler nucleus. Gated `current_exact_model` і isolated candidate не означають, що стандартний root CLI/compiler уже використовує повний поточний SENS pipeline.
- `build.rs` вже розширено для розпізнавання бітових токенів змінної довжини 1–11, але генератор Canon усе ще має legacy SID8 output/consumer. Парсер токенів сам по собі не є міграцією semantic authority.
- Поточний typed producer/consumer contract — `compiler-semantic-input/1`; не називати PR #665 реалізацією `/2`.
- `compatibility.lisp` лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

## Послідовність міграції

1. Додати/зафіксувати SENS-owned machine-readable exact-domain export із точним `DomainIdentity`, law, proof, authority і provenance. Не будувати його з legacy rows.
2. Зробити CML reader споживачем цього export та розділити `DomainIdentity`, callable core role і admitted execution mechanism у типах, не через aliases.
3. Провести exact identity крізь production AST, IR, parser/lowerer і root CLI. CML-local `LegacyByteToken` залишати лише у явно відокремлених історичних serialization/fixture paths; не називати це 11.8 supported lane і не конвертувати legacy slots у нові ідентичності.
4. Портувати кожен backend вертикально. Тести мають охоплювати collision між доменами з однаковим payload, stale provenance, unsupported/research identity, blocked mechanism і фізичне виконання.
5. **Pin move уже виконаний за прямою директивою власника** до завершення порту. Не відкотити його до 11.8 для зеленого CI; тепер мігрувати root parser/lowerer/compiler/backend на exact-domain шлях і вимагати exact-head CI.
6. Лише після цих свідчень переглядати global compatibility claim.

## Операційні застереження

- Не створювати нові гілки, не force-push і не робити mass merge.
- Не зливати PR #665 як schema `/2`; не зливати PR #705 без повної перевірки.
- Жоден CI audit із назвою diagnostic/non-release не є доказом release build.
- Не підміняти відсутній локальний Cargo run заявою про локальну перевірку; використовувати exact-head GitHub Actions.

**Критерій готовності:** CML root production pipeline приймає SENS-owned exact-domain identities, law/proof/authority та provenance; немає активних SID8 compatibility projections у Contract 12 execution path; кожен заявлений backend має позитивні й негативні свідчення; exact-head CI зелений.

## Актуальний checkpoint перевірки · 2026-12-07

- CML `master` на момент оновлення: `bd8c859fd0ad135999d09f1393768368356f3ad3`; SENS `main`: `229ebbe06e8ea04b2d2bca485eda1b680c331f1b`; build-source/supported-pin/gitlink — `a1438816cd3fa4490e592a69dcc2b9084f68d960`; `Cargo.lock` — SENS `0.42.3`.
- Механічні посилання на upstream `sens::sid!`/`sens::sens!` у `src/` та `tests/` прибрані. Внутрішній CML `LegacyByteToken` лишається opaque byte transport only; aliases `Sid8`/`Sens8` не є SENS identities і не мають входити в Contract-12 execution.
- Exact bridge commit `a511e49a71ab256c9bcdc55078ecd1cd112d79cc` переносить `ExprKind::DomainIdentity` у CML AST без втрати ширини та повертає fail-closed для `ExprKind::Sid`. Окремо `src/sens_current_lowering.rs` споживає SENS-owned typed compiler export (9 D3/D4 запитів), перевіряє law/proof/provenance і тільки після цього обирає CML mechanism.
- Root port усе ще неповний: `Expr::Sid(LegacyByteToken)` та `Ir::Sid(LegacyByteToken)` залишаються в legacy AST/IR; lowerer відхиляє bare DomainIdentity без verified role/mechanism. Стандартний root CLI і backend parity не підтверджені. `compatibility.lisp` залишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `upgrade-required`.
- CML exact-head workflow після bridge + rustfmt commit: D1 replay `47741134376`, C1→C2 `47741134454`, current-SENS→WSM x86 bridge `47741134455` на SHA `bd8c859`. На момент checkpoint усі були `in_progress`; PASS не заявляти. Попередній D1 на `2cae462` завершився на rustfmt; exact whitespace defect у `src/x86_freestanding.rs` виправлено в `bd8c859`.
- Останній завершений D1 compile спроба на ранішому SHA `51d5ad1` показала 9 E0308/E0277 навколо `CoreDomainIdentity` і legacy byte APIs. Bridge `a511e49` адресує втрату ідентичності, але його compile/conformance підтвердження має дати новий D1/C1, а не припущення з diff.
- SENS `main` і CML `observed-current` не слід змішувати з pinned SENS `a1438816`. Семантична неоднозначність D6/D8 `mod` і інші ратифікаційні питання залишаються fail-closed. Жоден diagnostic audit/non-release не є production build PASS.
