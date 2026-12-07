# Архів legacy x86 freestanding fixtures до Contract 12.0

Цей файл збережений для provenance та відтворення історичних тестів, але не є Cargo test target і не може бути використаний як доказ Contract 12.0.

- Джерело: `tests/x86_freestanding_test.rs`
- Source blob SHA: `c8fc531fce798def1849703db7bbfa8dac4807e5`
- Стан: pre-Contract-12 historical fixture
- Причина архівації: очікував виконання SID8 через `Ir::Sid(sens::Sid8)`, імпорти truth-valued `wsm_atom`/`wsm_eq`, старий NIL-truthiness COND, CondMatch через legacy equality, а також arithmetic/list dispatch напряму за SID8.
- Новий acceptance path: `tests/direct_legacy_x86_dispatch_test.rs` (negative fail-closed tests) та `tests/wsm_os_current_x86_bridge_test.rs` (позитивні D1/Pair/COND тести через поточний SENS mechanism IR).

Нижче точний вміст вихідного тестового файла на момент міграції:

```rust
use sens::Sid8;
use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use cml::ir::{Ir, Params, Quoted};
use cml::lower;
use cml::parser;
use cml::x86_freestanding::{CompileError, X86FreestandingBackend};

const FIRST_FIXTURE_SOURCE: &str = "(cons (quote A) (quote B))";

fn frozen_fixture() -> Vec<Ir> {
    let expressions = parser::parse(FIRST_FIXTURE_SOURCE).unwrap();
    lower::lower_program(&expressions).unwrap()
}

fn sid_call(sid: Sid8, args: Vec<Ir>) -> Ir {
    Ir::App {
        func: Box::new(Ir::Sid(sid)),
        args,
    }
}

fn assemble_and_undefined_symbols(assembly: &str, stem: &str) -> BTreeSet<String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-{stem}-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let object = base.with_extension("o");
    fs::write(&source, assembly).unwrap();

    let assembled = Command::new("cc")
        .args(["-c", "-x", "assembler"])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .output()
        .unwrap();
    assert!(
        assembled.status.success(),
        "assembler failed: {}\n--- generated assembly ---\n{assembly}",
        String::from_utf8_lossy(&assembled.stderr)
    );
    let nm = Command::new("nm").arg("-u").arg(&object).output().unwrap();
    assert!(nm.status.success(), "nm failed");
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(object);
    let undefined: BTreeSet<String> = String::from_utf8(nm.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().last().map(str::to_string))
        .collect();
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "object imported symbols outside wsm-os target ABI: {undefined:?}"
    );
    undefined
}

#[test]
fn frozen_cons_fixture_is_deterministic_and_assembles() {
    let backend = X86FreestandingBackend::new();
    let first = backend.compile_program(&frozen_fixture()).unwrap();
    let second = backend.compile_program(&frozen_fixture()).unwrap();
    assert_eq!(first, second);
    assert!(first.contains(".globl wsm_entry"));
    assert!(first.contains("call wsm_cons"));
    assert_eq!(
        assemble_and_undefined_symbols(&first, "frozen-cons"),
        BTreeSet::from(["wsm_cons".to_string()])
    );
}

#[test]
fn primitive_slice_uses_only_ratified_runtime_imports() {
    let program = vec![
        sid_call(
            sens::sid!(00000101),
            vec![Ir::Quote(Quoted::List(vec![Quoted::Int(1)]))],
        ),
        sid_call(
            sens::sid!(00000110),
            vec![Ir::Quote(Quoted::List(vec![Quoted::Int(1)]))],
        ),
        sid_call(sens::sid!(00000011), vec![Ir::Int(1), Ir::Int(1)]),
        sid_call(sens::sid!(00000010), vec![Ir::Int(1)]),
    ];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .unwrap();
    assert_eq!(
        assemble_and_undefined_symbols(&assembly, "primitives"),
        BTreeSet::from([
            "wsm_atom".to_string(),
            "wsm_car".to_string(),
            "wsm_cdr".to_string(),
            "wsm_cons".to_string(),
            "wsm_eq".to_string(),
        ])
    );
}

#[test]
fn symbols_are_image_local_and_ordered_independently_of_traversal() {
    let assembly = X86FreestandingBackend::new()
        .compile_program(&[
            Ir::Quote(Quoted::Sym {
                uppercased: "Z".to_string(),
                original: "Z".to_string(),
            }),
            Ir::Quote(Quoted::Sym {
                uppercased: "A".to_string(),
                original: "A".to_string(),
            }),
        ])
        .unwrap();
    let a = wsm_os_target::encode_symbol(1).unwrap();
    let z = wsm_os_target::encode_symbol(2).unwrap();
    assert!(assembly.contains(&format!("movabsq ${a}, %rax")));
    assert!(assembly.contains(&format!("movabsq ${z}, %rax")));
}

#[test]
fn quoted_strings_are_rejected_instead_of_being_collapsed_into_symbols() {
    let error = X86FreestandingBackend::new()
        .compile_program(&[Ir::Quote(Quoted::Str("notes/today".to_string()))])
        .expect_err("target ABI has no string representation");
    assert_eq!(
        error,
        CompileError::UnsupportedVariant("quoted string (target ABI has no string representation)")
    );
}

#[test]
fn unary_closure_value_is_materialized_in_the_runtime_arena() {
    let assembly = X86FreestandingBackend::new()
        .compile_program(&[Ir::Lambda {
            params: Params::Fixed(vec!["x".to_string()]),
            body: Box::new(Ir::Var("x".to_string())),
        }])
        .expect("bounded unary closure should be materialized");
    assert!(assembly.contains("call wsm_closure_new"));
    assert!(assembly.contains(".Lclosure_1:"));
}

#[test]
fn escaping_captured_closure_source_reaches_x86_admission() {
    let expressions = parser::parse(
        "(((lambda (x) (lambda (y) (cons x (cons y (quote ()))))) (quote A)) (quote B))",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("escaping captured closure should reach the bounded target slice");
    assert!(assembly.contains("call wsm_closure_new"));
    assert!(assembly.contains("call wsm_closure_environment"));
    assert!(assembly.contains("call wsm_closure_definition"));
    assert!(assembly.contains("call .Lclosure_"));
}

#[test]
fn pci_config_calls_are_explicit_target_abi_imports() {
    let expressions =
        parser::parse("((lambda (pci) (pci-config-read16 pci 0 5 0 0)) (pci-config-capability))")
            .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("bounded PCI capability calls should reach the x86 target profile");
    assert!(assembly.contains("call wsm_pci_config_capability"));
    assert!(assembly.contains("call wsm_pci_config_read16"));
    assert_eq!(
        assemble_and_undefined_symbols(&assembly, "pci-config-capability"),
        BTreeSet::from([
            "wsm_pci_config_capability".to_string(),
            "wsm_pci_config_read16".to_string(),
        ])
    );
}

#[test]
fn pci_config_read_composes_with_a_bounded_self_tail_call_retry_loop() {
    // CML-X86-CAPABILITY-CALL-IN-BOUNDED-TAIL-LOOP: the concrete shape a
    // real "wait for device status register bit" driver protocol needs --
    // a capability read inside the tail loop's own Cond test (the ready
    // check), with a separate countdown branch for timeout. Must go through
    // lower_program_with_tail_calls, the same entry point
    // wsm-os/crates/m4-generator actually uses for real fixtures --
    // lower_program alone does not preserve the TailSelfCall shape.
    let expressions = parser::parse(
        "(def wait-ready
           (lambda (pci tries)
             (cond ((eq (pci-config-read16 pci 0 5 0 0) 1) (quote ok))
                   ((eq tries 0) (quote timeout))
                   (t (wait-ready pci (- tries 1))))))
         (wait-ready (pci-config-capability) 3)",
    )
    .unwrap();
    let program = lower::lower_program_with_tail_calls(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect(
            "a capability read inside a bounded tail-loop's own Cond test should compile -- \
             it already does, through the tail-call-aware lowering entry point; no prior test \
             exercised this combination",
        );
    assert!(assembly.contains("call wsm_pci_config_capability"));
    assert!(assembly.contains("call wsm_pci_config_read16"));
    assert!(
        assembly.contains("jmp .Ltcloop_"),
        "must be a real jmp loop, not a call chain"
    );
    assert_eq!(
        assemble_and_undefined_symbols(&assembly, "wait-ready-retry-loop"),
        BTreeSet::from([
            "wsm_pci_config_capability".to_string(),
            "wsm_pci_config_read16".to_string(),
            "wsm_eq".to_string(),
            // Checked subtraction's overflow path, same as
            // checked_add_and_sub_produce_inline_arithmetic below.
            "wsm_fail".to_string(),
        ])
    );
}

#[test]
fn pci_config_call_arity_is_fail_closed() {
    let expressions = parser::parse("(pci-config-read16 0 5 0 0)").unwrap();
    let error = lower::lower_program(&expressions)
        .expect_err("target-ABI arity must fail closed before backend emission");
    assert_eq!(error.kind, lower::LowerErrorKind::Arity);
    assert_eq!(
        error.detail,
        "pci-config-read16 expects exactly 5 argument(s)"
    );
}

#[test]
fn identity_lambda_application_emits_a_real_machine_call() {
    let program = vec![Ir::App {
        func: Box::new(Ir::Lambda {
            params: Params::Fixed(vec!["x".to_string()]),
            body: Box::new(Ir::Var("x".to_string())),
        }),
        args: vec![Ir::Int(7)],
    }];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("identity lambda is the first admitted application");
    let encoded = wsm_os_target::encode_fixnum(7).unwrap();
    assert!(assembly.contains(&format!("movabsq ${encoded}, %rax")));
    assert!(assembly.contains("call .Llambda_"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("movq 0(%rsp), %rax"));
}

#[test]
fn identity_lambda_source_reaches_x86_admission() {
    let expressions = parser::parse("((lambda (x) x) 7)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("source identity lambda should reach the admitted slice");
    let encoded = wsm_os_target::encode_fixnum(7).unwrap();
    assert!(assembly.contains(&format!("movabsq ${encoded}, %rax")));
    assert!(assembly.contains("call .Llambda_"));
}

#[test]
fn single_argument_lambda_body_uses_a_real_lexical_frame() {
    let expressions = parser::parse("((lambda (x) (cons x (quote ()))) (quote A))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("one-argument lambda body should use the bounded lexical frame");
    assert!(assembly.contains("call .Llambda_"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("call wsm_cons"));
}

#[test]
fn nested_lambda_copies_a_captured_outer_binding() {
    let expressions = parser::parse(
        "((lambda (x) ((lambda (y) (cons x (cons y (quote ())))) (quote B))) (quote A))",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("nested lambda should closure-convert the bounded outer binding");
    assert_eq!(assembly.matches("call .Llambda_").count(), 2);
    assert!(assembly.contains("movq %rsp, %r10"));
    assert!(assembly.contains("movq 0(%r10), %rax"));
}

#[test]
fn nullary_lambda_application_evaluates_body() {
    let expressions = parser::parse("((lambda () 42))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("nullary lambda application should compile");
    assert!(assembly.contains("call .Llambda_"));
    let encoded = wsm_os_target::encode_fixnum(42).unwrap();
    assert!(assembly.contains(&format!("movabsq ${encoded}, %rax")));
}

#[test]
fn multi_argument_lambda_application_passes_registers() {
    let expressions = parser::parse("((lambda (x y) (+ x y)) 10 20)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("binary lambda application should compile");
    assert!(assembly.contains("call .Llambda_"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("movq %rdx, 8(%rsp)"));
}

#[test]
fn ternary_lambda_application_with_captures() {
    let expressions =
        parser::parse("((lambda (base) ((lambda (a b c) (+ base (+ a (+ b c)))) 1 2 3)) 100)")
            .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("ternary lambda with capture should compile");
    assert_eq!(assembly.matches("call .Llambda_").count(), 2);
    assert!(assembly.contains("movq %rsp, %r10"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("movq %rdx, 8(%rsp)"));
    assert!(assembly.contains("movq %rcx, 16(%rsp)"));
}

#[test]
fn variadic_lambda_application_packs_cons_list() {
    let expressions = parser::parse("((lambda (a b . rest) rest) 1 2 3 4 5)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("variadic lambda application should compile");
    assert!(assembly.contains("call .Llambda_"));
    assert!(assembly.contains("call wsm_cons"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("movq %rdx, 8(%rsp)"));
    assert!(assembly.contains("movq %rcx, 16(%rsp)"));
}

#[test]
fn all_rest_lambda_application_packs_cons_list() {
    let expressions = parser::parse("((lambda args args) 1 2 3)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("all-rest lambda application should compile");
    assert!(assembly.contains("call .Llambda_"));
    assert!(assembly.contains("call wsm_cons"));
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
}

#[test]
fn variadic_lambda_under_arity_is_rejected() {
    let expressions = parser::parse("((lambda (a b . rest) a) 1)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let error = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect_err("under-arity variadic lambda application must fail");
    assert_eq!(
        error,
        CompileError::InvalidArity {
            operation: "variadic lambda",
            expected: 2,
            actual: 1,
        }
    );
}

#[test]
fn unsupported_ir_and_bad_arity_fail_before_output_exists() {
    let backend = X86FreestandingBackend::new();
    assert_eq!(
        backend.compile_program(&[Ir::Var("X".to_string())]),
        Err(CompileError::UnsupportedVariant("Var (unbound)"))
    );
    assert_eq!(
        backend.compile_program(&[sid_call(sens::sid!(00000101), vec![])]),
        Err(CompileError::InvalidArity {
            operation: "SID8",
            expected: 1,
            actual: 0,
        })
    );
    let result =
        backend.compile_program(&[sid_call(sens::sid!(00100010), vec![Ir::Int(1), Ir::Int(1)])]);
    assert!(result.is_ok());
}

#[test]
fn checked_add_and_sub_produce_inline_arithmetic() {
    let backend = X86FreestandingBackend::new();

    // Simple add: 1 + 2 = 3 — assembly must not call any runtime function.
    let add_asm = backend
        .compile_program(&[sid_call(sens::sid!(00001100), vec![Ir::Int(1), Ir::Int(2)])])
        .unwrap();
    assert!(add_asm.contains("sarq $3,"), "add must decode fixnum");
    assert!(add_asm.contains("addq"), "add must use addq");
    assert!(add_asm.contains("wsm_fail"), "add must guard overflow path");
    assert!(!add_asm.contains("call wsm_add"), "no runtime wsm_add call");

    // Simple sub: 5 - 3 = 2 — assembly must not call any runtime function.
    let sub_asm = backend
        .compile_program(&[sid_call(sens::sid!(00001101), vec![Ir::Int(5), Ir::Int(3)])])
        .unwrap();
    assert!(sub_asm.contains("subq"), "sub must use subq");
    assert!(sub_asm.contains("wsm_fail"), "sub must guard overflow path");
    assert!(!sub_asm.contains("call wsm_sub"), "no runtime wsm_sub call");

    // Boundary: FIXNUM_MAX must assemble OK, FIXNUM_MAX+1 must be rejected at preflight.
    assert!(
        backend
            .compile_program(&[Ir::Int(wsm_os_target::FIXNUM_MAX)])
            .is_ok()
    );
    assert_eq!(
        backend.compile_program(&[Ir::Int(wsm_os_target::FIXNUM_MAX + 1)]),
        Err(CompileError::FixnumOutOfRange(
            wsm_os_target::FIXNUM_MAX + 1
        ))
    );

    // Overflow: the assembly for FIXNUM_MAX + 1 would overflow — but that's a
    // *runtime* overflow, not a preflight error, since both inputs are in range.
    let overflow_asm = backend
        .compile_program(&[sid_call(
            sens::sid!(00001100),
            vec![Ir::Int(wsm_os_target::FIXNUM_MAX), Ir::Int(1)],
        )])
        .unwrap();
    // Must assemble correctly — the overflow is caught at runtime by wsm_fail.
    let symbols = assemble_and_undefined_symbols(&overflow_asm, "add-overflow");
    assert!(
        symbols.contains("wsm_fail"),
        "overflow path imports wsm_fail"
    );
}

#[test]
fn fixnum_range_is_owned_by_the_target_contract() {
    let backend = X86FreestandingBackend::new();
    assert!(
        backend
            .compile_program(&[Ir::Int(wsm_os_target::FIXNUM_MIN)])
            .is_ok()
    );
    assert!(
        backend
            .compile_program(&[Ir::Int(wsm_os_target::FIXNUM_MAX)])
            .is_ok()
    );
    assert_eq!(
        backend.compile_program(&[Ir::Int(wsm_os_target::FIXNUM_MAX + 1)]),
        Err(CompileError::FixnumOutOfRange(
            wsm_os_target::FIXNUM_MAX + 1
        ))
    );
}

#[test]
fn cond_branching_evaluates_only_truthy_branch() {
    let program = vec![Ir::Cond {
        branches: vec![(Ir::Nil, Ir::Int(1)), (Ir::True, Ir::Int(42))],
    }];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .unwrap();
    assert!(assembly.contains("cmpq %rcx, %rax"));
    assert!(assembly.contains("je .Lcond_branch_"));
}

#[test]
fn explicit_self_tail_call_loop_lowers_without_calls() {
    let source =
        "(def loop (lambda (n) (cond ((eq n 0) (quote done)) (t (loop (- n 1)))))) (loop 5)";
    let expressions = parser::parse(source).unwrap();
    let ir = lower::lower_program_with_tail_calls(&expressions).unwrap();
    let backend = X86FreestandingBackend::new();
    let assembly = backend.compile_program(&ir).unwrap();

    // Assembles without unrecognized symbols.
    let _ = assemble_and_undefined_symbols(&assembly, "tail_call_loop");

    // Assert loop structure: jump to loop rather than call to self.
    assert!(assembly.contains("jmp .Ltcloop_"));
    // It shouldn't contain a recursive call to the function.
    // The only runtime calls should be for 'eq', 'wsm_fail' (for arithmetic overflow).
    let calls: Vec<&str> = assembly.lines().filter(|l| l.contains("call ")).collect();
    // Only wsm_eq and wsm_fail are expected. Add/Sub are inline. loop is inline (jmp).
    assert!(
        calls
            .iter()
            .all(|l| l.contains("wsm_eq") || l.contains("wsm_fail"))
    );
}

#[test]
fn literal_true_emits_the_canonical_symbol_word_not_the_manufactured_tag_true_immediate() {
    // Regression for WSM-OS-TARGET-TAG-TRUE-MANUFACTURED-PRIMITIVE
    // (ecosystem/plans/tasks.my, 2026-09-04): before this fix, `Ir::True`
    // compiled to `emit_immediate(wsm_os_target::TRUE)` -- the raw
    // manufactured Tag::True immediate wsm-os-runtime's own eq/atom
    // stopped producing back on 2026-09-02 (see wsm-os-runtime::CANONICAL_T's
    // doc comment). That left a real inconsistency reachable from compiled
    // WSM programs: a literal `t` in source and a runtime-computed `t`
    // (via (atom ...) or (eq ...)) would carry different Word bit patterns
    // -- not `eq` to each other despite both meaning canonical true.
    //
    // wsm_os_target::TRUE and the canonical symbol encoding are gnu-as
    // constant expressions, not runtime values, so this checks the emitted
    // immediate directly rather than requiring execution: the assembly
    // must contain the SAME word wsm-os-runtime::CANONICAL_T computes
    // (encode_symbol(SYMBOL_ID_MAX)), and must NOT contain the old raw
    // TRUE immediate.
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("SYMBOL_ID_MAX must encode as a valid symbol word");
    assert_ne!(
        canonical_t,
        wsm_os_target::TRUE,
        "test assumption broken: canonical t and the old manufactured TRUE \
         immediate must differ for this regression test to mean anything"
    );

    let program = vec![Ir::True];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .unwrap();
    let _ = assemble_and_undefined_symbols(&assembly, "literal_true");

    assert!(
        assembly.contains(&format!("movabsq ${canonical_t}, %rax")),
        "expected the canonical symbol word {canonical_t} to be emitted for literal t:\n{assembly}"
    );
    assert!(
        !assembly.contains(&format!("movabsq ${}, %rax", wsm_os_target::TRUE)),
        "the old manufactured TAG_TRUE immediate {} must no longer be emitted:\n{assembly}",
        wsm_os_target::TRUE
    );
}

// Note: The actual run test for CML-X86-DEF-BOUNDED-SELF-TAIL-RECURSIVE-FUNCTION
// is implemented in wsm-my-lisp/harness/src/countdown-100k.rs which uses
// global_asm! to include CML-generated assembly and calls wsm_entry from Rust.
// That harness proves: tail-call jump instead of recursive call, constant stack
// frame across 100,000 iterations, and result matches my-lisp oracle ("done").
//
// This test verifies the CML compilation path produces the correct assembly
// structure for a self-tail-recursive Def.
#[test]
fn self_tail_recursive_def_compiles_with_correct_structure() {
    // CML-X86-DEF-BOUNDED-SELF-TAIL-RECURSIVE-FUNCTION: admit a single
    // self-tail-recursive named function with no free variables.
    let expressions = parser::parse(
        "(def countdown (lambda (n)
              (cond ((eq n 0) (quote done))
                    (t (countdown (- n 1))))))
         (countdown 5)",
    )
    .unwrap();
    let program = lower::lower_program_with_tail_calls(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("self-tail-recursive def should compile");

    // Verify assembly structure matches the hand-written entry-countdown-5.s
    // which the wsm-my-lisp harness runs successfully (proving correct execution).
    assert!(
        assembly.contains(".Ltcloop_"),
        "must contain tail-call loop label"
    );
    assert!(
        assembly.contains("jmp .Ltcloop_"),
        "must contain tail-call jmp (not recursive call)"
    );
    assert!(
        assembly.contains("call wsm_eq"),
        "must call wsm_eq for equality check"
    );
    assert!(
        assembly.contains("call wsm_fail"),
        "must have overflow path to wsm_fail"
    );

    // Assemble to verify no syntax errors
    let _ = assemble_and_undefined_symbols(&assembly, "countdown-def");
}

#[test]
fn out_of_line_named_self_tail_recursion_reuses_its_native_frame() {
    // This deliberately has two top-level definitions, so it takes the
    // ordinary out-of-line named-definition emitter rather than the compact
    // single-def `compile_tail_call_program` special case.  `countdown` must
    // enter through `.Lfn_0` once, then tail-jump to `.Ltcloop_0` below the
    // frame prologue on every recursive step.
    let expressions = parser::parse(
        "(def countdown (lambda (n)
              (cond ((eq n 0) t)
                    (t (countdown (- n 1))))))
         (def identity (lambda (x) x))
         (countdown 5)",
    )
    .unwrap();
    let program = lower::lower_program_with_tail_calls(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("out-of-line named tail recursion should compile");

    let entry = assembly
        .find(".Lfn_0:")
        .expect("named call entry must exist");
    let frame = assembly[entry..]
        .find("    subq $")
        .map(|offset| entry + offset)
        .expect("named call entry must allocate its frame");
    let loop_entry = assembly.find(".Ltcloop_0:").expect("tail loop must exist");
    assert!(
        entry < frame && frame < loop_entry,
        "tail loop must be below the one-time native frame prologue:\n{assembly}"
    );
    assert!(assembly.contains("    call .Lfn_0"));
    assert!(assembly.contains("    jmp .Ltcloop_0"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-out-of-line-tail-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("the target must encode its canonical t symbol");
    let nil = wsm_os_target::NIL;
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\nint main(void) {{ return wsm_entry(0) == {canonical_t}ULL ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "linking out-of-line tail witness failed: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "countdown must return canonical t without corrupting its return stack; stdout={} stderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn ordinary_named_def_runs_out_of_line_and_returns_its_value() {
    // First vertical slice of CML-CONSTITUTION-GENERAL-APPLICATION-DEFS:
    // the definition must not execute by fall-through from wsm_entry.
    let expressions =
        parser::parse("(def increment (lambda (x) (+ x 1)))\n         (increment 41)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a fixed-arity ordinary named definition should compile");

    let entry_ret = assembly.find("wsm_entry:").and_then(|start| {
        assembly[start..]
            .find("    ret")
            .map(|offset| start + offset)
    });
    let function = assembly.find("\n.Ltcloop_");
    assert!(
        entry_ret.is_some_and(|entry_ret| function.is_some_and(|function| function > entry_ret)),
        "named function must be emitted after wsm_entry returns:\n{assembly}"
    );
    assert!(assembly.contains("call .Lfn_0"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-named-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) { (void)ctx; (void)code; (void)a; (void)b; abort(); }\nint main(void) { return wsm_entry(0) == 339 ? 0 : 1; }\n",
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "linking named-def runtime witness failed: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (increment 41) must return fixnum 42"
    );
}

#[test]
fn ordinary_self_recursion_uses_real_calls_and_returns_its_value() {
    // This is intentionally not a tail call: `down` must return before the
    // enclosing addition can finish, so every recursive step has a frame.
    let expressions = parser::parse(
        "(def down (lambda (n)\n             (cond ((eq n 0) 0)\n                   (t (+ 1 (down (- n 1)))))))\n         (down 4)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("ordinary self recursion should compile");

    assert_eq!(
        assembly.matches("call .Lfn_0").count(),
        2,
        "one entry call plus one recursive call must be emitted:\n{assembly}"
    );

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-ordinary-recursion-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("the target must encode its canonical t symbol");
    let nil = wsm_os_target::NIL;
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\nint main(void) {{ uint64_t result = wsm_entry(0); printf(\"%llu\\n\", (unsigned long long)result); return result == 35 ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "linking ordinary-recursion runtime witness failed: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (down 4) must return fixnum 4; got stdout={} stderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn forward_named_definition_is_admitted_before_its_source_definition() {
    let expressions =
        parser::parse("(increment 41)\n         (def increment (lambda (x) (+ x 1)))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a forward fixed-arity named definition should compile");
    assert!(assembly.contains("call .Lfn_0"));
    assert!(assembly.contains("\n.Ltcloop_0:"));
    let _ = assemble_and_undefined_symbols(&assembly, "forward-named-def");
}

#[test]
fn mutual_recursion_runs_through_two_out_of_line_named_definitions() {
    let expressions = parser::parse(
        "(def even (lambda (n) (cond ((eq n 0) 1) (t (odd (- n 1))))))\n         (def odd (lambda (n) (cond ((eq n 0) 0) (t (even (- n 1))))))\n         (even 4)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("mutual fixed-arity recursion should compile");
    assert!(assembly.contains("\n.Ltcloop_0:"));
    assert!(assembly.contains("\n.Ltcloop_1:"));
    assert!(assembly.contains("call .Lfn_0"));
    assert!(assembly.contains("call .Lfn_1"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-mutual-recursion-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("the target must encode its canonical t symbol");
    let nil = wsm_os_target::NIL;
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\nint main(void) {{ return wsm_entry(0) == 11 ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "mutual-recursion witness must link"
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (even 4) must return fixnum 1"
    );
}

#[test]
fn two_argument_named_definition_uses_the_target_argument_registers() {
    let expressions =
        parser::parse("(def add2 (lambda (a b) (+ a b)))\n         (add2 19 23)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a two-argument named definition should compile");
    assert!(assembly.contains("movq %rsi, 0(%rsp)"));
    assert!(assembly.contains("movq %rdx, 8(%rsp)"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-two-arg-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) { (void)ctx; (void)code; (void)a; (void)b; abort(); }\nint main(void) { return wsm_entry(0) == 339 ? 0 : 1; }\n",
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(linked.status.success(), "two-argument witness must link");
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (add2 19 23) must return fixnum 42"
    );
}

#[test]
fn four_function_named_cluster_calls_by_static_name() {
    // Proves the mutual-recursion mechanism already covered by
    // mutual_recursion_runs_through_two_out_of_line_named_definitions
    // generalizes past a pair: a 4-function cluster where each stage calls
    // the next purely by static top-level name (self.functions is a real
    // BTreeMap<String, usize>, not a hardcoded pair). This is the same
    // "case 1" shape wsm-my-lisp's meta-eval.my chain (my-eval-cond ->
    // my-eval -> my-eval-body -> my-apply) actually uses end to end --
    // every branch resolves to a statically named call, never a generic
    // indirect apply of a dynamically computed machine value.
    let expressions = parser::parse(
        "(def stage-a (lambda (n) (cond ((eq n 0) 100) (t (stage-b (- n 1))))))\n         (def stage-b (lambda (n) (cond ((eq n 0) 200) (t (stage-c (- n 1))))))\n         (def stage-c (lambda (n) (cond ((eq n 0) 300) (t (stage-d (- n 1))))))\n         (def stage-d (lambda (n) (cond ((eq n 0) 400) (t (stage-a (- n 1))))))\n         (stage-a 10)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a 4-function named-call cluster should compile");
    assert!(assembly.contains("call .Lfn_0"));
    assert!(assembly.contains("call .Lfn_1"));
    assert!(assembly.contains("call .Lfn_2"));
    assert!(assembly.contains("call .Lfn_3"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-four-function-cluster-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("the target must encode its canonical t symbol");
    let nil = wsm_os_target::NIL;
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\nint main(void) {{ return wsm_entry(0) == 2403 ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "four-function-cluster witness must link"
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (stage-a 10) must cycle a->b->c->d->a->b->c->d->a->b->c and return fixnum 300"
    );
}

#[test]
fn top_level_data_only_def_is_evaluated_once_and_reread() {
    // cml#8: `(def my-constant 41)` -- a top-level def whose value is not a
    // lambda at all -- used to be unconditionally rejected
    // ("def (non-fixed-arity lambda)", a misleading message since this
    // isn't a lambda of any arity). Fixed by giving it the same evaluate-
    // once-into-a-slot shape PR #7's closure descriptors already use: the
    // value is computed once at wsm_entry startup into a dedicated
    // .Ldata_word_N slot, and every Var read of the name reloads that slot.
    let expressions = parser::parse(
        "(def my-constant 41)\n         (def f (lambda (x) (+ x my-constant)))\n         (f 1)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a top-level data-only def should compile");
    assert!(assembly.contains(".Ldata_word_"));
    assert!(assembly.contains("movabsq $331, %rax")); // 41 * 8 + 3, encoded once

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base =
        std::env::temp_dir().join(format!("cml-data-only-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) { (void)ctx; (void)code; (void)a; (void)b; abort(); }\nint main(void) { return wsm_entry(0) == 339 ? 0 : 1; }\n",
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(linked.status.success(), "data-only-def witness must link");
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (f 1) reading my-constant must return fixnum 42"
    );
}

#[test]
fn named_definition_uses_a_lexical_let_binding() {
    let expressions = parser::parse(
        "(def twice-plus-two (lambda (x)\n           (let ((once (+ x 1))) (+ once 1))))\n         (twice-plus-two 40)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("let inside a named definition should compile");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-let-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) { (void)ctx; (void)code; (void)a; (void)b; abort(); }\nint main(void) { return wsm_entry(0) == 339 ? 0 : 1; }\n",
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(linked.status.success(), "lexical-let witness must link");
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled lexical let program must return fixnum 42"
    );
}

#[test]
fn named_definition_allocates_a_list_through_the_asm_nucleus() {
    let expressions =
        parser::parse("(def singleton (lambda (x) (cons x (quote ()))))\n         (singleton 42)")
            .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("named list constructor should compile");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-list-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\nextern uint64_t wsm_entry(void *);\nextern uint64_t wsm_car(void *, uint64_t);\nint main(void) { uint64_t pair = wsm_entry(0); return wsm_car(0, pair) == 339 ? 0 : 1; }\n",
    )
    .unwrap();
    let nucleus_path = cml::x86_freestanding::resolve_nucleus_asm_path()
        .expect("resolve nucleus.s for freestanding list witness");
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg(&nucleus_path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "asm-nucleus list witness must link"
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "singleton must preserve its car through asm nucleus"
    );
}

#[test]
fn standalone_cond_true_false_branch_selection_witness() {
    // Requested by wsm-my-lisp for their Stage2 my-eval-cond parity work
    // (wsm-my-lisp#6/#15). IMPORTANT SCOPE NOTE, agreed with wsm-my-lisp:
    // this is a hand-written, STANDALONE fixture for the shape
    // `(cond (() (quote wrong)) (t (quote right)))` -- it is NOT compiled
    // from a call into the real my-lisp lib/meta-eval.my evaluator (my-eval
    // / my-eval-cond / my-apply). That whole real call graph currently
    // fails to compile through this backend with "unsupported IR in
    // x86_64-freestanding backend: application", because my-apply /
    // my-eval-application-result dispatch through a first-class function
    // *value* passed at runtime (via result-tuples), which this backend's
    // preflight does not admit yet -- only fixed-arity named calls and
    // self-tail recursion are. That gap is real, larger, separate work
    // (general first-class application support), not something this test
    // resolves. Treat this witness as "related, not confirmed" evidence
    // for the Cond half of my-eval-cond's shape, per wsm-my-lisp's own
    // compiler-oracle-corpus-parity labeling convention -- not a closure
    // of the Stage2 my-eval-cond gate itself.
    let expressions = parser::parse("(cond (() (quote wrong)) (t (quote right)))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("a two-branch literal cond should compile");

    let right_word = wsm_os_target::encode_symbol(1).expect("first interned symbol encodes");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-standalone-cond-witness-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, &assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\nextern uint64_t wsm_entry(void *);\nint main(void) {{ return wsm_entry(0) == {right_word}ULL ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "standalone cond witness must link: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (cond (() (quote wrong)) (t (quote right))) must select \
         the `t` branch and return the `right` symbol, not `wrong`"
    );
}

#[test]
fn compiler_corpus_quote_radio_returns_the_interned_symbol() {
    // tests/fixtures/conformance.my (my-lisp, compiler-corpus tag):
    // (expr . "(quote radio)") (expected . "radio"). No primitive call
    // involved -- a bare quoted symbol is a real cml frontend fixture this
    // backend already admits end to end, real parse+lower+compile+link+run.
    let expressions = parser::parse("(quote radio)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .unwrap();
    let radio_word = wsm_os_target::encode_symbol(1).unwrap();

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-corpus-quote-radio-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, &assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\nextern uint64_t wsm_entry(void *);\nint main(void) {{ return wsm_entry(0) == {radio_word}ULL ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(linked.status.success(), "quote-radio witness must link");
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(run.status.success(), "(quote radio) must return `radio`");
}

#[test]
fn compiler_corpus_eq_on_matching_and_differing_quoted_symbols() {
    // conformance.my compiler-corpus fixtures:
    // (eq (quote radio) (quote radio)) => t
    // (eq (quote radio) (quote antenna)) => ()
    // wsm_eq is real word-equality (same convention this file's other eq
    // witnesses already use, e.g. quoted_symbols_differing_only_by_case_are_
    // not_eq) -- not a manufactured truth value, so this is genuine
    // end-to-end evidence for both fixtures, real parse+lower+compile+link+
    // run, not just an assembly-shape check.
    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX).unwrap();
    let nil = wsm_os_target::NIL;
    let eq_harness = format!(
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\n"
    );

    for (source_expr, expect_true, label) in [
        ("(eq (quote radio) (quote radio))", true, "matching"),
        ("(eq (quote radio) (quote antenna))", false, "differing"),
    ] {
        let expressions = parser::parse(source_expr).unwrap();
        let program = lower::lower_program(&expressions).unwrap();
        let assembly = X86FreestandingBackend::new()
            .compile_program(&program)
            .unwrap();

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!(
            "cml-corpus-eq-{label}-{}-{nonce}",
            std::process::id()
        ));
        let source = base.with_extension("s");
        let harness = base.with_extension("c");
        let executable = base.with_extension("bin");
        fs::write(&source, &assembly).unwrap();
        let expected_word = if expect_true { canonical_t } else { nil };
        fs::write(
            &harness,
            format!(
                "{eq_harness}int main(void) {{ return wsm_entry(0) == {expected_word}ULL ? 0 : 1; }}\n"
            ),
        )
        .unwrap();
        let linked = Command::new("cc")
            .arg(&harness)
            .arg(&source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(
            linked.status.success(),
            "{label} eq-radio witness must link: {}",
            String::from_utf8_lossy(&linked.stderr)
        );
        let run = Command::new(&executable).output().unwrap();
        let _ = fs::remove_file(source);
        let _ = fs::remove_file(harness);
        let _ = fs::remove_file(executable);
        assert!(
            run.status.success(),
            "{source_expr} must return {}",
            if expect_true { "t" } else { "()" }
        );
    }
}

#[test]
fn quoted_symbols_differing_only_by_case_are_not_eq() {
    // cml#13: before this fix, lower.rs's lower_quoted uppercased every
    // quoted symbol's text before it ever reached a backend, so `radio` and
    // `RADIO` collided into the single string "RADIO" -- (eq (quote radio)
    // (quote RADIO)) compiled to comparing a word against itself and always
    // returned t. my-lisp's own reader/eval treats quoted symbols as
    // ordinary case-sensitive data (verified directly against the oracle:
    // symbol identity is exact-string, not case-folded), so cml's x86
    // backend must preserve that: `radio` and `RADIO` are two distinct
    // image-local symbols, and comparing them via the real `eq` primitive
    // must yield NIL, not the manufactured `t`.
    //
    // This is deliberately an executable, real compile+link+run witness
    // (not only an assembly-shape assertion), because the bug was in
    // *value* identity, observable only by actually running the eq
    // primitive against the compiled words -- matching cml#13's own
    // acceptance criterion.
    let expressions = parser::parse("(eq (quote radio) (quote RADIO))").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("eq over two case-distinct quoted symbols should compile");

    let canonical_t = wsm_os_target::encode_symbol(wsm_os_target::SYMBOL_ID_MAX)
        .expect("the target must encode its canonical t symbol");
    let nil = wsm_os_target::NIL;

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-symbol-case-identity-{}-{nonce}",
        std::process::id()
    ));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        format!(
            "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nuint64_t wsm_eq(void *ctx, uint64_t a, uint64_t b) {{ (void)ctx; return a == b ? {canonical_t}ULL : {nil}ULL; }}\nvoid wsm_fail(void *ctx, unsigned code, uint64_t a, uint64_t b) {{ (void)ctx; (void)code; (void)a; (void)b; abort(); }}\nint main(void) {{ return wsm_entry(0) == {nil}ULL ? 0 : 1; }}\n"
        ),
    )
    .unwrap();
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "symbol-case-identity witness must link: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "compiled (eq (quote radio) (quote RADIO)) must return NIL: \
         `radio` and `RADIO` are distinct quoted-symbol data, not the same \
         identifier merged by case-folding"
    );
}

#[test]
fn named_all_rest_def_list_assembles_and_runs() {
    let expressions =
        parser::parse("(def list (lambda args args))\n         (list 1 2 3)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("named list def should compile");

    assert!(assembly.contains("call wsm_cons"));
    assert!(assembly.contains(".Lfn_"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-allrest-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, &assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nextern uint64_t wsm_car(void *, uint64_t);\nextern uint64_t wsm_cdr(void *, uint64_t);\nint main(void) {\n    uint64_t l = wsm_entry(0);\n    if (wsm_car(0, l) != 11) return 1;\n    l = wsm_cdr(0, l);\n    if (wsm_car(0, l) != 19) return 2;\n    l = wsm_cdr(0, l);\n    if (wsm_car(0, l) != 27) return 3;\n    l = wsm_cdr(0, l);\n    if (l != 1) return 4;\n    return 0;\n}\n",
    )
    .unwrap();
    let nucleus_path = cml::x86_freestanding::resolve_nucleus_asm_path()
        .expect("resolve nucleus.s for freestanding list witness");
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg(&nucleus_path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "asm-nucleus list witness must link: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(
        run.status.success(),
        "named list definition must construct (1 2 3)"
    );
}

#[test]
fn named_all_rest_def_empty_call_returns_nil() {
    let expressions = parser::parse("(def list (lambda args args))\n         (list)").unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("named empty list call should compile");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base =
        std::env::temp_dir().join(format!("cml-allrest-empty-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, &assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nint main(void) { return wsm_entry(0) == 1 ? 0 : 1; }\n",
    )
    .unwrap();
    let nucleus_path = cml::x86_freestanding::resolve_nucleus_asm_path()
        .expect("resolve nucleus.s for freestanding list witness");
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg(&nucleus_path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "cc must succeed: {}",
        String::from_utf8_lossy(&linked.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(run.status.success(), "named (list) must return NIL");
}

#[test]
fn named_variadic_def_with_fixed_and_rest_params() {
    let expressions = parser::parse(
        "(def pick-rest (lambda (a b . rest) rest))\n         (pick-rest 10 20 30 40)",
    )
    .unwrap();
    let program = lower::lower_program(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("named variadic def should compile");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base =
        std::env::temp_dir().join(format!("cml-variadic-def-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nextern uint64_t wsm_car(void *, uint64_t);\nextern uint64_t wsm_cdr(void *, uint64_t);\nint main(void) {\n    uint64_t rest = wsm_entry(0);\n    if (wsm_car(0, rest) != ((30 << 3) | 3)) return 1;\n    rest = wsm_cdr(0, rest);\n    if (wsm_car(0, rest) != ((40 << 3) | 3)) return 2;\n    if (wsm_cdr(0, rest) != 1) return 3;\n    return 0;\n}\n",
    )
    .unwrap();
    let nucleus_path = cml::x86_freestanding::resolve_nucleus_asm_path()
        .expect("resolve nucleus.s for freestanding list witness");
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg(&nucleus_path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(linked.status.success(), "variadic def witness must link");
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(run.status.success(), "pick-rest must return (30 40)");
}

#[test]
fn named_variadic_def_self_tail_recursion_packs_rest() {
    let expressions = parser::parse(
        "(def drop-first (lambda (n . rest)\n           (cond ((eq n 0) rest)\n                 (t (drop-first (- n 1) 99)))))\n         (drop-first 1 42)",
    )
    .unwrap();
    let program = lower::lower_program_with_tail_calls(&expressions).unwrap();
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("variadic self-tail-recursive def should compile");

    assert!(assembly.contains("jmp .Ltcloop_"));

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-variadic-tc-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let harness = base.with_extension("c");
    let executable = base.with_extension("bin");
    fs::write(&source, &assembly).unwrap();
    fs::write(
        &harness,
        "#include <stdint.h>\n#include <stdlib.h>\nextern uint64_t wsm_entry(void *);\nextern uint64_t wsm_car(void *, uint64_t);\nextern uint64_t wsm_cdr(void *, uint64_t);\nint main(void) {\n    uint64_t l = wsm_entry(0);\n    if (wsm_car(0, l) != ((99 << 3) | 3)) return 1;\n    if (wsm_cdr(0, l) != 1) return 2;\n    return 0;\n}\n",
    )
    .unwrap();
    let nucleus_path = cml::x86_freestanding::resolve_nucleus_asm_path()
        .expect("resolve nucleus.s for freestanding list witness");
    let linked = Command::new("cc")
        .arg(&harness)
        .arg(&source)
        .arg(&nucleus_path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        linked.status.success(),
        "variadic tail-call witness must link"
    );
    let run = Command::new(&executable).output().unwrap();
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(harness);
    let _ = fs::remove_file(executable);
    assert!(run.status.success(), "variadic tail-recursion must succeed");
}

#[test]
fn machine_primitive_rdtsc_emits_hardware_instruction_and_runs() {
    // Machine primitive is compiler-owned mechanism: tested directly via Ir::MachinePrim
    let ir = vec![Ir::MachinePrim {
        op: cml::ir::MachineOp::Rdtsc,
        args: vec![],
    }];
    let assembly = X86FreestandingBackend::new().compile_program(&ir).unwrap();
    assert!(
        assembly.contains("rdtsc"),
        "emitted assembly must contain real rdtsc instruction"
    );

    // Also test through definition IR
    let def_ir = vec![
        Ir::Def {
            name: "ticks".to_string(),
            value: Box::new(Ir::MachinePrim {
                op: cml::ir::MachineOp::Rdtsc,
                args: vec![],
            }),
        },
        Ir::Var("ticks".to_string()),
    ];
    let def_assembly = X86FreestandingBackend::new()
        .compile_program(&def_ir)
        .unwrap();
    assert!(
        def_assembly.contains("rdtsc"),
        "def ticks assembly must contain real rdtsc instruction"
    );

    // Authority boundary guard: (rdtsc) is NOT a recognized my-lisp language builtin.
    // Lowering it treats it as an ordinary undefined symbol / function call, not Ir::MachinePrim.
    let expressions = parser::parse("(rdtsc)").unwrap();
    let lowered = lower::lower_program(&expressions).unwrap();
    assert!(
        !matches!(lowered.first(), Some(Ir::MachinePrim { .. })),
        "cml must not invent language-surface primitive for rdtsc without upstream my-lisp authority"
    );
}

#[test]
fn retired_semantic_id_1153_is_not_an_active_language_callable() {
    // Verify that 1153 does not exist in active callable IDs or operations
    assert_eq!(
        cml::canon::callable_semantic_id("RDTSC"),
        None,
        "RDTSC must not exist as an active canonical callable builtin"
    );
    assert_eq!(
        cml::canon::callable_semantic_id("rdtsc"),
        None,
        "rdtsc must not exist as an active canonical callable builtin"
    );
    assert_eq!(
        cml::canon::canonical_builtin_name(sens::sid!(11111111)),
        None,
        "1153 must not map to any canonical builtin name"
    );
    assert!(
        cml::canon::find_operation_by_id(sens::sid!(11111111)).is_none(),
        "semantic ID 1153 is retired and MUST NOT appear in CANON_OPERATIONS_TABLE"
    );
}

```
