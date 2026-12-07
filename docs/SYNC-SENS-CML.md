# Синхронізація SENS ↔ CML — Contract 12.0

## Актуальний handoff · 2026-12-07 · перевірка GitHub на 02:17–02:19 UTC

Цей блок має пріоритет над нижчими історичними checkpoint-записами. Він фіксує відокремлені канали SENS authority / CML build pin / verified observed snapshot. Жоден статус `in_progress` не є PASS.

### Точні канали та нормативна межа

- **Мовна влада:** SENS Contract 12.0, owner-ratified; канонічний blob `c0732b6403dfaf653415d3b13de94ad35a11202c`. Contract 12.0 забороняє активні SID8/Sens8/Function8 identity та compatibility fallback у поточному execution path.
- **Verified observed snapshot CML:** `a1438816cd3fa4490e592a69dcc2b9084f68d960`. Це точний SENS commit, записаний у CML `upstream-revisions.lisp` як `observed-current`; не підміняти його автоматично найновішим рухом `main`.
- **SENS `main` після цього snapshot:** `212918ba54...` на момент перевірки; SENS CI run `47734506566` ще виконував збірку/перевірку REPL. Новіший HEAD не стає перевіреним pin лише через те, що він новіший.
- **CML build-source / supported-pin / gitlink:** SENS 11.8, `d0787a40fcea36501747732aa61b6de19fe29c70`. Це тимчасова API-збірна база для legacy root pipeline, не нормативна семантична ціль і не твердження про Contract-12 support.
- **CML HEAD:** `7c683ba63ede1569d46eb7be39b1af668e8a6590` (`master`). Коміт оновив тільки перевірений `observed-current` до SENS snapshot `a1438816`; build pin залишився на 11.8.
- **Compatibility claim CML:** `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`. Не піднімати claim або build pin до завершення root exact-domain міграції.

### CI: факти, не припущення

- **CML D1 replay:** run `47734377164` на SHA `fee6ab3204` — `success`. Найновіший replay на HEAD `7c683ba63e`, run `47734615817`, на момент перевірки ще `in_progress`.
- **CML C1→C2 executable:** run `47734377134` на SHA `fee6ab3204`: обидві матричні jobs `c2-executable (1)` та `c2-executable (2)` завершилися `success`, включно з materialization/run C2 і focused export-consumer tests. Порівняння двох clean runs ще було `in_progress`; це не повний успіх усього workflow.
- **CML exact HEAD C2:** run `47734615865` на SHA `7c683ba63e` — `in_progress`; дві matrix jobs дійшли до кроку запуску окремого C2. Exact-head PASS ще не оголошено.
- **SENS main:** run `47734506566` на SHA `212918ba54` — `in_progress`; compile/REPL checks ще не завершені. Окремий Lisp→SENS run `47734334324` на `7e9b341695` — `success`, але він не замінює повний SENS CI.
- **Виправлені старі RED:** CML D1 run `47734202077` падав на `cargo fmt --check`; після rustfmt D1 replay на `fee6ab3204` зелений. CML C2 runs на `20e69bd2` / `be99d96a` падали через тестовий виклик `crate::sens_compat::sid!`; exported macro належить crate root, виклик виправлено на `crate::sid!`, а обидві C2 matrix jobs на `fee6ab3204` пройшли.
- **Старий SENS PR RED не є RED main:** run `47733473972` був на застарілому PR head `0c02559b5b` і не знайшов `scripts/generate-flat-semantic-registry.py`. Не переносити цей результат на поточний `main` без повторної перевірки exact HEAD.

### Відкриті експортні зміни та заборонені shortcuts

- SENS PR **#6513** публікує `contracts/sens-domain-export-v1.tsv` (2 558 точних записів із D1–D11) та SENS-owned generator. Це **exact identity inventory**, але сам TSV не містить callability, admission, law/proof/authority або CML mechanism status; це не готовий compiler semantic admission.
- SENS `sens-cml-export.contract` / CML `contracts/mylisp-cml-export.lisp` — окремий `cml-export-1` surface/role inventory, digest `c016086d58cbd33b`; не змішувати його з typed `compiler-semantic-input/1`.
- Typed compiler intake наразі `compiler-semantic-input/1`, вузький зріз D3/D4 (9 запитів). PR CML #665 із заголовком `/2` фактично не є доведеним schema v2; не зливати/не називати його v2 без незалежного producer+consumer доказу.
- CML PR **#714** не приймати як Contract-12 міграцію: його опис спирається на старий slot→domain crosswalk / `sens_legacy_identity`, якого немає в поточному master і який суперечить забороні Contract 12. Його branch-create workflow `47734169313` також спрацював відповідно до чинної заборони створювати нові гілки. Не відновлювати crosswalk заради зеленого CI.
- CML PR **#710** лишався draft і мав непогашену залежність, зазначену в самому PR; не переносити його legacy surface ID list у Contract-12 identity без exact-domain моделі й доказів.

### Блокери справжнього Contract-12 cutover

1. Root CML AST/IR/parser/lowering/compiler та частина backend paths ще спираються на `Sid8` / `sid!` тимчасового SENS 11.8 build pin.
2. Потрібно провести SENS-owned exact-domain identity (точний domain + width + bits) через root AST та IR. Identity, callable role, admission law/proof/authority provenance і CML execution-mechanism status — окремі поля/факти, не один legacy ID.
3. Кожний backend портувати вертикально з позитивними й негативними свідками: однакові payload у різних доменах, неправильна ширина, stale provenance, непідтверджена/недопущена identity, blocked mechanism та runtime behavior.
4. Лише після exact-head доказів root pipeline можна рухати `external/sens` / supported pin із 11.8 на Contract 12 та піднімати compatibility claim.

### Операційний статус субагентів

Підключені Remote Desktop пристрої під час перевірки були offline. Notion Custom Agent search повернув `entitlement_required` (потрібен Business plan або вище). Тому **субагентів фактично не запущено**; паралельні GitHub API перевірки не видаються за субагентну роботу. Нові гілки не створювалися, force-push і merge не виконувалися.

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
