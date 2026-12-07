# Синхронізація SENS ↔ CML — Contract 12.0

Перевірено 2026-12-07. Цей checkpoint описує фактичний split build pin / observed-current і незавершений root port.

## Джерела влади та pins

- SENS `main` / Contract 12.0: `a78e1e92db64d5c0e6920a7c0f86937beeed1c31`.
- Канонічний `contracts/language-contract-12.lisp`: blob `c0732b6403dfaf653415d3b13de94ad35a11202c`.
- CML `external/sens`, `build-source`, `supported-pin`: `d0787a40fcea36501747732aa61b6de19fe29c70` (SENS 11.8) — тимчасова збірна база старого root pipeline.
- CML `observed-current`: `a78e1e92db64d5c0e6920a7c0f86937beeed1c31` (SENS Contract 12.0).
- `sens-cml-export.contract`: blob `85b733c304177fb040153fadeb24fc5854cd8793`, digest `c016086d58cbd33b`; це inventory поверхонь/ролей, не compiler semantic admission.
- `compatibility.lisp`: `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

**Висновок:** upstream current — Contract 12.0, але CML root production compiler ще не є Contract-12 consumer. Build pin 11.8 тимчасовий і не підвищує support claim.

## Що було виправлено в цьому проході

- `Cargo.lock` узгоджено з SENS 11.8 manifest: `sens 0.41.0` + `serde`/`serde_derive`; початковий lockfile фіксував `sens 0.42.3` і ламав clean Cargo graph.
- Видалено експеримент `sens_compat` (SID8/Sens8 aliases/macros), `sens_legacy_identity` (legacy slot crosswalk), універсальний D8 helper `contract12.rs` та скрипт, який міг відтворити compatibility rewrite.
- Відкотили тільки механічні substitutions `crate::sens_compat::*` із 19 root Rust-файлів назад до справжнього `sens::Sid8` API відповідного тимчасового build pin; це не проголошує Contract 12 сумісним.
- `build.rs` tokenizer тепер зберігає quoted strings; окремий валідатор приймає двійкові слова довжини 1–11. Проте Canon generator і root AST/IR pipeline ще мають SID8 consumer/output.
- `docs/CURRENT.md`, task ledger та цей документ узгоджуються з поточним станом.

## Підтверджені блокери

1. **Root API:** AST/IR/lowering/compiler/backend досі зберігають legacy SID8 маршрут на build pin 11.8. Contract 12 потребує прямого `DomainIdentity`, окремої callable role, proof/law/authority provenance і explicit mechanism status.
2. **Build generator:** зміна валідатора ширини 1–11 — лише підготовка. `build.rs` усе ще має legacy semantic registry parsing/output і генерує SID8; він не читає SENS 12 D1–D11 як authoritative exact-domain compiler intake.
3. **Відсутні ідентичності:** `defmacro` та `equalp?` не мають підтверджених координат на 12.0. Не підбирати інші домени/біти за формою або історичним слотом; потрібне рішення про видалення/заміщення, підтверджене SENS.
4. **Schema:** чинна typed compiler boundary — `compiler-semantic-input/1`; PR #665 під назвою `/2` фактично лишив `/1`, не приймати його як schema v2.
5. **CI:** lock/toolchain issues уже адресовані, але exact-head C2/D1 після прибирання shim потрібно дочекатися. Run `47733684246` стартував на SHA `9876cbc4`; `47733654362` на `8f051db6` був D1 replay. На час останнього опитування їхні статуси queued/in progress; це не PASS.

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
