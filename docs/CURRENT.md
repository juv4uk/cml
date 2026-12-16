# CML — чинна точка входу та стан інтеграції з SENS

## Чинний checkpoint · 2026-12-16

- **CML build/support pin:** 325b85b461252558c000ff5bc74e3c94d04cd9ed — API-only backport на базі SENS Contract-12 SHA a1438816cd3fa4490e592a69dcc2b9084f68d960. Відкрито вже наявний exact-domain lowerer (pub(crate) → pub + root re-export) і додано тест API. Root language-contract.lisp лишився blob 1f4a1bb167c518b31c735249b2a05834c6cb254d; normative Contract-12 blob c0732b6403dfaf653415d3b13de94ad35a11202c не змінювався.
- **Observed SENS main:** 3a589cbaa48360ba8b88413e93a9a5dd022312ea; root language-contract.lisp має blob af3d062d33fdfbe09cbcb76e5a63cf034393ab66 і зазначає Contract 13 ratification. Це тільки drift/intake reference, не build pin і не підтримка Contract 13.
- **Exact-domain споживачі:** current source, canonical T5, C1 evidence та SLOT oracle використовують sens::lower_exact_domain_program; історичний lower_program лишився для legacy входів.
- **Depth guard:** AST/IR/quoted data перевіряються ітеративно до рекурсивних проходів, спільний ліміт — 256; let* будується ітеративно. Коміти: 3ca6ebf, b9db658, 4709a69.
- **Перевірки:** основний CML CI disabled_manually; спеціалізовані exact-head workflows мають підтвердити результати. PASS не заявляється до фактичного завершення.

## Історичний checkpoint: SENS Contract 12.0 · 2026-12-07

**Знімок перевірено проти CML `master` `a9603259ca07815baf229703ae410ce3bd5d7ce2` та SENS `main` `229ebbe06e8ea04b2d2bca485eda1b680c331f1b`.**

