# Синхронізація SENS ↔ CML — Contract 12.0

## Актуальний handoff · 2026-12-07 · перевірка GitHub на 02:55 UTC

Цей блок має пріоритет над нижчими історичними checkpoint-записами. Він описує вже виконаний pin cutover, поточний build RED і межі того, що ще не доведено. Статус in_progress ніколи не означає PASS.

### Канон і revision pins

- **Семантична влада:** SENS Contract 12.0; нормативний файл contracts/language-contract-12.lisp, blob c0732b6403dfaf653415d3b13de94ad35a11202c. SENS володіє exact-domain identity, law, proof та правом виклику; CML — AST/IR/lowering і backend mechanisms.
- **Pin cutover виконано:** CML commit 6fc5a5b09ec5f25929a5063b93ca2ad4d4a9ebdd перевів усі активні SENS revision channels і gitlink external/sens на Contract-12 snapshot a1438816cd3fa4490e592a69dcc2b9084f68d960. Актуальний upstream-revisions.lisp повторно перевірено: build-source, supported-pin і observed-current мають саме цей SHA. Це навмисний breaking cutover, а не твердження про завершену сумісність.
- **Cargo graph синхронізовано:** Cargo.lock містить sens 0.42.3, сумісний із SENS 12.0 package graph (commit 05bf7fc650fac54dbe48d5add99d4201f5c0c2ee). Успішний Cargo resolution не дорівнює успішній компіляції CML.
- **Compatibility claim лишається чесним:** compatibility.lisp = contract=(2 0), observed-upstream-contract=(12 0), status=upgrade-required. Заборонено повертати 11.8 або додавати alias/crosswalk для старого SID8 лише заради зеленого CI.

### CI: фактичні результати на перевірених SHA

- **CML D1:** run 47738639605 на SHA 8ec1c1da410bed647194ab169c83ae8c6440d3a2 — failure. Крок Format пройшов. Компіляція далі падає на відсутніх у SENS 12.0 sens::Sid8, sens::sid!, sens::sens!, Sens8; є також несумісний pattern match Value::Pair (у current SENS це не старий двопольовий tuple variant). Це root API migration blocker, не форматування.
- **CML modern-pin diagnostic audit:** run 47738542754 — success лише як діагностичний звіт, не production build. Аудит зафіксував candidate_full_cml_compiles=false, приблизно 142 попередні compile diagnostics / 100 діагностичних сайтів у root compiler/backend. Не трактувати audit success як compiler success.
- **CML C1→C2:** run 47738677312 на SHA 34a0e3222c15cc1bcc3bf267bbd02870d2ca0c25 — дві matrix jobs ще in_progress на час перевірки. PASS не заявлено.
- **Ізольований GPU compiler-export consumer:** run 47738042373 на старішому SHA e071bc5bc5c8aa755266850dd192adb3a41ca79a — success. Це підтверджує вузький export consumer на тій ревізії, а не весь CML Contract-12 compiler на поточному pin.
- **SENS main:** main = b987d273e1730cbc02b7c5e522eb9003ce87aaa0; SENS CI run 47737781047 і Lisp→SENS run 47737781041 — success на цьому SHA. Відкритий SENS PR #6514 (exact-domain export, head 880036af...) має окрему незавершену перевірку; PR #6515 (flat registry outer list, head 3aaa54be...) також не вважати злитим у main.

### Транспортний RED проти семантичної міграції

- **Flat registry parse:** SENS PR #6515 змінює lib/surface/semantic-registry.flat.lisp із 181 незалежних top-level рядків на одну обгортку-список; це відповідає legacy структурному матчингу CML build.rs. CML commit ba79d2cff25377f94b4f612501457c7ae28610b5 також додав обробку окремих top-level flat rows. Перевірку формату не плутати з допуском до виконання.
- **Заборонена інтерпретація:** flat-файл — інвентарна/проєкційна форма з історичним 8-бітним полем. Він не є DomainIdentity, law, proof, authority, callable admission чи CML mechanism permission. Будь-яке генерування Sid8/operation map із цього першого поля — тимчасова legacy зона, яку потрібно прибрати; не розширювати її.
- **Точний SENS шлях:** використовувати SENS-owned DomainIdentity / CoreDomainIdentity та typed compiler-semantic-input/1 із law/proof/authority provenance. Наявний typed corpus — вузький початковий зріз D3/D4 (9 запитів: 7 D3, 2 D4), не загальне покриття D1–D11. Не називати PR #665 реалізацією schema /2 без producer+consumer доказу.
- **Root CML port ще не виконано:** AST/IR/parser/canon/lowering/compiler/backends мають активні SID8/Sens8 маршрути. Міграція повинна переносити повну доменну координату (domain + exact bits/width), callable role, provenance та окремий mechanism status; не замінювати старі байти іншим псевдонімом.

### Семантичні блокери — не вирішувати кодовою здогадкою

- mod неоднозначний: D6 010100 / remainder / остача проти D8 00101100 / mod / модульна-остача. Позитивного свідка з очікуваним значенням немає. Не створювати crosswalk.
- equalp? не має ратифікованої доменної координати в поточному SENS export; його не прирівнювати до equal?.
- defmacro не має підтвердженої Contract-12 callable/admission координати. Не синтезувати з D4/D5 projection.
- Скорочення fixture corpus 239→42 і зміна арифметичних форм вимагають окремого conformance рішення/свідків; збіг очікуваного числа не доводить еквівалентність операції.

### Робота й координація

- У цьому проході я зафіксував два rustfmt виправлення тестів (e071bc5b..., e1d7de27...) і додав tests/skylake_codegen_test.rs до D1 push/PR path filters (39dd4670...). Це прибрало початковий форматувальний RED; воно не усунуло root Contract-12 compile failure.
- Існуючі гілки/PR із назвою agent — лише Git-артефакти; це не доказ того, що новий субагент був запущений у цій сесії. Прямого subagent-spawn tool тут немає; Notion Custom Agents недоступні за поточним entitlement, віддалені робочі станції offline. Тому субагентів цією сесією фактично не запущено. Не приписувати чужі коміти цьому проходу.
- Не виконувалися force-push, merge або обхід branch policy.

### Наступні безпечні кроки

1. Винести legacy SID8-generated constants і flat projection із семантичного шляху; починати з root reader/AST/IR та точного typed D3/D4 intake.
2. Зробити негативні свідки для міждоменних однакових payload, неправильної ширини, застарілого provenance, non-admitted identity та blocked backend mechanism.
3. Отримати власницькі рішення/свідки для mod, equalp?, defmacro і зміни корпусу до admission цих операцій.
4. Портувати backend вертикальними зрізами; лише після exact-head D1/C1→C2 і повного SENS CI PASS розглядати зміну upgrade-required.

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
