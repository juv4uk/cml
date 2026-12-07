# Синхронізація SENS ↔ CML — Contract 12.0

## Актуальний handoff · 2026-12-07 · перевірка GitHub на 03:12 UTC

Цей блок має пріоритет над нижчими історичними checkpoint-записами. Це snapshot GitHub-стану на 03:12 UTC; статус `in_progress` ніколи не означає PASS. Повна кодова сумісність CML із Contract 12.0 не оголошена.

### Канон і revision channels

- **Семантична влада:** SENS Contract 12.0; нормативний файл `contracts/language-contract-12.lisp`, blob `c0732b6403dfaf653415d3b13de94ad35a11202c`. SENS володіє exact-domain identity, law, proof та правом виклику; CML — AST/IR/lowering і backend mechanisms.
- **Build/source + support pins:** CML `external/sens`, `build-source` і `supported-pin` залишаються на `a1438816cd3fa4490e592a69dcc2b9084f68d960`. Це контрольований Contract-12 snapshot; зміна цих каналів не виконується автоматично.
- **Observed-current:** `upstream-revisions.lisp` фіксує `observed-current-sha=229ebbe06e8ea04b2d2bca485eda1b680c331f1b` — поточний `juv4uk/sens:main` після merge PR #6514 і #6515. Це drift/intake reference, не зміна build pin і не доказ підтримки.
- **SENS exact-domain export:** `sens-exact-domain-export-v1.tsv`, blob `105940ed128f7e29ff270dea972fff8fdf295673`, містить 1 022 рядки даних і 14 колонок. Це каталог domain/bits/width/surfaces/authority metadata/provenance, але не повний compiler-role/law/proof admission і не CML mechanism permission.
- **Cargo graph:** lockfile містить `sens 0.42.3`; resolution пакета не доводить компіляцію CML root compiler.
- **Compatibility claim:** `compatibility.lisp` = `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`. Заборонено повертати 11.8 або додавати alias/crosswalk для старого SID8 заради зеленого CI.

### CI: фактичні результати на перевірених SHA

