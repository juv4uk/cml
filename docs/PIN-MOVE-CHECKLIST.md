# Чекліст переходу CML на SENS Contract 12.0

<!-- SPDX-License-Identifier: SEE LICENSE IN LICENSE -->

**Призначення.** Одна сторінка, за якою можна виконати перехід, коли буде
рішення власника й `cargo`. Кожен пункт — з файлом і рядком, перевіреними
самостійно, а не взятими з чужого звіту.

**Стан:** перехід не виконано. `build-source` = `d0787a40` (11.8),
`observed-current` = `a78e1e92` (12.0).

## A. Механічне — не залежить від рішення власника

| № | Що | Де | Стан |
| :--- | :--- | :--- | :--- |
| A1 | Приймати обидві кореневі форми профілю CPU: `(cpu-profile/1` і `(cpu-profile-1` | `src/cpu_profile.rs:78-92` | **зроблено** |
| A2 | `x86-lower-add-u64-forms` → на 12.0 **0 входжень** (перейменовано на `машина-знизити-додавання-беззнакових-64-до-форм`) | `tests/upstream_machine_form_bridge_test.rs:39` | **зроблено** (приймає обидві назви) |
| A2b | Те саме імʼя в асерції вмісту файлу | `tests/upstream_machine_form_drift_guard_test.rs:61` | треба — належить C5, бо вимагає переогляду моста |
| A3 | Поле `compiler_nucleus_sha256` зникло зі структури SENS | `src/sens_c1_artifact.rs:170` | **зроблено** (хеш обчислюється локально) |
| A4 | `assert_eq!(…, "11.8")` — єдина жорстка версія в коді | `src/sens_domain_bridge.rs:442` | треба **разом із піном**: читає `external/sens/language-contract.lisp`, тож значення залежить від gitlink |
| A5 | `semantic_id_for_admitted_surface` → `Option<CoreDomainIdentity>` | `src/canon.rs:43,47,61`, `src/lower.rs:454,899,912`, `src/upstream_sid_bridge.rs:80` | треба |
| A6 | `ExprKind::Sid`/`Call` payload → `CoreDomainIdentity` | `src/parser.rs:270`, `src/upstream_sid_bridge.rs:29`, `src/sens_c1_artifact.rs:541`, `src/sens_current_lowering.rs:361,434` | треба |

## B. Піни й вендорені артефакти — робити ОДНИМ комітом

| № | Що | Де |
| :--- | :--- | :--- |
| B1 | `build-source-sha`, `supported-pin-sha` | `upstream-revisions.lisp:28,30` |
| B2 | gitlink `external/sens` | `git update-index --cacheinfo 160000,<sha>,external/sens` |
| B3 | `revision-sha` **і** `contract-git-blob` моста | `contracts/upstream-machine-form-bridge.lisp:8,10` |
| B4 | `sens-build-source-sha` | `compatibility.lisp:78` |
| B5 | Вендорений контракт | `contracts/my-lisp/language-contract.lisp` + `contracts/my-lisp/lock.lisp` |

**B3 — найнебезпечніший пункт.** Блоб і SHA — окремі поля, і оновлення одного не
тягне друге. За сесію ця помилка сталася **тричі**. Перевіряти
`git -C external/sens rev-parse <sha>:lib/machine/lowering/semantic-x86-64.lisp`
і звіряти з задекларованим.

## C. Залежить від рішення власника

| № | Що | Чому рішення |
| :--- | :--- | :--- |
| C1 | `equalp?` (`00011100`) і `defmacro` (`00001010`) | плоскі слоти; SENS дає **проєкції**, а `K12.6` забороняє брати проєкцію за допуск до виклику |
| C2 | Корпус `conformance.lisp`: 239 → 42 рядки, `compiler-corpus` зник | треба вибрати нові селектори для 5 тест-файлів |
| C3 | У корпусі немає `(mod …)` | `tests/exact_q_mod_x86_vertical_test.rs:41` — новий witness або зміна критерію |
| C4 | Немає `(/ 5 6 8 7)` і `(- (/ 1 3))` | `tests/exact_rational_upstream_authority_test.rs:96-105` — 2 з 5 кейсів |
| C5 | Дрейф-гард моста вимагає «explicit machine-form bridge review» | `tests/upstream_machine_form_drift_guard_test.rs:43-53` |

## D0. Правило `/1` → `-1` — і його точна межа

Contract 12 прибрав скісну риску з назв кореневих форм: `cpu-profile/1` →
`cpu-profile-1`, `domain-table/1` → `domain-table-1`.

**Перевірив, скільки таких форм CML реально читає з файлів SENS — рівно дві:**

| Форма | Де читається | Стан |
| :--- | :--- | :--- |
| `cpu-profile/1` → `cpu-profile-1` | `src/cpu_profile.rs` | **зроблено** (приймає обидві) |
| `domain-table/1` → `domain-table-1` | `build.rs` (розділ D) | треба |

Решта схожих рядків у CML — **власні ідентифікатори CML**, не корені з SENS:
`machine-lowering-boundary/1` (`src/machine_boundary.rs:16`) і
`compiler-semantic-input/1` (константи й доккоментарі). Їх **не чіпати** — вони не
залежать від піна, і «виправлення» зламало б протокол CML.

Це та межа, яку легко перетнути: виглядає однаково, а природа різна.

## D. `build.rs` — шлях міграції з'явився, поки я писав цей документ

**Спершу я записав, що всі три оголошені шляхи мертві. Це вже не так — перевірив
і виправляю.**

`build.rs:847` шукає кандидатів у такому порядку: `semantic-registry.flat.lisp`,
`.lisp`, `.wsm`.

| Кандидат | Стан на `a1438816` (observed) | На піні збірки `d0787a40` (11.8) |
| :--- | :--- | :--- |
| `semantic-registry.flat.lisp` | **існує**, 20 712 Б | немає |
| `semantic-registry.lisp` | 919 Б, заголовок-вказівник | 26 904 Б, headerless-рядки |
| `semantic-registry.wsm` | немає | немає |
| `sens-domain-export-v1.tsv` | немає | немає |

**Формат `.flat.lisp` — саме той, який `build.rs` уже приймає:** headerless-рядки
`(8-бітний-id (простір поверхня) …)`, 181 рядок, усі id 8-бітні. Тобто
`parse_all` + пошук «список рядків» спрацює без змін.

Шапка файлу прямо називає його призначення: «проєкція для зовнішніх споживачів…
Споживачі, що читають файл, а не виконують SENS (наприклад, `build.rs` компілятора
CML), беруть цей файл».

**Отже `build.rs` на 12.0 може не змінюватися взагалі** — за умови, що пін рухається
на ревізію, де цей файл уже є.

**Що лишається перевірити при русі піна:** що 181 рядок `.flat.lisp` покриває всі
поверхні, які CML споживає (сьогодні їх дає 26 904-байтовий реєстр 11.8). Це
порівняння множин, і його треба зробити до переходу, а не після.

## E. Порядок

1. A1-A6 на **поточному** піні, де все ще збирається.
2. `cargo test` зелений — це єдина перевірка, яку неможливо замінити статичною.
3. B1-B5 одним комітом.
4. C1-C5 за рішенням власника.
5. D — переписування `build.rs`, після якого пін стає можливим.

**Не робити крок 3 до кроку 2.** Пін на ревізії, яка не збирається, — це не
прогрес, а неправдиве твердження в репозиторії.