- **Семантична влада:** SENS Contract 12.0. Нормативний `contracts/language-contract-12.lisp` має blob `c0732b6403dfaf653415d3b13de94ad35a11202c`; root authority та CML-вендорений `language-contract.lisp` мають blob `1f4a1bb167c518b31c735249b2a05834c6cb254d`.
- **Pin-канали:** `build-source`, `supported-pin` і `external/sens` gitlink узгоджені на SENS SHA `a1438816cd3fa4490e592a69dcc2b9084f68d960` (Contract 12.0). `observed-current` окремо вказує на `229ebbe06e8ea04b2d2bca485eda1b680c331f1b`. Це свідоме розділення: рух observed-current не змінює build substrate і не підвищує compatibility claim. `Cargo.lock` використовує pinned SENS package.
- **Видалений API-шар:** `src/sens_compat.rs`, локальний byte-carrier та upstream `sens::sid!`/`sens::sens!`-сумісність вилучені. Назви типу `LegacyByteToken`, `Sid8`, `Sens8` більше не є робочими типами CML. Не повертати alias/shim, який знову надасть байту статус мовної тотожності.
- **Залишковий root AST/IR борг:** `Expr::Sid(sens::DomainIdentity)` і `Ir::Sid(sens::DomainIdentity)` ще існують як перехідні вузли стандартного lowerer/backend. Сам факт заміни типу на `DomainIdentity` не робить такий вузол proof-carrying `DomainCall` і не доводить закон, роль чи backend admission. Їх треба або перевести через SENS-verified role/proof/provenance та CML mechanism, або відхиляти до завершення порту.
- **Перевірений compiler nucleus:** `sens_current_lowering` читає SENS-owned `compiler-semantic-input/1`, перевіряє identity, lowering role, law/proof і authority provenance, а далі створює CML-private mechanism IR. Поточна closure — 9 D3/D4 compiler requests; це не повна підтримка всього Contract 12, не повний CLI та не паритет кожного backend.
- **Без byte crosswalk:** `docs/sid-domain-map.tsv` прямо лишається candidate map only — не admission і не дозвіл на переписування. Зіставлення за `en` уточнено; `mod` тепер має один EN-кандидат D8. Два випадки залишаються невирішеними: `equalp?` (немає однозначної канонічної тотожності) та `map` (однакова EN-поверхня в D6 і D8). Не створювати для них ідентичність або позитивний witness припущенням.
- **Видалені мертві проєкції:** bridge більше не має `address_of`/`surface_of` byte-projection helper-ів; прибрані вигадані unreachable identities для `defmacro`. Перенесені координати не є самодостатнім доказом callable role чи механізму.
- **Активний legacy маршрут ще не закритий повністю:** стандартні `lower.rs`, `compiler.rs` і C backend досі мають гілки на `Ir::Sid`/попередній callable dispatch; у `compatibility.lisp` ще є історична згадка SID8-сумісних callable форм. До їхнього видалення/переведення не заявляти глобальний Contract 12 cutover. Негативні тести й guards, що доводять відхилення старої форми, зберігати; вони не є compatibility implementation.
- **CI / поточний RED:** canonical rustfmt workflow `47742223657` завершився success. D1 run `47742390615` на кодовому SHA `e1ee5e6b849e5dc10309a173524bc6b193bcc11d` пройшов `Format`, але впав на `Target ABI v11 and SENS width authority`: `rustc` видав 240 помилок, 224 з них у згенерованому `OUT_DIR/canon_spellings.rs`, бо `build.rs` досі генерує `use crate::sens_compat::LegacyByteToken` і старі `crate::sens!`/SID-шляхи; ще 16 помилок у `src/c_backend.rs`, `src/compiler.rs`, `src/compute.rs`, `src/lisp_asm_vertical.rs`, `src/semantic.rs`, `src/upstream_sid_bridge.rs`, `src/canon.rs`, `src/lower.rs` та `src/ast.rs`, зокрема `CoreDomainIdentity` ↔ `DomainIdentity`. Повний діагностичний audit `47742331522` зафіксував `candidate_full_cml_compiles=false`, 317 діагностик проти базових 142; це audit, не release build. C1→C2 `47742446939` на SHA `a9603259ca07815baf229703ae410ce3bd5d7ce2` ще був in progress на SENS export integration. Після нього master рухався до `58acba1d` (lock correction), тому exact-head зелений результат не заявлено. RED не маскувати порогами, ignore чи поверненням legacy shim.
- **Заява сумісності:** `compatibility.lisp` лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`. Піднімати заяву можна тільки після proof-carrying root entrypoint, видалення/відхилення старих execution nodes та exact-head positive/negative conformance на кожному заявленому backend.

**Правило інтеграції:** SENS володіє semantic identity, law, proof та execution role; CML володіє AST/IR/lowering і target mechanism. Працювати на чинному `master`, не створювати дубль PR/гілки, не просувати observed pin замість підтримуваного, не повертати byte-slot fallback і не трактувати історичну документацію як активну реалізацію.

> Нижче збережено датовані snapshots для походження. Вони не є актуальним описом executable tree; цей checkpoint має пріоритет.

## Історичний checkpoint до pin-move · 2026-12-07

- **Нормативна влада:** SENS Contract 12.0, blob `c0732b6403dfaf653415d3b13de94ad35a11202c`; observed-current = SENS `a1438816cd3fa4490e592a69dcc2b9084f68d960`. CML `contracts/my-lisp/language-contract.lisp` і SENS root `language-contract.lisp` мають однаковий blob `1f4a1bb167c518b31c735249b2a05834c6cb254d`.
- **Канали збірки:** build-source, supported-pin і gitlink `external/sens` — усі на SENS Contract 12.0, SHA `a1438816cd3fa4490e592a69dcc2b9084f68d960`; observed-current тоді вказував на `a1438816cd3fa4490e592a69dcc2b9084f68d960`; **на 2026-12-07 він перейшов на `229ebbe06e8ea04b2d2bca485eda1b680c331f1b`** — див. актуальний рядок вище. Це тимчасова збірна база, а не зміна нормативної мовної цілі й не заява про підтримку Contract 12.
- **Інвентарний export синхронізовано:** SENS `sens-cml-export.contract` і CML `contracts/mylisp-cml-export.lisp` мають blob `85b733c304177fb040153fadeb24fc5854cd8793`; схема `cml-export-1`, версія 6.0, digest `c016086d58cbd33b`. Це лише surface/role inventory, не Contract 12 semantic intake. CML #701 і SENS coordination PR #6510 (`ce4bb49`) уже злиті.
- **Typed compiler intake:** producer/consumer лишаються на `compiler-semantic-input/1`, нині вузько D3/D4 (9 запитів) із SENS law/proof/authority та окремою CML mechanism verification. PR #665 названий `/2`, але diff усе ще реалізує `/1`; не зливати й не називати v2.
- **C2/toolchain перевірка:** `Cargo.lock` синхронізовано з pinned SENS Contract 12.0; workflow встановлює CML Rust 1.88, SENS Rust 1.99 і Zig 0.16. Найновіший C2 run `47734137805` стартував на кодовому SHA `a0bfcea5`; D1 replay `47734023184` і diagnostic audit `47734023277` стартували на `12830c17`. На момент checkpoint C2 та D1 ще `in_progress`; audit має окремий статус, він не є production build. **PASS не заявлено**.
- **Legacy межа (закрито 2026-12-07):** `sens::sid!`/`sens::sens!`/`sens::Sid8`/`sens::Sens8` — **0 входжень**; усі місця **тоді** було переведено на CML-локальний `crate::sid!` (`LegacyByteToken`). Після порту (`f6ede47`) `LegacyByteToken` у коді не лишилося — 0 входжень; місця переведено на `CoreDomainIdentity`. `src/sens_compat.rs` **існував** на той момент як тимчасовий byte-preserving shim: `Sid8`/`Sens8` делегувалися до `sens::Sens8`. **Файл видалено комітом `f6ede47` разом із самим шаром** — у поточному дереві його немає, `LegacyByteToken` у коді не вживається (0 входжень). `sens_legacy_identity.rs`, `contract12.rs` та міграційний script відсутні. Contract 12 вимагає прямого SENS-owned `DomainIdentity` + law/proof/provenance, без slot crosswalk.
- **Compatibility claim:** `compatibility.lisp` лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`. Підняти підтримуваний контракт можна лише після повного exact-domain порту й відповідних тестів усіх заявлених бекендів.
- **SENS CI:** run `47730736554` на SENS SHA `a78e1e92db64d5c0e6920a7c0f86937beeed1c31` — success. Діагностичний inventory checker вказує mismatch 42 проти 239 записів; це не підтверджено як обов'язковий CI gate.



