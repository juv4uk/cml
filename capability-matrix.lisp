; capability-matrix.my — machine-readable per-backend contract/capability matrix
; Машинно-читабельна матриця можливостей/контракту на бекенд.
; THIS IS THE SINGLE SOURCE OF TRUTH for what each backend supports.
; compatibility.my's global `supported` list is DEPRECATED for backend-specific
; queries; this matrix is authoritative for CI gates and per-backend contracts.
;
; Structure:
; - global-contract: the highest contract ALL backends collectively support
; - backends: map backend-name -> {contract, capabilities, evidence, status}
;
; Contract versioning:
;   (major . N) — breaking semantic change
;   (minor . N) — additive, backward-compatible semantic change
;
; Capabilities are lowercase keywords matching the IR variants and forms
; that lowering admits and backends classify.
;
; Evidence references: each capability MUST have a test or physical evidence
; traceable to pushed code. Unverified capabilities are rejected at CI time.
;
; Status values:
;   supported    — capability implemented, tested, evidence in pushed code
;   unsupported  — capability explicitly NOT implemented, fail-closed
;   planned      — capability on roadmap, not yet implemented
;   experimental — capability partially implemented, not production-ready

((kind . cml-capability-matrix)
 (version . (1 0))
 (global-contract . (2 0))
 (note . "Global contract remains 2.0 because NO backend reaches 2.1: fpga-lisp and x86-freestanding both lack first-class builtins. Contract 2.1 is defined as first-class builtins ALONE (compatibility.lisp:220-223: lowering reifies Prim as App(Var builtin, args); builtins bootstrap into global_env as ordinary callable values). Rationals and strings are separate capability keys, not 2.1 features; named error kinds belong to Contract 3.0. Попередня нотатка змішувала ці три речі — виправлено 2026-12-07.")

 (backends
  . ((fpga-lisp
      . ((contract . (2 0))
         (status . supported)
         (isa . (1 4))
         (capabilities
          . ((integer . supported)
             (rational . unsupported)
             (string . unsupported)
             (nil . supported)
             (true . supported)
             (quote . supported)
             (proper-list . supported)
             (dotted-list . supported)
             (cond . supported)
             (lambda-fixed-arity . supported)
             (lambda-variadic . unsupported)
             (lambda-bare-symbol-params . unsupported)
             (application . supported)
             (cons . supported)
             (car . supported)
             (cdr . supported)
             (eq . supported)
             (atom . supported)
             (equal? . supported)
             (defmacro . supported)
             (def . supported)
             (recursive-def-letrec . supported)
             (let-as-lambda-lowering . supported)
             (variadic-up-to-eight-arguments . supported)
             (typed-buffer-i32 . unsupported)
             (typed-buffer-f32 . unsupported)
             (numeric-buffer-map-i32 . unsupported)
             (numeric-buffer-map-f32 . unsupported)
             (first-class-builtins . unsupported)
             (builtin-shadowing . unsupported)
             (error-kind-divisionbyzero . unsupported)
             (error-kind-numericoverflow . unsupported)
             (error-kind-parse . unsupported)
             (error-kind-invalidform . supported)))
         (evidence
          . ((tier-1-conformance . "tests/conformance_test.rs: 35 fixtures selected, 32 checked, 3 skipped")
             (def-letrec . "evidence/length/")
             (equal? . "cml_equal subroutine verified")
             (defmacro . "macro expansion verified")))
         ; Заяви цього бекенда, що розійшлися з кодом. Статуси НЕ змінені: для
         ; кожного потрібен рантайм-свідок або рішення власника, а не лише
         ; емісійний шлях.
         (known-stale-claims
          . ((lambda-variadic . ((declared . unsupported)
                                 (code . "src/compiler.rs:737-755 — гілка Params::Variadic біндить rest-список з R0, гейта немає")
                                 (why-not-changed . "немає тесту, що виконує variadic-лямбду на fpga")))
             (lambda-bare-symbol-params . ((declared . unsupported)
                                           (code . "src/compiler.rs:756-760 — гілка Params::AllRest; (lambda args …) лоуериться сюди")
                                           (why-not-changed . "емісія є, виконання на fpga не доведене")))
             (error-kind-parse . ((declared . unsupported)
                                  (code . "src/parser.rs:66-71 — префікс `Parse: ` дає reader, спільний для ВСІХ бекендів")
                                  (why-not-changed . "це frontend-рівень, не per-backend властивість; місце таких ключів — global-admission")))
             (caar-cadr-cddr-cadddr-target . ((was . "чотири механізми писали результат у R1 і не мали параметра target_reg")
                                              (effect . "(caar x) як значення лишав результат у R1, а (cons (caar x) (cadr x)) затирав перший аргумент")
                                              (fixed . "додано target_reg і фінальний MOV, як у compile_add_mechanism")
                                              (verified-by . "статична звірка: 15 механізмів, 14 з target_reg, усі виклики відповідають сигнатурам")))
             (dead-caddr-mechanism . ((what . "compile_caddr_mechanism визначена (src/compiler.rs:498), але жодна гілка compile_sid_call її не викликає")
                                      (effect . "SID-виклик caddr доходив до panic!. Після validate_callable_sid він дає названу відмову")
                                      (why-not-wired . "бітову координату caddr не вигадую: її немає серед 14 гілок диспетчера, а вигадувати SID заборонено")
                                      (next . "власнику вирішити: прибрати функцію чи додати гілку з ратифікованою координатою")))
             (quoted-string . ((declared . "string . unsupported")
                               (fpga . ((status . fixed)
                                        (what . "Quoted::Str тепер відхиляється у validate_quoted, як Quoted::Float/Rational")
                                        (where . "src/compiler.rs:134, емісія :630 — unreachable!")
                                        (verified-by . "tests/semantic_ir_rejection_test.rs: quoted_string_is_typed_rejection_not_silent_symbol_on_fpga")
                                        (corpus-impact . "нуль: у корпусі SENS немає жодної (quote "рядок") — 0 на HEAD і 0 на піні d0787a40 (SENS 11.8, на час виміру 2026-12-07), перевірено розбором AST")))
                               (c-backend . ((status . open)
                                             (what . "Quoted::Str(s) => mk_sym(\"{s}\") — той самий fail-open, c_backend.rs:1270")
                                             (why-not-changed . "виправлення змінює вивід C-програм; рішення власника — відхиляти чи переводити на mk_string (TAG_STRING уже є)")))
                               (contrast . "x86-freestanding відхиляв і раніше: x86_freestanding.rs:1513")))
             (fixture-count . ((declared . "35 fixtures selected, 32 checked, 3 skipped")
                               (code . "виміряно 2026-12-07: external/sens@d0787a40 (11.8) мав 239 фікстур, з них tier-1 — 32; external/sens@3c301487 (12.0) має 42 фікстури, з них tier-1 — 16. Тобто корпус скоротився на 197 записів, а tier-1 — удвічі; шапка файлу пояснює це вилученням SID8/Latin call-heads. Джерело «35 selected» знайдено: це не цифра SENS, а рядок `CONFORMANCE SUMMARY` із власного `tests/conformance_test.rs`, який рахується під час прогону (supported+unsupported+failed). Тому воно й не збігається з корпусом SENS — це різні речі. Переміряти його тут неможливо: потрібен `cargo`, якого в середовищі немає; число залежить від того, які фікстури тест завантажує")
                               (why-not-changed . "число прив'язане до рухомого upstream; має рахуватися від SHA піна")))))))

     (c-backend
      . ((contract . (2 1))
         (status . supported)
         (note . "C-backend-only 2.1+ slice. Global contract remains 2.0. Implements first-class builtins, rationals, strings, let, structural equal?, Contract 3.0 named errors (DivisionByZero/NumericOverflow), and decimal-comma literals via reader→IR.")
         (capabilities
          . ((integer . supported)
             (rational . supported)
             (string . supported)
             (nil . supported)
             (true . supported)
             (quote . supported)
             (proper-list . supported)
             (dotted-list . supported)
             (cond . supported)
             (lambda-fixed-arity . supported)
             (lambda-variadic . supported)
             (lambda-bare-symbol-params . supported)
             (application . supported)
             (cons . supported)
             (car . supported)
             (cdr . supported)
             (eq . supported)
             (atom . supported)
             (equal? . supported)
             (defmacro . supported)
             (def . supported)
             (recursive-def-letrec . supported)
             (let . supported)
             (variadic-all-arities . supported)
             (typed-buffer-i32 . supported)
             (typed-buffer-f32 . unsupported)
             (numeric-buffer-map-i32 . supported)
             (numeric-buffer-map-f32 . unsupported)
             (first-class-builtins . supported)
             (builtin-shadowing . supported)
             (higher-order-builtin-argument . supported)
             (error-kind-divisionbyzero . supported)
             (error-kind-numericoverflow . supported)
             (error-kind-parse . supported)
             (error-kind-invalidform . supported)))
         (evidence
          . ((tier-1-matrix . "c_backend_conformance_test.rs: 35 selected, 26 supported-value, 9 supported-error")
             (contract-2.1-matrix . "c_backend_conformance_test.rs: 3 selected, 3 supported")
             (rational . "tests/exact_rational_upstream_authority_test.rs: pinned Lisp-owned add/sub/mul/div/reduction/int-mix/unary-minus C-backend execution")
             (string . "tests/string_values_test.rs: literal, quoted string, eq, and string-in-cons; tests/core_values_test.rs")
             (first-class-builtins . "c_backend_test.rs: c_backend_calls_a_builtin_stored_as_a_value (:124), c_backend_lexically_shadows_an_ordinary_builtin (:132), c_backend_passes_a_builtin_as_a_higher_order_argument (:186)")
             (let . "c_backend_test.rs: compiles_let_to_c_and_runs_it")
             (structural-equal? . "c_backend_test.rs: c_backend_current_predicates_return_upstream_record_domains (:178), кейс equal_structural_same (:179) — окремої функції structural_equal_* не існує")
             (defmacro . "tests/macro_pipeline_test.rs:35 — макрос розгортається у спільному frontend (src/build.rs:95 expand_macros) до C-емісії, і тест виконує C-бінарник")))))

     (x86-freestanding
      . ((contract . (2 0))
         (status . supported)
         (target-abi . wsm-os)
         (capabilities
          . ((integer . supported)
             (rational . unsupported)
             (string . unsupported)
             (nil . supported)
             (true . supported)
             (quote . supported)
             (proper-list . supported)
             (dotted-list . supported)
             (cond . supported)
             (lambda-fixed-arity-one . supported)
             (lambda-variadic . supported)
             (lambda-bare-symbol-params . supported)
             (application . supported)
             (cons . supported)
             (car . supported)
             (cdr . supported)
             (eq . supported)
             (atom . supported)
             (equal? . unsupported)
             (defmacro . unsupported)
             (def . supported)
             (recursive-def-letrec . unsupported)
             (def-self-tail-recursive . supported)
             (let . supported)
             (variadic . unsupported)
             (typed-buffer-i32 . unsupported)
             (typed-buffer-f32 . unsupported)
             (numeric-buffer-map-i32 . unsupported)
             (numeric-buffer-map-f32 . unsupported)
             (first-class-builtins . unsupported)
             (builtin-shadowing . unsupported)
             (platform-calls . supported)
             (pci-config . supported)
             (mmio . supported)
             (tail-self-call . supported)
             (error-kind-divisionbyzero . unsupported)
             (error-kind-numericoverflow . unsupported)
             (error-kind-parse . unsupported)
             (error-kind-invalidform . supported)))
         ; Ті самі frontend-рівневі розбіжності, що й у fpga-lisp вище.
         (known-stale-claims
          . ((defmacro . ((declared . unsupported)
                          (contradiction . "fpga-lisp і c-backend заявляють supported для тієї самої можливості")
                          (code . "src/build.rs:95 — expand_macros виконується ДО вибору бекенда, тож defmacro не може залежати від бекенда")
                          (why-not-changed . "немає тесту, що виконує defmacro на x86-freestanding")))
             (error-kind-parse . ((declared . unsupported)
                                  (code . "src/parser.rs:66-71 — reader спільний для всіх бекендів")
                                  (why-not-changed . "frontend-рівень, не per-backend властивість")))))
         (evidence
          . ((integer . "x86_freestanding_test.rs: fixnum_range_is_owned_by_the_target_contract")
             (add . "x86_freestanding_test.rs: named_definition_uses_a_lexical_let_binding; checked_add_and_sub_produce_inline_arithmetic; fixnum_range_is_owned_by_the_target_contract")
             (sub . "x86_freestanding_test.rs: out_of_line_named_self_tail_recursion_reuses_its_native_frame; checked_add_and_sub_produce_inline_arithmetic; fixnum_range_is_owned_by_the_target_contract")
             (quote . "x86_freestanding_test.rs: compiler_corpus_quote_radio_returns_the_interned_symbol")
             (atom . "x86_freestanding_test.rs: primitive_slice_uses_only_ratified_runtime_imports")
             (eq . "x86_freestanding_test.rs: compiler_corpus_eq_on_matching_and_differing_quoted_symbols")
             (cons . "x86_freestanding_test.rs: frozen_cons_fixture_is_deterministic_and_assembles; named_definition_allocates_a_list_through_the_asm_nucleus")
             (car . "x86_freestanding_test.rs: primitive_slice_uses_only_ratified_runtime_imports")
             (cdr . "x86_freestanding_test.rs: primitive_slice_uses_only_ratified_runtime_imports")
             (cond . "x86_freestanding_test.rs: standalone_cond_true_false_branch_selection_witness")
             (let . "x86_freestanding_test.rs: named_definition_uses_a_lexical_let_binding")
             (lambda-variadic . "x86_freestanding_test.rs: variadic_lambda_application_packs_cons_list")
             (lambda-bare-symbol-params . "x86_freestanding_test.rs: all_rest_lambda_application_packs_cons_list")
             (frozen-cons . "frozen_cons_fixture_is_deterministic_and_assembles")
             (pci-config . "pci_config_calls_are_explicit_target_abi_imports")
             (tail-recursion . "explicit_self_tail_call_loop_lowers_without_calls")
             (self-tail-recursive-def . "self_tail_recursive_def_compiles_with_correct_structure")))))))


 ; Global (backend-independent) admission gates — not backend capabilities.
 ; These never raise global-contract above 2.0 (see claim-authority in compatibility.my).
 (global-admission
  . ((reader-apostrophe-4.0 . ((status . supported)
                               (evidence . "tests/reader_contract_test.rs")))
     (reader-decimal-comma-5.0 . ((status . partial)
                                  (evidence . "tests/decimal_separator_test.rs tests/c_backend_test.rs")))
     (canon-binder-reservation-6.0 . ((status . partial)
                                      (evidence . "tests/canon_reservation_test.rs tests/shadowing_test.rs")))
     (claim-authority-guard . ((status . supported)
                               (evidence . "tests/contract_claim_authority_test.rs")))))

 (contract-claims
  . ((CML-IMPLEMENT-CONTRACT-2.1
      . ((status . reconciled)
         (note . "Historical task claimed CML implements contract 2.1 globally. Reconciled: C-backend implements 2.1 slice; fpga-lisp and x86-freestanding remain at 2.0. Global contract stays 2.0. This claim is not evidence of global 2.1 conformance.")
         (per-backend . ((c-backend . supported) (fpga-lisp . unsupported) (x86-freestanding . unsupported)))))))


 (validation-rules
  . ((global-contract-is-min-of-backends
      . "global-contract major/minor must equal the minimum contract version across all backends with status=supported")
     (no-claim-without-evidence
      . "every capability marked 'supported' must have a corresponding evidence entry")
     (fail-closed-on-missing
      . "capabilities not explicitly listed default to 'unsupported' for that backend")
     (no-silent-downgrade
      . "a capability once 'supported' cannot become 'unsupported' without explicit evidence of removal"))))