- **SENS main:** HEAD `229ebbe06e8ea04b2d2bca485eda1b680c331f1b`. Run `47739771624` на цьому SHA — success; паралельний SENS CI `47739771677` на тому самому SHA — `in_progress` під час перевірки. Не оголошувати весь latest SENS CI завершеним.
- **CML master:** HEAD `ed59368d05bed722aa6c1681b109d9766906c866`. Останній code-bearing SHA перед документним оновленням — `4130bbc2b9891ab92045a0b6cf510ee1aac8856e`; саме на ньому запущено нижченаведені D1/C2/diagnostic runs. Поточний gitlink `external/sens` лишається на `a1438816cd3fa4490e592a69dcc2b9084f68d960`.
- **CML D1, поточний прогін:** run `47740585688` на SHA `4130bbc2b9891ab92045a0b6cf510ee1aac8856e` — `in_progress`; Format пройшов, крок `Target ABI v11 and SENS width authority` ще виконувався. PASS не встановлено.
- **CML C1 → C2, поточний прогін:** run `47740585737` на SHA `4130bbc2b9891ab92045a0b6cf510ee1aac8856e` — `in_progress` у двох job; обидва перебували на `Test SENS export inventory integration`. Кроки матеріалізації C1 та запуску C2 ще не дали PASS.
- **Останній завершений D1 на попередньому code SHA:** run `47740326762` на `51d5ad142c7e2202585b7c6a3739ea846248331c` — failure після успішного Format, рівно 9 compile errors. Вони зосереджені в стиках `src/canon.rs:43` (SENS повертає `CoreDomainIdentity`, CML сигнатура очікує legacy `Sid8/LegacyByteToken`), `src/lower.rs:459-465` (Core identity передається у legacy Expr/lower path), `src/sens_compat.rs:63` (legacy macro дає transport token там, де очікується Core identity) та `src/upstream_sid_bridge.rs:29,48,56,82` (Core identity перетворюється на legacy Expr::Sid або передається у API, що вимагає `ProjectionSidInput`). Це root AST/IR/Canon/bridge migration, не форматування.
- **Останній завершений C1 → C2 на тому самому SHA:** run `47740326736` — failure на `Test SENS export inventory integration`; діагностичний compile вивів ті самі 9 помилок і C1/C2 executable кроки були skipped.
- **Окремий diagnostic audit:** run `47740585685` на SHA `4130bbc2b9891ab92045a0b6cf510ee1aac8856e` — success. Його назва й призначення обмежують доказ: це `legacy API diagnostic audit`, не production build, не D1, не C2 і не Contract-12 PASS.
- **Branch-policy gate:** run `47740271791` завершився failure на спробі створити нову гілку. Це навмисний repository policy gate, не помилка мови чи компілятора; gate не вимикати.
- **Compatibility claim:** `compatibility.lisp` залишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`. Не піднімати підтримуваний контракт до завершення exact-domain root pipeline та per-backend доказів.
- **Висновок:** public legacy API names було перенесено в CML-local transport wrapper, але це не завершило Contract 12. Активні `Expr::Sid`/`Ir::Sid`/Canon/lowering шляхи ще не несуть повний `DomainIdentity`; не додавати `u8`/legacy crosswalk або `ProjectionSidInput` shim для маскування типових помилок.

### Межа безпечної міграції

- **Legacy carrier не є identity:** `LegacyByteToken` зберігає байти для ізольованого legacy transport. `Display` не надає domain meaning, callable role, law/proof, authority, `ProjectionSidInput` чи backend admission.
- **Рішення власника в #713 чинне:** AST/IR/Canon мають нести повний SENS `DomainIdentity`; callable role, proof/law/authority provenance та CML mechanism admission — окремі дані. `CoreDomainIdentity` є обмеженою callable/core проєкцією і не заміняє повний identity.
- **Root port ще не завершений:** на поточному master `src/ir.rs` досі має `Ir::Sid(crate::sens_compat::Sid8)`; `src/ast.rs` зберігає `Expr::Sid` поряд із `Expr::DomainIdentity`; `src/lower.rs` досі маршрутизує legacy SID і відхиляє exact identity, доки немає verified role/mechanism admission. Exact-domain TSV reader не прибирає цей маршрут сам по собі.
- **Не відновлювати старий макрос:** заміна `sens::sid!` на локальний `crate::sid!` або додавання форматувальних trait-ів — лише транспорт/збірна сумісність; не можна видавати їх за завершення Contract 12.
- **Відкриті семантичні блокери:** `mod` неоднозначний між D6/D8; `equalp?` не має ратифікованої доменної координати; `defmacro` не має підтвердженої callable/admission координати. Жодних crosswalk або координат за здогадкою.
- **Fixtures:** зміна corpus 239→42 і арифметичних форм вимагає окремих conformance witnesses; збіг очікуваних чисел не доводить еквівалентність.

### Робота й координація

- Revision channels синхронізовано без пересування build/support pins: `observed-current` рухається окремо, а підтримувана збірна база залишається зафіксованою.
- У цій сесії прямого інструмента запуску субагентів немає; Notion Custom Agents недоступні за поточним entitlement, а віддалені робочі станції offline. Субагентів цією сесією фактично не запущено. Паралельні GitHub-коміти не приписуються цій сесії.
- Не виконувалися force-push або merge. Нові feature-гілки з цієї сесії не створювалися.

### Наступні безпечні кроки

1. Довести D1 build на exact HEAD без повернення `sens::sid!`, `Sid8` або семантичного `LegacyByteToken` fallback.
2. Виконати root reader/AST/IR вертикальним зрізом, де `DomainIdentity` проходить без втрати domain/width/bits; backend відмовляє для identity без окремого допуску механізму.
3. Додати негативні свідки для однакових payload між доменами, неправильної ширини, stale provenance, non-admitted identity і blocked backend mechanism.
4. Отримати власницькі свідки/рішення для `mod`, `equalp?`, `defmacro` і змін fixture corpus.
5. Лише після exact-head D1/C1→C2 та повного SENS CI PASS розглядати зміну `upgrade-required`.

---

## Історичні checkpoint-записи (зберігаються як provenance; їхні старі статуси не є поточними)

Перевірено 2026-12-07. Цей checkpoint описує фактичний split build pin / observed-current і незавершений root port.

## Джерела влади та pins

- Перевірений SENS Contract 12.0 snapshot / `observed-current`: `a1438816cd3fa4490e592a69dcc2b9084f68d960` (окремо від build pin).
- Канонічний `contracts/language-contract-12.lisp`: blob `c0732b6403dfaf653415d3b13de94ad35a11202c`.
- CML `external/sens`, `build-source`, `supported-pin`: `d0787a40fcea36501747732aa61b6de19fe29c70` (SENS 11.8) — тимчасова збірна база старого root pipeline.
- CML `observed-current`: `a1438816cd3fa4490e592a69dcc2b9084f68d960` (SENS Contract 12.0; точний перевірений знімок, не рухає build pin).
- `sens-cml-export.contract`: blob `85b733c304177fb040153fadeb24fc5854cd8793`, digest `c016086d58cbd33b`; це inventory поверхонь/ролей, не compiler semantic admission.
- `compatibility.lisp`: `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

