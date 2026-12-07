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

`src/sens_legacy_identity.rs`, `src/contract12.rs` і `scripts/migrate_contract12_identity.py` вилучені, оскільки містили або могли відтворити legacy slot → domain crosswalk. `src/sens_compat.rs` лишився артефактом старого 11.8 build path: його `Sid8`/`Sens8` aliases та `sid!`/`sens!` macros делегують до `sens::Sens8`/`sens::sens!`, яких у SENS 12.0 більше немає. Це підтверджений compile blocker, а не чинний compatibility lane. Не відновлювати старі macros/types і не маскувати цей blocker alias-ом; заміна має провести SENS-owned exact identity та admission через AST/IR.

## Поточна межа

- Root CML AST/IR, parser, lowering, compiler і бекенди досі мають legacy `Sid8`/`sens::sid!`/`sens::sens!` маршрути. Вони вже не підтримуються активним SENS 12 pin і є основною причиною компіляційного RED.
- Окремий proof-carrying exact-domain candidate (наприклад, gated `current_exact_model`) не робить root CLI/compiler сумісним, доки не доведено, що production entrypoint реально його використовує.
- `build.rs` вже розширено для розпізнавання бітових токенів змінної довжини 1–11, але генератор Canon усе ще має legacy SID8 output/consumer. Парсер токенів сам по собі не є міграцією semantic authority.
- Поточний typed producer/consumer contract — `compiler-semantic-input/1`; не називати PR #665 реалізацією `/2`.
- `compatibility.lisp` лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

## Послідовність міграції

1. Додати/зафіксувати SENS-owned machine-readable exact-domain export із точним `DomainIdentity`, law, proof, authority і provenance. Не будувати його з legacy rows.
2. Зробити CML reader споживачем цього export та розділити `DomainIdentity`, callable core role і admitted execution mechanism у типах, не через aliases.
3. Провести exact identity крізь AST і IR. Legacy `Sid8` залишати лише в явно окремому 11.8 compatibility lane до видалення цього lane; не конвертувати legacy slots у нові ідентичності.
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

- CML HEAD на момент оновлення: `cf7f0fc74ae4b7757b98e2a2338d7640da47cdc5`; SENS `main` HEAD: `2c6f25b7164ad1f979e0190e5a412c31f409df1c`; CML pin/gitlink залишається exact SENS Contract 12 snapshot `a1438816cd3fa4490e592a69dcc2b9084f68d960`.
- CML `docs/PIN-MOVE-CHECKLIST.md` класифікує 258 різних SID8 literals: 29 мають однозначного кандидата (233 входження), 3 неоднозначні (18 входжень), 3 без кандидата (7 входжень). Кандидатна відповідність назви не є правом механічно конвертувати 8-бітний слот у домен; кожен перенос мусить використовувати SENS-owned exact identity, law/proof та admission.
- D1 replay `47738542767` на SHA `a05e523` пройшов build.rs, але завершився RED на Rust compile: 353 помилки, переважно відсутні `sens::sid!`, `sens::sens!`, `Sid8`/`Sens8`, плюс застарілий двопольовий match `Value::Pair`.
- Останній дефект `Value::Pair` виправлено в CML commit `ca68733bfd040b08e933ec4563272485ee409c77`: C1 initializer тепер читає `PairNode.head`/`PairNode.tail`, як визначає SENS 12. Запущені на цьому SHA C1→C2 `47738905322` і fixed-point witness `47738905323` на момент checkpoint ще `in_progress`; результат не заявляти як PASS.
- Diagnostic audit `47738542754` — success лише для аудиту legacy API, не production build. Global compatibility claim залишається `upgrade-required`.
- SENS CI на pinned SENS snapshot `b987d273...` завершився success (`47737781047`); SENS `main` після цього отримав документаційний HEAD `2c6f25b...`. Не плутати CI snapshot і новіший docs-only HEAD.
