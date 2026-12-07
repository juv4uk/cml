# Міграція CML на SENS Contract 12.0

**Статус:** план і межі міграції; повна підтримка не реалізована. Перевірено 2026-12-07.

## Канонічні факти

- SENS `main` / нормативна ціль: `a1438816cd3fa4490e592a69dcc2b9084f68d960`, Contract 12.0.
- CML `external/sens`, `build-source` і `supported-pin`: `d0787a40fcea36501747732aa61b6de19fe29c70` (SENS 11.8), тимчасова збірна база старого root pipeline.
- CML `observed-current`: `a1438816cd3fa4490e592a69dcc2b9084f68d960`.
- Contract 12.0 authority blob: `c0732b6403dfaf653415d3b13de94ad35a11202c`.
- `sens-cml-export.contract` — окремий inventory поверхонь/ролей; він не є compiler semantic admission.

## Чому не можна зробити масову заміну SID8

Історичний `Sid8` — плоский слот старого реєстру, а не пара `(domain, bits)`. Його довжина не доводить належність до D8, а числове значення не можна інтерпретувати як координату домену. Тому:

- Заборонено перетворювати `sens::sid!(XXXXXXXX)` на `D8(XXXXXXXX)` або на інший домен за таблицею legacy slot → domain.
- `CoreDomainIdentity` — обмежена callable-підмножина, а не універсальний контейнер D1–D11. Його не можна розширити через alias або трактувати як `DomainIdentity`.
- `DomainIdentity` має зберігати точну ширину, payload і домен. Додатково потрібні SENS-owned law/proof/authority provenance і окремий CML mechanism status.
- `defmacro` не має підтвердженої координати в чинній драбині й лишається fail-closed. `equalp?`, `not-greaterp?` та `not-lessp?` мають окремі exact-Q записи, але їхні історичні восьмибітні поля самі по собі не є Contract-12 `DomainIdentity`; не виводити домен або викличність із цих значень без SENS-owned typed rule/proof.

`src/sens_legacy_identity.rs`, `src/contract12.rs` і `scripts/migrate_contract12_identity.py` вилучені, оскільки містили або могли відтворити legacy slot → domain crosswalk. `src/sens_compat.rs` наразі присутній лише як тимчасовий byte-preserving shim для build pin SENS 11.8: `Sid8`/`Sens8` є aliases до `sens::Sens8`, а `sid!`/`sens!` делегують до `sens::sens!` без remapping. Цей shim не є Contract-12 `DomainIdentity`, не доводить law/proof/authority і не дає права на current-SENS admission чи backend dispatch. Не розширювати його domain mappings і не використовувати в Contract-12 execution path.

## Поточна межа

- Root CML AST/IR, parser, lowering, compiler і бекенди поки використовують `sens::Sid8`/`sens::sid!`/`sens::sens!` від тимчасового SENS 11.8 build pin. Це історичний підтримуваний build path, а не Contract 12 support.
- Окремий proof-carrying exact-domain candidate (наприклад, gated `current_exact_model`) не робить root CLI/compiler сумісним, доки не доведено, що production entrypoint реально його використовує.
- `build.rs` вже розширено для розпізнавання бітових токенів змінної довжини 1–11, але генератор Canon усе ще має legacy SID8 output/consumer. Парсер токенів сам по собі не є міграцією semantic authority.
- Поточний typed producer/consumer contract — `compiler-semantic-input/1`; не називати PR #665 реалізацією `/2`.
- `compatibility.lisp` лишається `contract=(2 0)`, `observed-upstream-contract=(12 0)`, `status=upgrade-required`.

## Послідовність міграції

1. Додати/зафіксувати SENS-owned machine-readable exact-domain export із точним `DomainIdentity`, law, proof, authority і provenance. Не будувати його з legacy rows.
2. Зробити CML reader споживачем цього export та розділити `DomainIdentity`, callable core role і admitted execution mechanism у типах, не через aliases.
3. Провести exact identity крізь AST і IR. Legacy `Sid8` залишати лише в явно окремому 11.8 compatibility lane до видалення цього lane; не конвертувати legacy slots у нові ідентичності.
4. Портувати кожен backend вертикально. Тести мають охоплювати collision між доменами з однаковим payload, stale provenance, unsupported/research identity, blocked mechanism і фізичне виконання.
5. Перемістити production build pin на SENS 12 лише після того, як root parser/lowerer/compiler/backend споживають exact-domain шлях і exact-head CI проходить.
6. Лише після цих свідчень переглядати global compatibility claim.

## Операційні застереження

- Не створювати нові гілки, не force-push і не робити mass merge.
- Не зливати PR #665 як schema `/2`; не зливати PR #705 без повної перевірки.
- Жоден CI audit із назвою diagnostic/non-release не є доказом release build.
- Не підміняти відсутній локальний Cargo run заявою про локальну перевірку; використовувати exact-head GitHub Actions.

**Критерій готовності:** CML root production pipeline приймає SENS-owned exact-domain identities, law/proof/authority та provenance; немає активних SID8 compatibility projections у Contract 12 execution path; кожен заявлений backend має позитивні й негативні свідчення; exact-head CI зелений.

## Актуальний checkpoint перевірки · 2026-12-07

- CML C2 run `47734377134`: обидві незалежні clean-run матриці завершилися **success**; фінальний `compare-two-clean-runs` ще виконується на момент цього запису. D1 replay `47734377164` — **success**.
- SENS producer digest correction виконується вузьким PR #6509 на точній основі `main` `a1438816cd3fa4490e592a69dcc2b9084f68d960`; новий exact-head SENS CI `47734184560` ще виконується. До злиття цього PR чинний inventory artifact/digest CML лишається `c016086d58cbd33b`; producer-boundary correction `634e301e535641f9` ще не є чинним main artifact.
- Ці результати підтверджують focused checks і дві C2 матриці, але не повний Contract-12 root CLI/compiler/backend cutover. Production pin і global compatibility claim не змінюються.