**Примітка про актуальність:** після `a1438816` SENS `main` отримав лише координаційні/CI та документаційні зміни; у перевіреному діапазоні не змінювалися канонічний Contract 12.0, root authority, exact-Q джерело чи `sens-cml-export.contract`. Тому `a1438816` залишається зафіксованим `observed-current` для цього аудиту; це не твердження, що він є поточним `main` HEAD.

**Висновок:** upstream current — Contract 12.0, але CML root production compiler ще не є Contract-12 consumer. Build pin 11.8 тимчасовий і не підвищує support claim.

## Що було виправлено в цьому проході

- `Cargo.lock` узгоджено з SENS 11.8 manifest: `sens 0.41.0` + `serde`/`serde_derive`; початковий lockfile фіксував `sens 0.42.3` і ламав clean Cargo graph.
- Видалено небезпечний `sens_legacy_identity` slot crosswalk, універсальний D8 helper `contract12.rs` і міграційний script, що міг повторно застосувати неперевірений rewrite. `src/sens_compat.rs` наразі присутній як тимчасовий pass-through для збірного SENS 11.8 pin: `Sid8`/`Sens8` — alias до `sens::Sens8`, макроси делегують без зміни точних 8 біт до `sens::sens!`. Це не domain mapping, не Contract-12 `DomainIdentity` і не дозвіл на використання цього shim у новому Contract-12 reader/backend.
- Відкотили тільки механічні substitutions `crate::sens_compat::*` із 19 root Rust-файлів назад до справжнього `sens::Sid8` API відповідного тимчасового build pin; це не проголошує Contract 12 сумісним.
- `build.rs` tokenizer тепер зберігає quoted strings; окремий валідатор приймає двійкові слова довжини 1–11. Проте Canon generator і root AST/IR pipeline ще мають SID8 consumer/output.
- `docs/CURRENT.md`, task ledger та цей документ узгоджуються з поточним станом.

## Підтверджені блокери