## Історичний sync snapshot до pin-move · 2026-12-07

- **Поточний розподіл пінів (2026-12-07):** build-source/supported-pin/gitlink — `a1438816cd3fa4490e592a69dcc2b9084f68d960` (SENS Contract 12.0); підтримку 11.8 заблоковано рішенням власника. Історичне: `d0787a40` (11.8, тимчасова збірна база); observed-current — `a1438816cd3fa4490e592a69dcc2b9084f68d960` (SENS Contract 12.0). Спроба збирати CML без порту на 12.0 була скасована; 12.0 лишається нормативною ціллю.
- **Причина відкату:** на 12.0 зникли `sens::sid!`, `sens::sens!`, типи `Sid8`/`Sens8` (203 рядки в `src/` і `build.rs`), а `lib/surface/semantic-registry.lisp` став заглушкою 919 байтів, на якій падає `build.rs:767`. Порт — окрема робота, що потребує Rust-тулчейну.
- Перевірені незмінні upstream blobs: Contract 12.0 `c0732b6403dfaf653415d3b13de94ad35a11202c`, root authority `1f4a1bb167c518b31c735249b2a05834c6cb254d`, `sens-cml-export.contract` `85b733c304177fb040153fadeb24fc5854cd8793`, compiler nucleus `1beb73e7bce4543cffeb047e79552a169be77a10`.
- CML compiler consumer лишається на `compiler-semantic-input/1`: 9 запитів, D3/D4, SENS law/proof/authority та окремо перевірений CML mechanism. Це вузький compiler nucleus, не повна реалізація всіх доменів.
- `compatibility.lisp` залишається `contract (2 0)`, `observed-upstream-contract (12 0)`, `upgrade-required`. Оновлення pin не є твердженням глобальної сумісності.
- PR #701 злито як окремий `cml-export-1` inventory-only зріз; PR #703 є дублем і не є джерелом Contract 12 compiler admission.
- Стандартні CLI/build шляхи ще використовують legacy parser/lowering; тільки `wasi-sens` проходить verified current-SENS intake. SID8 backend dispatch лишається окремою міграційною блокадою.


**Перевірено:** 2026-12-07  
**Перевірений знімок CML `master` для цього merge-prep зрізу:** `77f8c7091ea16b8e5507d5dc3b849a4fd9d8c03c`
**Статус:** підготовка переходу до SENS Contract 12.0; повне production-злиття ще не доведене.
## Історичний merge checkpoint до Contract 12 cutover · 2026-12-07

Цей checkpoint має пріоритет над датованими CI/PR записами нижче, які збережені як історія.

- **Семантична влада:** SENS Contract 12.0, normative blob c0732b6403dfaf653415d3b13de94ad35a11202c. CML не підвищує власний semantic authority.
- **Історія пінів (2026-12-07):** `d0787a40` (11.8) → проміжні спроби `2986ad67` / `3c301487` / `4e21074f` на 12.0 → повернення на `d0787a40` для build-source/supported-pin; `observed-current` лишився `a78e1e92` (12.0). Спостереження за upstream не означає, що CML уже підтримує цей контракт.

  **Незавершене:** експорт (contracts/compiler-nucleus-identity-corpus-v1.tsv і похідні) НЕ перегенеровано — у середовищі виконання немає cargo. `src/sens_compiler_export.rs:16` включає `../external/sens/lib/compiler-nucleus.lisp` і звіряє його sha256, тож до перегенерації (`cargo xtask compiler-export`) збірка буде червоною.
