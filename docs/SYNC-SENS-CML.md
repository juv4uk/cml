# Синхронізація SENS ↔ CML — Contract 12.0

Перевірено 2026-12-07. Цей документ фіксує фактичний стан після невдалої спроби підняти CML build pin без порту API.

## Стан репозиторіїв

- SENS `main` / чинна нормативна ціль: `a78e1e92db64d5c0e6920a7c0f86937beeed1c31` (Contract 12.0).
- CML `master` на момент запису: `4ccf47451fef50086e81a930210b88261a15ff74`.
- CML `external/sens` gitlink, `build-source` і `supported-pin`: `d0787a40fcea36501747732aa61b6de19fe29c70` (SENS 11.8), як тимчасова база для компіляції існуючого CML.
- CML `observed-current`: `a78e1e92db64d5c0e6920a7c0f86937beeed1c31` (SENS Contract 12.0).
- Нормативний Contract 12.0 blob: `c0732b6403dfaf653415d3b13de94ad35a11202c`.
- `sens-cml-export.contract`: blob `85b733c304177fb040153fadeb24fc5854cd8793`, digest `c016086d58cbd33b`; schema `cml-export-1`. Це inventory, не compiler admission.
- SENS CI run `47730736554` на `a78e1e92` — success.
- CML `compatibility.lisp`: `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

**Висновок:** джерело семантики вже Contract 12.0, але CML ще не є Contract-12 compiler. Пін 11.8 — тимчасова build-compatibility межа; не подавати це як підтримку 12.0 і не підіймати gitlink до завершення порту.

## Підтверджені блокери

### 1. CML build із SENS 12.0

На pin `a78e1e92` історичний генератор `build.rs` не може прочитати поточний `lib/surface/semantic-registry.lisp`: замість `(sr/1 ...)` або плоских восьмибітних рядків SENS 12.0 викликає свій reader, який бере ідентичності з `lib/domains/d1.lisp` … `d10.lisp`. У workflow `47731415224` job `146341423624` і `47731440537` job `146341507070` зафіксована зупинка на `build.rs:766` до Rust-компіляції.

Генератор також створює `CanonOperation.semantic_id: Sid8`. Це застаріла модель: у Contract 12 тотожність = exact bits + exact domain + admitted/proved law. Виправленням не є перейменування типу, `u8` alias або плоска slot→domain таблиця.

### 2. Активні старі CML шляхи

Production `canon`, AST/IR, reader/lowering, `compiler.rs`, upstream bridge та частина backend/compute коду ще мають історичні `Sid8`, `sens::sid!` або `sens::sens!` залежності. Поточні candidate-модулі `sens_domain_bridge`, `sens_compiler_export`, `sens_current_lowering` і `current_exact_model` не доводять, що root CLI/compiler уже використовує exact-domain pipeline.

`src/sens_legacy_identity.rs` зараз підключений як приватний Rust-модуль (не `pub mod`) з внутрішніми fail-closed тестами. Він не має стати production compatibility dispatcher: Contract 12 забороняє виконувані SID8/Sens8/Function8 шляхи й семантичні зіставлення за старими слотами.

### 3. Compiler export

- SENS producer / CML typed consumer наразі працюють зі схемою `compiler-semantic-input/1`, вузько D3/D4 (9 запитів).
- `sens-cml-export.contract` (`cml-export-1`) — окремий surface/role inventory; він не заміняє law/proof/authority intake.
- PR #665 названий як `/2`, однак його актуальний diff лишається на `/1`; PR не зливати як schema v2.

### 4. CI та інструментарій

- CML run `47731440537` був червоним на попередньому SENS 12.0 gitlink: nested Cargo звернувся до SENS pinned Rust `1.99.0`, якого тоді не було встановлено в runner, а workflow зупинився ще на захопленні Cargo graph.
- У поточному CML workflow додано явне встановлення SENS Rust `1.99.0` поряд із CML `1.88.0` і Zig `0.16.0`.
- Exact-head run `47732314157` на CML SHA `4ccf47451fef50086e81a930210b88261a15ff74` був `in_progress` під час останньої перевірки. Статус цього виправлення — `PENDING/NOT_VERIFIED`, а не PASS.

## Порядок міграції

1. Тримати `build-source/supported-pin` на останньому збірному API до появи exact-domain порту; лишати `observed-current` на Contract 12.0 для drift intake.
2. Переписати build-time generator на SENS-owned exact-domain export/API. Не читати старі SID8 rows як активну ідентичність і не вигадувати mapping з ширини, slot чи surface name.
3. Зробити exact-domain reader, Canon resolution, AST і IR основним production шляхом. Carry `DomainIdentity`, SENS-verifiable law/proof/authority provenance, explicit execution role та mechanism status окремими даними.
4. Переносити кожен backend вертикально й fail-closed. Для кожного зрізу: exact-domain collision, stale provenance, unallocated/research identity, blocked mechanism, positive/negative oracle parity та фізичне виконання.
5. Прогнати `cargo fmt --check`, `cargo check --workspace`, focused tests і відповідні GitHub workflows на одному exact SHA. Лише після цього переглядати global compatibility claim.

## Операційні обмеження та виконані зміни

- Під час цього зрізу оновлено `docs/SYNC-SENS-CML.md`, `docs/CURRENT.md` і контекст міграційної задачі з точним поділом build pin / observed-current.
- Коміт `63d8a6b` прибрав `sens_legacy_identity` з публічного API; пізніше паралельний коміт `4ccf474` залишив його приватним модулем для внутрішніх тестів.
- Не створювалися нові гілки з цього робочого потоку; PR #665 і PR #705 не зливалися.
- Локальні робочі вузли були offline, а Notion Custom Agents API недоступний через entitlement; локальні субагенти й локальний Cargo run тут не запущено.

## Критерій завершення

Contract 12.0 можна оголосити підтримуваним у CML лише коли головний production pipeline споживає SENS-owned exact identities, law/proof і provenance, усі активні SID8/Sens8/Function8 execution/compatibility projection шляхи прибрані, кожен заявлений backend має позитивні й негативні свідчення, а exact-head CI зелений.