1. **Root API:** AST/IR/lowering/compiler/backend досі зберігають legacy SID8 маршрут на build pin 11.8. Contract 12 потребує прямого `DomainIdentity`, окремої callable role, proof/law/authority provenance і explicit mechanism status.
2. **Build generator:** зміна валідатора ширини 1–11 — лише підготовка. `build.rs` усе ще має legacy semantic registry parsing/output і генерує SID8; він не читає SENS 12 D1–D11 як authoritative exact-domain compiler intake.
3. **Залишкова прогалина — `defmacro`:** SENS прямо фіксує, що історичний `DEFMACRO` не має підтвердженої координати в чинній драбині; не синтезувати її з D5/D4 чи назв проєкцій. Тримати операцію fail-closed або прибрати її лише з явним рішенням власника. `def` окремо має live witness `D4:0011`. Три exact-Q операції (`equalp?`, `not-greaterp?`, `not-lessp?`) мають власний запис у `contracts/exact-q-binary-contract.lisp`, але його восьмибітні поля — окремі історичні identity values, а не DomainIdentity Contract 12; не переінтерпретовувати їх як доменні координати без SENS-owned точного правила. Деталі й виміряна таблиця — нижче.
4. **Schema:** чинна typed compiler boundary — `compiler-semantic-input/1`; PR #665 під назвою `/2` фактично лишив `/1`, не приймати його як schema v2.
5. **CI:** lock/toolchain issues адресовані; workflow окремо встановлює CML Rust 1.88, SENS Rust 1.99 та Zig 0.16. Exact-head C2 `47734137805` стартував на code SHA `a0bfcea5`; D1 replay `47734023184` та diagnostic audit `47734023277` — на `12830c17`. На час останнього опитування C2 і D1 лишалися `in_progress`; audit не є release build. Жоден із цих запусків поки не дає підстав заявити Contract-12 support.

## Наступні кроки

1. Перевести build generator на SENS-owned exact-domain export/API, не на плоскі legacy rows.
2. Підняти root `Expr`/`Ir` до distinct `DomainIdentity` з proof-carrying admission; розділити старий 11.8 lane від Contract-12 path.
3. Портувати backend вертикальними зрізами з позитивними й негативними тестами на collision, stale provenance, unsupported/research identity, blocked mechanisms і фізичне виконання.
4. Перемістити supported/build pin на 12.0 лише після root pipeline port та exact-head CI; до того `upgrade-required` зберігається.

## Виконання та обмеження

- Не зливали PR #665 або #705; нові гілки з нашого робочого потоку не створювалися.
- Під’єднані робочі станції offline; локальний Cargo не запущений. Custom Agents у Notion недоступні через entitlement, тому субагенти фактично не запускалися.
- Жоден diagnostic-only compile audit не вважається release build.

**Критерій завершення:** root CML pipeline приймає exact SENS identities + law/proof/provenance, усі активні Contract-12 execution paths не використовують SID8 compatibility projections, кожен backend має докази й зелені перевірки, а compatibility claim відповідає доведеному перетину.
## Виміряно: джерела координат для 24 операцій (2026-12-07)

Уточнення до розділу про блокери. Спочатку здавалося, що п'ять операцій CML не
мають координат у Contract 12. Це була помилка припущення про джерело: пошук
вівся лише в `lib/domains/d1..d11.lisp`. Насправді джерел три.

| Операція | Джерело | Координата |
|---|---|---|
| 19 доменних | `lib/domains/d1..d11.lisp` | є |
| `equalp?`, `not-greaterp?`, `not-lessp?` | `contracts/exact-q-binary-contract.lisp` | є |
| `def` | `contracts/sid-kernel-witness-735.lisp` | `D4:0011`, `live` |
| `defmacro` | — | **немає** |

`exact-q-binary-contract.lisp` існує і на 12.0 (`2986ad67`), і на `main`:

    identity 00011010  strictly-increasing   (<)
    identity 00011011  strictly-decreasing   (>)
    identity 00011100  numeric-equality      (=)
    identity 00011101  nondecreasing         (<=)
    identity 00011110  nonincreasing         (>=)

`def` підтверджено власницьким свідком:

    (identity . "D4:0011") (укр . визначити) (en-name . def)
    (witnesses (witness (kernel . sens) (status . live)))

`defmacro` — єдина прогалина, і вона вирішена в самому SENS:

    ; Історичний DEFMACRO не має підтвердженої координати в чинній драбині.
    ; Без точного доменного закону не створюємо української псевдопроєкції.

