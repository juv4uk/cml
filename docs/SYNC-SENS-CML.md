# Синхронізація SENS ↔ CML — Contract 12.0

Перевірено 2026-12-07. Цей документ замінює попередню оцінку pin 3c301487 та враховує поточний master.

## Стан

- SENS main: a78e1e92db64d5c0e6920a7c0f86937beeed1c31.
- CML master: 40fa44f8de13ac708a7962ce7c1cc22e61e520c3.
- CML external/sens gitlink, build-source, supported-pin та observed-current закріплені на одному SENS SHA: a78e1e92db64d5c0e6920a7c0f86937beeed1c31.
- Канонічний Contract 12.0: contracts/language-contract-12.lisp, blob c0732b6403dfaf653415d3b13de94ad35a11202c.
- sens-cml-export.contract: blob 85b733c304177fb040153fadeb24fc5854cd8793, digest c016086d58cbd33b.
- SENS CI на актуальному main: run 47730736554 — success.
- CML compatibility.lisp лишається contract=(2 0), observed-upstream-contract=(12 0), status=upgrade-required. Це коректно: зміна pin не доводить повної сумісності.

Отже, upstream pin синхронізовано на Contract 12.0, але production-сумісність CML не доведена.

## Підтверджене червоне

### Генератор build.rs

build.rs читає external/sens/lib/surface/semantic-registry.lisp і шукає старий (sr/1 ...) або плоский список восьмибітних рядків. У SENS 12.0 цей файл викликає прочитати-семантичний-реєстр, який читає власні таблиці lib/domains/d1.lisp ... d10.lisp. Тому build.rs:766 завершується:

```text
cml#14: no top-level (sr/1 ...) or headerless row list found in semantic-registry
```

Це підтверджено в CML workflow 47731415224, job 146341423624, та workflow 47731440537, job 146341507070.

Проблема не в назві або форматуванні файла: генератор очікує стару семантичну модель і генерує CanonOperation.semantic_id як Sid8.

### Legacy-шлях CML

Основні canon, IR, reader/lowering, compiler, upstream bridge та backend/compute модулі ще містять Sid8, sens::sid! або sens::sens!. Contract 12.0 забороняє повертати їх як активний execution/compatibility шлях або механічно зіставляти плоский слот із доменом.

Коміт 40fa44f додає src/sens_legacy_identity.rs, але файл не включений у src/lib.rs. Не активувати його як міст виконання: це лише таблиця міграційних тверджень про старі слоти, а Contract 12 вимагає exact domain + bits + law.

### Не плутати два експорти

- sens-cml-export.contract (cml-export-1) — inventory поверхонь/ролей; сам по собі не доводить compiler admission.
- compiler-semantic-input/1 — чинна proof-carrying межа компіляторного запиту.
- PR #665 названий як /2, але його diff лишається на /1. У коментарях автор прямо застеріг не зливати його як реалізацію /2; PR не mergeable.

## Порядок безпечної міграції

1. Замінити build-time registry generator на SENS-owned exact-domain export/API. Генерувати тільки точні domain-qualified identities та перевірені authority/law/proof; не будувати SID→Dn таблиць і не виводити роль із surface, ширини або payload.
2. Перевести production reader, Canon lookup, AST та IR на DomainIdentity; протягнути SENS-verified role, law/proof, authority provenance і окремий mechanism status. Наявні sens_domain_bridge, sens_compiler_export, sens_current_lowering та current_exact_model — основа для інтеграції, а не доказ готовності root pipeline.
3. Переносити бекенди вертикальними зрізами. Кожен зріз має включати позитивні й негативні тести на domain collision, stale provenance, unallocated/research identity та blocked mechanism.
4. Перевірити на Cargo runner: fmt, check, focused tests, потім повні відповідні workflow на точному SHA. Не називати збірку зеленою до завершення реального прогону.
5. Лише після цих доказів переглядати global compatibility claim. Доки що contract=(2 0) і upgrade-required лишаються.

## Операційні обмеження

- AGENTS.md забороняє створювати нові Git-гілки; працювати з наявним master, без force-push і mass merge.
- Під'єднані локальні вузли в цій сесії offline; локальний Cargo прогін не виконано.
- PR #665 не зливався. Пін Contract 12.0 не відкочувався. Семантичних alias або legacy slot-map у production не додано.

## Критерій готовності

Синхронізацію завершено лише тоді, коли CML production pipeline споживає SENS-owned exact identity, law/proof і provenance; активні SID8/Sens8/Function8 маршрути прибрані; кожен заявлений backend має незалежні свідчення та зелені перевірки; compatibility claim відповідає доведеному перетину.