- **Typed compiler intake:** окремий SENS compiler-semantic-input/1 шлях не підмінюється поверхневим cml-export-1 inventory. Поточний SENS producer надає дев'ять compiler requests D3/D4 (7 D3, 2 D4), із law/proof/authority provenance; це межа нинішнього compiler-lowering nucleus, а не дозвіл CML вручну додавати D1/D2/D5–D10. D10 має typed DomainD10/DomainCoordinate шлях, D11 є похідною композицією селекторів.
- **Inventory PR #701:** актуальний PR head на момент checkpoint da97c149537d89bb351e5410d5492b8d0eb56569; артефакт contracts/mylisp-cml-export.lisp byte-identical до SENS sens-cml-export.contract на observed snapshot, blob 85b733c304177fb040153fadeb24fc5854cd8793; FNV-1a 64 header/computed/independent pin = c016086d58cbd33b. Це Contract 6.0 surface/role inventory only: не DomainIdentity, не admission, не law/proof, не mechanism і не backend dispatch.
- **D1 replay:** run 47728693846 — success на exact CML code/workflow SHA 77f8c70; усі кроки focused job пройшли, включно з Format, D1 width-authority, x86 SID8 rejection, current x86 mechanisms, C backend conformance та cross-repo witness bridge. D1 workflow тепер також реагує на зміни tests/observed_current_sens_export_drift_test.rs.
- **C2 на master:** run 47728693800 на 77f8c70: matrix job c2-executable (2) — success, c2-executable (1) — in progress на момент запису; повний висновок поки pending.
- **C2 на PR #701:** run 47728759297 на head da97c14 — обидві matrix jobs ще in progress. Попередній C2 success на старішому PR head не замінює exact-head evidence. GitHub позначає PR mergeable, але перевірки ще не завершені.
- **PR #703** — дубльований, простіший inventory candidate; не зливати замість #701. **PR #665** має заголовок /2, але це не підтверджує наявність producer/consumer schema /2; не зливати як v2.
- **SID8:** current-SENS C0/C1 artifacts мають негативні guards проти mk_sid_callable, x86 відхиляє Ir::Sid; загальний legacy CBackend/compiler.rs усе ще містить SID8 dispatch. Це не глобальний Contract 12 cutover.
- **Синхронізація артефакту не ділиться на частини (виміряно 2026-12-07).** Схема в артефакті й у парсері мусить збігатися, інакше `parse_export` падає з `MissingSchema`:

  | | Схема |
  | :--- | :--- |
  | cml `master` — парсер (`src/semantic_export.rs`) | `cml-export/1` |
  | cml `master` — артефакт (`contracts/mylisp-cml-export.lisp`) | `cml-export/1` |
  | PR #701 — парсер | `cml-export-1` |
  | SENS `main` — `sens-cml-export.contract` | `cml-export-1` |

  Тобто `master` внутрішньо узгоджений, але на **старій** схемі; SENS уже на новій. **Синхронізувати сам лише артефакт неможливо** — це зламає парсер. Одиниця синхронізації атомарна: артефакт + парсер + тести, тобто рівно те, що містить PR #701.

- **Поточне рішення:** merge preparation триває; production pin і глобальна compatibility claim не змінюються. Не зливати PR #701, доки exact-head C2 дві matrix jobs + clean-run comparison не завершаться успішно та не буде перевірено актуальний merge-base.


Цей документ є маршрутизатором до чинних вимог і доказів. Історичні плани та архіви зберігають походження, але не можуть змінювати актуальну семантичну владу.

---

## 1. Порядок авторитету