Тобто вигадувати координату заборонено джерелом, а не обережністю агента.
Вибір лишається один: прибрати `defmacro` з таблиці (CML втратить обробку
форми, `src/macros.rs:149`) або тримати fail-closed із ясною помилкою.

Підсумок: **23 з 24** операцій мають джерело координати.

## Виміряно: дванадцять байтів, за якими C-рантайм адресує операції

`apply_sid_callable` (`src/c_backend.rs:819-840`) вибирає функцію за плоским
байтом. Це єдина справжня байтова адресація в C-бекенді; `switch` на :929 —
лише таблиця підписів для друку, вона поведінку не змінює.

Зіставив кожен байт із доменним експортом Contract 12:

| Байт | Ім'я в 11.8 | Координата на 12.0 |
|---:|---|---|
| 2 | `atom?` | D3 `010` |
| 3 | `eq?` | D3 `101` |
| 4 | `cons` | D3 `111` |
| 5 | `car` | D3 `100` |
| 6 | `cdr` | D3 `011` |
| 12 | `plus` | D5 `01010` |
| 13 | `difference` | D5 `01011` |
| 14 | `times` | D5 `10110` |
| 15 | `divide` | D8 `11110110` |
| 26 | `lessp?` | D5 `11010` |
| 28 | **`equalp?`** | **немає** |
| 34 | `equal?` | D8 `11110111` |

**Одинадцять із дванадцяти мають точну доменну координату.** Тобто перехід
`apply_sid_callable` на доменну адресацію — не переписування з нуля, а
заміна одинадцяти гілок.

Єдина прогалина — слот 28 `equalp?`. Він живе не в доменній драбині, а в
`contracts/exact-q-binary-contract.lisp` як `00011100` з відношенням
`numeric-equality` над `exact-rational-sequence`. Тому доменної координати в
нього немає й не буде: це інший простір ідентичностей.

Вибір для нього: лишити окрему гілку за байтом, або перевести на exact-q
ідентичність як на окремий тип.

## Межа, яку треба перетнути: два простори ідентичностей

Найважливіше, що дала ця робота. У Contract 12 існують **два різні простори
семантичних ідентичностей**, і CML вживає обидва, не розрізняючи.

| Простір | Що це | Представлення | Де живе |
|---|---|---|---|
| Доменна драбина | `(ширина, біти)` | `CoreDomainIdentity` | `lib/domains/d1..d11.lisp` |
| exact-q | 8-бітне відношення над точними раціональними | **окремого типу немає** | `contracts/exact-q-binary-contract.lisp` |

Три таблиці CML перетинають цю межу:

**`MATH_SIDS`** (`src/semantic.rs:117`) — 11 літералів: 8 доменних
(`plus`, `difference`, `times`, `divide`, `mod`, `quotient`, `lessp?`,
`greaterp?`) і 3 exact-q (`equalp?`, `not-greaterp?`, `not-lessp?`).

**`apply_sid_callable`** (`src/c_backend.rs:819`) — 12 байтів: 11 доменних,
1 exact-q (слот 28).

**`sens_compat`** — 35 літералів, з них 3 exact-q.

### Наслідок

`[CoreDomainIdentity; 11]` **не складається**: три елементи не мають доменного
подання. Потрібен або перелічуваний тип на два варіанти, або два окремі масиви.

Будь-який порт, що зводить усе до `CoreDomainIdentity`, зламається саме на цій
межі — і зламається **тихо**, бо `0b00011100` як D8 `00011100` — валідне
значення з іншим змістом.

### Три exact-q відношення (перевірено на 12.0)

    identity 00011100  numeric-equality    (=)
    identity 00011101  nondecreasing       (<=)
    identity 00011110  nonincreasing       (>=)

Вони існують, вони живі, і `exact-q-binary-contract.lisp` є і на `2986ad67`,
і на `main`. Їм не потрібна доменна координата — їм потрібен власний тип.