1. **Семантика мови належить SENS.** Чинна точка входу — [SENS CURRENT.md](https://github.com/juv4uk/sens/blob/main/CURRENT.md). Нормативний контракт — [`contracts/language-contract-12.lisp`](https://github.com/juv4uk/sens/blob/main/contracts/language-contract-12.lisp), Contract 12.0, owner-ratified 2026-10-25. На 2026-12-07 файл має SHA `c0732b6403dfaf653415d3b13de94ad35a11202c`.
2. **Ратифіковані закони та докази SENS** визначають точні домени, значення, допустимість виклику, числові закони та статус реалізації. Контракт — семантична влада, але не автоматичне твердження про повноту кожного runtime чи backend.
3. **CML володіє реалізацією компілятора:** AST/IR, оптимізацією, lowering, розподілом обчислень, ABI та механізмами цільових backend'ів. CML обирає приватний механізм лише після перевірки SENS-owned ідентичності, закону, доказу та статусу механізму.
4. **`upstream-revisions.lisp`** фіксує build-source, supported-pin та observed-current як різні канали. Зміна observed-current не підвищує supported-pin; новий upstream SHA не стає production-сумісністю автоматично.
5. **Власні таблиці й compatibility-шари CML** не можуть ратифікувати домен, вигадувати semantic ID, виводити значення з імені/opcode/ширини чи підміняти закон SENS.

Канонічна ідентичність семантичного об'єкта:

```text
exact binary word + exact domain + admitted/proved law
```

Однакові біти в різних доменах не роблять об'єкти тотожними. Семантична ратифікація, наявність механізму й фактичне виконання на конкретному backend — окремі перевірки.

## 1.1 Стан workflow-файлів (перевірено 2026-12-07)

`issue-655-c2-executable.yml` не парсився як YAML — тіло heredoc Python (рядки
221–241) було без відступу, що завершувало block scalar `run: |`. GitHub не міг
завантажити workflow, тому jobs **не створювалися** (`total_count=0`), а не
падали. Це й була «невідома першопричина» попередніх записів.

Виправлено (`107412b`). Після фіксу перевірено **всі** файли:

```
$ python3 -c "..."   # yaml.safe_load кожного .github/workflows/*.yml
перевірено workflow: 69
зламаних: 0
```

Тобто тепер завантажуються всі 69. Це не означає, що їхні перевірки проходять —
лише те, що workflow узагалі можуть стартувати.

**Відкрите питання:** останні доступні записи про запуски показували лише
`issue-655-c2-executable`, без `ci.yml` (який має тригери `push`/`pull_request`
на `master` без фільтрів шляхів). Чи `ci.yml` запускається, а чи ні — через
вичерпаний API GitHub (0/5000) встановити не вдалося. Це важливо, бо саме
`ci.yml` виконує `cargo test --verbose --no-fail-fast` (усі тести, включно з
`tests/`), тоді як C2 — лише `cargo test -p cml --lib`.

## 1.2 Чому Contract 12 не можна закріпити негайно (виміряно 2026-12-07)

Перехід `d0787a40` (11.8) → `a78e1e92` (12.0) — це **11 891 файл**, не один. Три
місця ламають збірку CML:

| Що | 11.8 | 12.0 |
| :--- | :--- | :--- |
| `crates/sens/src/sens.rs` | 5 335 Б, `macro_rules! sens`, `Sens8` | **338 Б**, API видалено |
| `crates/sens/src/sid.rs` | існує (shim `Sid8`/`sid!`) | **відсутній** |
| `lib/surface/semantic-registry.lisp` | 26 904 Б, headerless-рядки | **919 Б**, заголовок-вказівник на `lib/domains/*.lisp` |
| закон `compiler-lowering-role-from-laws` у `compiler-nucleus.lisp` | є | **немає** |

**Це не недогляд SENS, а свідоме рішення.** Шапка `sens.rs` на 12.0 каже прямо:
«The `sens!` macro belonged to the historical exact-eight carrier. It is
removed: the canonical semantic identity is the exact-domain carrier
`CoreDomainIdentity` (D1-D9). No historical eight-bit carrier remains.»

Тобто CML мусить перейти з 8-бітної коробки `Sid8`/`sens!` на точну доменну
тотожність `CoreDomainIdentity`. Це **семантична міграція, а не перейменування**:
94 входження `sens::sid!` і 49 `sens::sens!` у 22 файлах не мають механічного
відповідника.

**Тому піни розділено:** `build-source`/`supported-pin`/gitlink лишаються на
`a1438816` (12.0) — на чому CML збирається; `observed-current` — на
`a78e1e92` (12.0), щоб рух уперед було видно.

**Для справжнього переходу потрібно:** спроєктувати відображення кожного
виклику на `CoreDomainIdentity`, переписати `build.rs` під реєстр-вказівник,
відновити або замінити закон у `compiler-nucleus.lisp`, перегенерувати корпус
ідентичностей. Усе це потребує `cargo` і рішень про семантику — не механічна
робота.

## 2. Перевірені upstream pins

| Канал | SHA | Значення |
|---|---|---|
| CML `external/sens` gitlink | `d0787a40fcea36501747732aa61b6de19fe29c70` | Фактичний build-source та supported-pin (SENS Contract 11.8; відкат 2026-12-07) |
| SENS `language-contract.lisp` на цьому pin | `6649ad418e75dd74a64b4c911a7f140a31979443` | Contract 11.8 — відповідає gitlink |
| CML `observed-current` channel | `a1438816cd3fa4490e592a69dcc2b9084f68d960` | Точний SENS Contract 12.0 snapshot для drift/intake; не production pin |
| SENS Contract 12.0 | `c0732b6403dfaf653415d3b13de94ad35a11202c` | Чинна семантична authority |
| SENS root `language-contract.lisp` на observed | `1f4a1bb167c518b31c735249b2a05834c6cb254d` | Поточна root compatibility entry point |
| CML passive mirror `contracts/my-lisp/` | SHA-256 `2a837439a4bcd48fd8e68a356d080757fcc3f2d359f810ed0f2d66d033f12bf6` | Точний snapshot/lock; не build-source і не supported-pin |

**Виміряно 2026-12-07:** `observed-current-sha` = `3c30148749a1011e6ef5710562809772d4c79e67`, а `SENS main` = `3c30148749a1011e6ef5710562809772d4c79e67`. Тобто канал спостереження відстає.

Той самий SHA закріплений у трьох місцях: `upstream-revisions.lisp:32`, `compatibility.lisp:80` (`observed-sens-sha`) і `tests/observed_current_sens_export_drift_test.rs:6` (`OBSERVED_CURRENT_SENS_SHA`).

**Пін пересунуто 2026-12-07** на `3c301487…`. Обґрунтування, чому його спершу не рухали, лишається як історія: тест `observed_current_sens_export_*` має `#[ignore]` і вимагає експорт, згенерований на точному SHA (`provenance.revision` мусить дорівнювати піну) з рівно **дев'ятьма** рядками. Експорт `compiler-semantic-input/1` не закомічений у SENS — його генерує окремий workflow. Без прогону цього генератора на `d64a9bbe` невідомо, чи там ті самі дев'ять рядків, тож пересування піну було б здогадкою, а не доказом.

**Що перевірено і не змінилося:** експортний артефакт `sens-cml-export.contract` у SENS `main` — блоб `85b733c304177fb040153fadeb24fc5854cd8793`, той самий, що вендорено в PR #701. Тобто рух SENS `main` **не** змінив export contract 6.0.

SENS `main` рухається незалежно від pinned `observed-current`; цей manifest SHA є відтворюваним intake snapshot, не автоматичним branch-tip alias. Отже, root build CML і загальна supported-pin декларація поки спираються на SENS Contract 11.8. Це не скасовує окремих успішних Contract 12.0 witness-ів, але не дозволяє називати всю CML production-площину сумісною з Contract 12.0. Не пересувайте build-source/supported-pin лише заради актуального SHA: спочатку потрібні API-сумісність, повна збірка та parity-докази.

## 3. Поточна межа інтеграції

- **Точна межа compiler-lowering:** observed SENS producer `compiler_semantic_input_from_sens_with_sources` приймає SENS-owned `CoreDomainIdentity`; чинні compiler projection/proof assets охоплюють D3/D4, а ролі виводить сам SENS. Тому CML v1 consumer приймає саме D3/D4 compiler requests. Це не універсальний декодер D1–D10 і не свідчення, що всі домени мають callable compiler mechanisms. Не додавати D1/D2/D5–D10 у CML `match` без відповідних SENS-owned role/law/proof/mechanism inputs.
- **D10/D11:** observed SENS має окремий typed `DomainD10/DomainCoordinate` шлях; D11 — derived-selector composition, не ще один прямий raw source-word token. CML має приймати новий typed export/API після появи upstream producer і доказів, а не виводити координати з ширини чи будувати SID→Dn таблицю.
- `src/sens_compiler_export.rs` споживає `compiler-semantic-input/1` — не вигаданий `/2`. Поточний SENS producer передає канонічні контейнери `(ідентичність ...)` і `(походження ...)`; pinned producer використовує історичні `(identity ...)` і `(provenance ...)`. З коміту `ddbf171` CML приймає рівно одну повну пару одного покоління й відхиляє змішану, відсутню або дубльовану пару. П’ять регресійних тестів для цих випадків пройшли в повному бібліотечному прогоні, попри дві інші помилки цього прогону.
- `src/sens_domain_bridge.rs` перевіряє authority/provenance та передає механізм CML. Цей шар не повинен ставати другою картою значень.
- `src/sens_current_lowering.rs` — чинний окремий current-SENS шлях; його точні D3 COND та domain-call правила мають лишатися відокремленими від compatibility IR.
- `integration/current-sens-transport/` містить кандидатний фізичний T5/F3 intake та typed AST/IR. README цього модуля прямо позначає його як кандидат, не як завершену міграцію кореневого compiler/backend. Старі результати модуля на pin `390f313242b538cb954dc00afa32ef0003f7d94b` не є доказом сумісності з нинішнім SENS main.
- **Фактична межа legacy C backend:** загальний `CBackend`/legacy `compiler.rs` ще має виконуваний шлях `Ir::Sid(Sid8) → mk_sid_callable`; CLI `cml build` залишається legacy/general source route. Це не можна називати глобальним retirement SID8. Водночас окремий current-SENS шлях через `sens_current_lowering` + `sens_c1_artifact` та current C0 tests явно перевіряє, що згенерований current artifact **не містить** `mk_sid_callable`. Отже Contract 12.0 чистий лише на цій окремій admitted pipeline subset; загальний C backend мусить залишатися явно legacy/compatibility і не може бути заявлений як Contract 12 execution backend, доки його dispatch не буде видалений/ізольований та CLI semantics не будуть чітко розділені.
- Історичні `Sid8/Sens8/Function8` API можуть лишатися лише в явно обмежених compatibility/provenance островах. Їхня наявність у старому AST/IR не дозволяє використовувати їх як активну семантичну владу або будувати нову таблицю SID→Dn.

## 4. Важливі межі Contract 12.0

- D1 predicates повертають лише точні `D1:0` або `D1:1`; generic truthiness, NIL/empty substitution та числове перетворення не допускаються.
- Core.D3 `000` — структурний порожній список, а не D1 false і не число нуль.
- Core.D3 EQ працює за законом SENS: atom/atom повертає точний PredicateBit; pair/out-of-domain має named domain/type failure. EQ не можна замінити deep equality або compatibility truthiness.
- Core.D3 COND має двопольові clauses `(test expression)`; test повинен дати точний D1 answer. Exhaustion повертає структурний `()`, а не третє значення D1.
- D1–D10 — доменно-кваліфіковані нечислові семантичні об'єкти відповідно до власних законів. Математичні операнди — лише явно допущені D12+ values; арифметика не повинна виводитися з бітових кодів функцій.
- Фізичний `.sens` та транспортний T5M переносять уже визначені точні слова; codec не визначає семантику. F3/`.senc` залишається окремим явним opt-in лише за чинним upstream правилом і доказом меншого canonical round-trip.

## 5. Докази CI та поточний статус

На попередньому CML `master` SHA `3763d90c23130b112bc9e3eb4a2b12ef64984244` (2026-12-06) були:
- [Contract 12 D1 target v11 replay](https://github.com/juv4uk/cml/actions/runs/47676973940) — success;
- [Issue 668 current SENS to WSM x86 bridge](https://github.com/juv4uk/cml/actions/runs/47676973986) — success;
- [Issue 655 C1 artifact to C2 executable + Nano-SENS K1](https://github.com/juv4uk/cml/actions/runs/47676973968) — failure.

Після цього, на точному CML commit `ddbf171429cd6496dc087cc206c4dc4e8a7809dd`:
- [Issue 670 SENS width-authority focused workflow](https://github.com/juv4uk/cml/actions/runs/47724301827) — **success**.
- [Issue 655 C1→C2 executable workflow](https://github.com/juv4uk/cml/actions/runs/47724301808) — **failure** в обох matrix jobs. Бібліотечний прогін: **195 passed / 2 failed**. Усі п’ять нових `sens_compiler_export` container-shape tests — **passed**.
- Поточний merge-кандидат [PR #701](https://github.com/juv4uk/cml/pull/701), HEAD `7a9ad5f31f9a210a173313e3b8064f64270a1d0e`: [повторний Issue 655 workflow](https://github.com/juv4uk/cml/actions/runs/47724662470) — **failure**, `196 passed / 2 failed`. Усі нові container-shape та authority-version tests пройшли. PR оновлює окремий `cml-export-1` surface inventory (Contract 6.0), а не SENS `compiler-semantic-input/1`; експорт має лише бітове написання без explicit domain, law/proof і mechanism status. Отже він не може бути підставою для Contract 12 source admission або backend selection. Його base `ddbf171` не дорівнює актуальній вершині `master` і branch наразі diverged; потрібне перенесення на актуальну основу та новий exact-head review. **Не зливати як Contract 12 integration.**
- Попередні кодові блокери зняті паралельними змінами: `runtime_abi::tests::trivial_emit_exports_runtime_abi_v0` виправлено в `c775d1b`; x86 operation metadata більше не використовує retired SID8 — зміна `7b8a195`. У [run 47725229527](https://github.com/juv4uk/cml/actions/runs/47725229527) бібліотечний прогін дав **197 passed / 0 failed**. Сам job усе ж завершився failure, бо workflow мав зашитий точний рядок `189 passed`; це хибний лічильник, а не тестова регресія. У `452d1dd` guard виправлено: тепер він вимагає щонайменше 189 passed і рівно 0 failed. Потрібен новий run на цьому workflow commit; його результат ще не отримано.

- [Contract 12 D1 target v11 replay](https://github.com/juv4uk/cml/actions/runs/47725252248) на `5e47f0f` — **success**; [Issue 670 width-authority](https://github.com/juv4uk/cml/actions/runs/47725244399) — **success**. [Issue 655 C1→C2](https://github.com/juv4uk/cml/actions/runs/47725229527) після двох кодових виправлень показав 197/0 unit tests, але workflow завершився на застарілому точному лічильнику 189; новий динамічний guard закомічено в `452d1dd`, його повторний запуск ще не зафіксований.

На останньому перевіреному зрізі `master` `91c637c`:
- [Contract 12 D1 target v11 replay](https://github.com/juv4uk/cml/actions/runs/47725392778) — **success** на SHA `d1f07d2`; [Issue 670 width-authority](https://github.com/juv4uk/cml/actions/runs/47725244399) — **success** на SHA `f7b5b11`. Це positive focused witnesses, але не повний root CI exact-head.
- [Issue 655 C1→C2 executable](https://github.com/juv4uk/cml/actions/runs/47726009125) на SHA `470ab65` завершився **failure**. **Першопричину встановлено 2026-12-07:** `issue-655-c2-executable.yml` не парсився як YAML — тіло heredoc Python (рядки 221–241) було без відступу, що завершувало block scalar `run: |`. GitHub не міг завантажити workflow, тому jobs **не створювалися** (`total_count=0`), а не падали. Виправлено комітом `107412b`. Точний root gate лишається не зеленим до першого реального прогону. Попередній run `47725229527` мав 197 passed / 0 failed unit tests, але завершився на старому hard-coded порозі 189; нові спроби після guard update досі не дали підтвердженого green root run.
- [GPU SENS compiler export consumer](https://github.com/juv4uk/cml/actions/runs/47725161813) стосується старішого SHA `b615838`, тому не є доказом для поточного HEAD.
- **PR #701 перевірено 2026-12-07 незалежно від CI** (API був вичерпаний, тому звірка — git-рівня):
  1. **Артефакт ідентичний виробнику.** `git rev-parse origin/pr701:contracts/mylisp-cml-export.lisp` = `85b733c304177fb040153fadeb24fc5854cd8793`, і це **той самий блоб**, що `sens-cml-export.contract` у `main` репозиторію `juv4uk/sens`. `diff` — порожній.
  2. **Digest відтворено незалежно.** FNV-1a 64 по точній вибірці рядків (`line.starts_with("    (")` від `(forms`, з'єднаних `\n`) дає `c016086d58cbd33b` — збігається з заявленим у файлі й у тесті.
  3. **Злиття чисте.** `git merge-tree --write-tree origin/master origin/pr701` — 0 конфліктів.
  4. **Пін контракту чинний.** `contracts/language-contract-12.lisp` у SENS `main` має SHA `c0732b6403dfaf653415d3b13de94ad35a11202c` — саме той, що записаний у розділі 1 цього документа. Вендорена копія `contracts/my-lisp/language-contract.lisp` — блоб `1f4a1bb1…`, ідентичний кореневому `language-contract.lisp` SENS.

  5. **Вимоги тесту виконані на артефакті.** `validate_slice1` вимагає contract (6,0), усі `SLICE_1_FORM_IDS = ["001","101","110","0010","0011","01011"]` і узгодженість роль/викликність. Перевірено на файлі: contract 6.0 ✓, усі шість ID присутні ✓, і **0 порушень** правила «syntax ⇒ не викликається, primitive/library ⇒ викликається» серед усіх 10 форм.
  6. **Джерела контракту не розійшлися після злиття.** `scripts/check-contract-sources-agree.py`, прогнаний на **матеріалізованому результаті злиття** (`git merge-tree` → `git archive`), дає `CONTRACT-SOURCES-AGREE: PASS`, глобальний контракт (2, 0) в обох файлах.

  **Чого це не доводить:** Rust-тести (`tests/semantic_export_slice1_test.rs`) локально не запускалися — у середовищі перевірки немає `cargo`. Зелений C2 лишається умовою злиття.
- PR #701 має синхронізований з observed SENS snapshot `sens-cml-export.contract` artifact digest `c016086d58cbd33b`; це окремий `cml-export-1` surface/role inventory (Contract 6.0), не SENS `compiler-semantic-input/1` authority input. Його C2 matrix checks на head `d6d9823` — **failure** (`47726114040`), а CodeFactor — **success**. PR можна розглядати як окрему зміну export-surface лише після зеленого C2/CI; він не є Contract 12 source/IR/backend cutover.

**Статус IR/SID після останніх змін:** `src/ir.rs` тепер явно позначає `Ir::Sid(sens::Sid8)` як transitional pre-Contract-12 carrier, який не може довести поточну семантичну identity чи admission; Contract-12 backends мають відхиляти його. X86 зберігає `LegacyIdentityForbidden`. Отже попередній конфлікт документації IR з x86 guard виправлено; повна міграція ще потребує переведення всіх актуальних frontend/lowering шляхів на typed SENS-verified calls. Не повертати SID8 dispatch.
- Найновіший [Issue 655 C1→C2 run](https://github.com/juv4uk/cml/actions/runs/47725763007) завершився **failure** на SHA `3c72f55`; API не повернув job records (`total_count=0`) — і це той самий симптом, що й у пункті вище: workflow не завантажувався через YAML-дефект, виправлений у `107412b`. Тестовий прогін `197 passed / 0 failed` на попередньому SHA був позитивним, але не еквівалентний успішному exact-head workflow.

Отже, compiler-export envelope, D1 replay та width-authority мають позитивні focused докази; ABI-невідповідність виправлена, `Ir::Sid` задокументовано як non-executable transitional carrier, а generic CBackend legacy SID8 dispatch окремо позначено як не-Contract-12 шлях. Але повний Issue 655 C1→C2 gate досі не зелений на exact HEAD. Production pin і глобальний supported-contract claim залишаються без підвищення.

## 6. Правила підготовки злиття

- Не створювати нових Git-гілок; працювати з наявним `master`. Не робити force-push і не зливати історичні розбіжні гілки цілком.
- Один writer на файл. Переносити лише вузькі атомарні зміни після перевірки їхнього source SHA, diff та семантики.
- Не рухати production SENS gitlink, доки root CML compiler та обрані backend'и не збираються на конкретному актуальному SENS SHA.
- Не приховувати застарілі гілки через conditional compilation, feature flag, `opt=off` або фальшиві alias; compatibility islands мають бути явно відділені.
- Не називати transport/AST candidate production cutover. Окремо довести source → фізичний T5M → canonical SENS reader → перевірений SENS export → CML typed IR → target execution.
- Перед merge потрібні позитивні й негативні witnesses: exact domain/width, authority digest/provenance, law/proof, mechanism status, D1 EQ/COND, numeric D12+, codec/frame/EOF/padding та відмова для непідтриманих форм.
- Потрібні green CI для root compiler, focused Contract 12 gates і кожного backend у заявленому scope. Пропуск GPU/FPGA/WASI раннера не є доказом їхньої підтримки.

## 7. Основні робочі документи

- [Архітектура backend'ів](heterogeneous-backends.md)
- [План компілятора](compiler-plan.md)
- [Target ABI](abi.md)
- [Freestanding x86-64 backend](x86-freestanding-backend.md)
- [Heterogeneous Execution Fabric](HETEROGENEOUS-EXECUTION-FABRIC.md)
- [Тестування](testing.md)
- [Кандидатний current-SENS transport та його статус](../integration/current-sens-transport/README.uk.md)
- [Реєстр upstream revisions](../upstream-revisions.lisp)
- [План T5/F3 міграції CML](https://github.com/juv4uk/cml/issues/696)

Архів у [`docs/archive/`](archive/README.md) — лише історичне походження, не чинна специфікація.
