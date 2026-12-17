use cml::compiler_mechanism::RichCompilerMechanismRef;
use cml::ir::{Ir, MachineOp, PrimOp, Quoted};
use cml::sens_current_lowering::lower_current_sens_source;
use cml::x86_freestanding::{CompileError, X86FreestandingBackend};
use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn current_mechanism(mechanism: RichCompilerMechanismRef, args: Vec<Ir>) -> Ir {
    Ir::Prim {
        op: PrimOp::CompilerMechanism(mechanism),
        args,
    }
}

fn sym(name: &str) -> Ir {
    Ir::Quote(Quoted::Sym {
        uppercased: name.to_uppercase(),
        original: name.to_string(),
    })
}

fn assemble_and_undefined_symbols(assembly: &str) -> BTreeSet<String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let base =
        std::env::temp_dir().join(format!("cml-current-wsm-os-{}-{nonce}", std::process::id()));
    let source = base.with_extension("s");
    let object = base.with_extension("o");
    fs::write(&source, assembly).expect("write generated assembly");

    let assembled = Command::new("cc")
        .args(["-c", "-x", "assembler"])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .output()
        .expect("assembler must execute");
    assert!(
        assembled.status.success(),
        "assembler failed: {}\n--- generated assembly ---\n{assembly}",
        String::from_utf8_lossy(&assembled.stderr)
    );

    let nm = Command::new("nm")
        .arg("-u")
        .arg(&object)
        .output()
        .expect("nm must execute");
    assert!(nm.status.success(), "nm failed");

    let _ = fs::remove_file(source);
    let _ = fs::remove_file(object);

    String::from_utf8(nm.stdout)
        .expect("nm output is UTF-8")
        .lines()
        .filter_map(|line| line.split_whitespace().last().map(str::to_string))
        .collect()
}

fn compile_and_run_with_exact_d1_runtime(program: &[Ir], stem: &str) -> std::process::Output {
    let assembly = X86FreestandingBackend::new()
        .compile_program(program)
        .expect("current exact-D1 program must compile");

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "cml-current-d1-{stem}-{}-{nonce}",
        std::process::id()
    ));
    let asm_path = base.with_extension("s");
    let c_path = base.with_extension("c");
    let bin_path = base.with_extension("bin");

    fs::write(&asm_path, &assembly).expect("write generated assembly");
    fs::write(
        &c_path,
        r#"#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define PB0 ((((uint64_t)257) << 3) | 7)
#define PB1 ((((uint64_t)258) << 3) | 7)

extern uint64_t wsm_entry(void *);

uint64_t wsm_atom_predicate_bit(void *ctx, uint64_t value) {
    (void)ctx;
    return ((value & UINT64_C(7)) == 0) ? PB0 : PB1;
}

uint64_t wsm_eq_predicate_bit(void *ctx, uint64_t left, uint64_t right) {
    (void)ctx;
    if ((left & UINT64_C(7)) == 0 || (right & UINT64_C(7)) == 0) abort();
    return left == right ? PB1 : PB0;
}

uint64_t wsm_predicate_bit_bits(void *ctx, uint64_t value) {
    (void)ctx;
    if (value == PB0) return 0;
    if (value == PB1) return 1;
    abort();
}

uint64_t wsm_cons(void *ctx, uint64_t car, uint64_t cdr) {
    (void)ctx;
    (void)car;
    (void)cdr;
    return UINT64_C(0x1000);
}

void wsm_fail(void *ctx, uint32_t code, uint64_t a, uint64_t b) {
    (void)ctx;
    (void)code;
    (void)a;
    (void)b;
    abort();
}

int main(void) {
    printf("%llu\n", (unsigned long long)wsm_entry(0));
    return 0;
}
"#,
    )
    .expect("write exact-D1 runtime harness");

    let compile = Command::new("cc")
        .arg(&asm_path)
        .arg(&c_path)
        .arg("-o")
        .arg(&bin_path)
        .output()
        .expect("cc must execute");
    assert!(
        compile.status.success(),
        "link failed: {}\n--- generated assembly ---\n{assembly}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let output = Command::new(&bin_path)
        .output()
        .expect("exact-D1 witness executable must run");
    let _ = fs::remove_file(asm_path);
    let _ = fs::remove_file(c_path);
    let _ = fs::remove_file(bin_path);
    output
}

fn output_word(output: &std::process::Output) -> u64 {
    assert!(
        output.status.success(),
        "witness failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("witness must print one target word")
}

fn exact_cond(pairs: Vec<(Ir, Ir)>) -> Ir {
    let mut args = Vec::with_capacity(pairs.len() * 2);
    for (test, body) in pairs {
        args.push(test);
        args.push(body);
    }
    Ir::Prim {
        op: PrimOp::CompilerConditionalExactD1(RichCompilerMechanismRef::ConditionalD1),
        args,
    }
}

#[test]
fn verified_structural_current_mechanisms_reach_wsm_runtime_without_sid_adapter() {
    let list = Ir::Quote(Quoted::List(vec![Quoted::Sym {
        uppercased: "A".into(),
        original: "A".into(),
    }]));
    let program = vec![
        current_mechanism(
            RichCompilerMechanismRef::PairConstruct,
            vec![sym("head"), Ir::Nil],
        ),
        current_mechanism(RichCompilerMechanismRef::SelectorHead, vec![list.clone()]),
        current_mechanism(RichCompilerMechanismRef::SelectorTail, vec![list]),
    ];

    let backend = X86FreestandingBackend::new();
    let first = backend
        .compile_program(&program)
        .expect("verified structural current mechanisms must compile");
    let second = backend
        .compile_program(&program)
        .expect("second compile must succeed");

    assert_eq!(first, second, "freestanding assembly must be deterministic");
    assert!(first.contains(".globl wsm_entry"));
    assert!(first.contains("call wsm_cons"));
    assert!(first.contains("call wsm_car"));
    assert!(first.contains("call wsm_cdr"));

    let undefined = assemble_and_undefined_symbols(&first);
    assert_eq!(
        undefined,
        BTreeSet::from([
            "wsm_car".to_string(),
            "wsm_cdr".to_string(),
            "wsm_cons".to_string(),
        ])
    );
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "current mechanism projection escaped the pinned target ABI: {undefined:?}"
    );
}

#[test]
fn exact_d1_current_mechanisms_use_ratified_v11_runtime_without_sid_adapter() {
    let atom = current_mechanism(RichCompilerMechanismRef::AtomPredicateD1, vec![Ir::Int(7)]);
    let eq = current_mechanism(
        RichCompilerMechanismRef::AtomEqualityD1,
        vec![Ir::Int(7), Ir::Int(7)],
    );
    let cond = exact_cond(vec![(atom.clone(), Ir::Int(11)), (eq.clone(), Ir::Int(12))]);

    let assembly = X86FreestandingBackend::new()
        .compile_program(&[atom, eq, cond])
        .expect("verified exact-D1 mechanisms must compile after target v11 pin");

    assert!(assembly.contains("call wsm_atom_predicate_bit"));
    assert!(assembly.contains("call wsm_eq_predicate_bit"));
    assert!(assembly.contains("call wsm_predicate_bit_bits"));
    assert!(!assembly.contains("call wsm_atom\n"));
    assert!(!assembly.contains("call wsm_eq\n"));

    let undefined = assemble_and_undefined_symbols(&assembly);
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "exact-D1 projection escaped target ABI v11: {undefined:?}"
    );
}

#[test]
fn current_atom_and_eq_execute_via_target_v11_predicate_endpoints() {
    let pair = current_mechanism(
        RichCompilerMechanismRef::PairConstruct,
        vec![Ir::Int(1), Ir::Nil],
    );

    let atom_yes = current_mechanism(RichCompilerMechanismRef::AtomPredicateD1, vec![Ir::Int(1)]);
    let atom_no = current_mechanism(
        RichCompilerMechanismRef::AtomPredicateD1,
        vec![pair.clone()],
    );
    let eq_yes = current_mechanism(
        RichCompilerMechanismRef::AtomEqualityD1,
        vec![Ir::Int(4), Ir::Int(4)],
    );
    let eq_no = current_mechanism(
        RichCompilerMechanismRef::AtomEqualityD1,
        vec![Ir::Int(4), Ir::Int(5)],
    );
    let eq_pair = current_mechanism(
        RichCompilerMechanismRef::AtomEqualityD1,
        vec![pair.clone(), pair],
    );

    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(
            &[atom_yes],
            "atom-yes"
        )),
        ((258_u64) << 3) | 7
    );
    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(
            &[atom_no],
            "atom-no"
        )),
        ((257_u64) << 3) | 7
    );
    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(&[eq_yes], "eq-yes")),
        ((258_u64) << 3) | 7
    );
    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(&[eq_no], "eq-no")),
        ((257_u64) << 3) | 7
    );

    let pair_eq = compile_and_run_with_exact_d1_runtime(&[eq_pair], "eq-pair-type");
    assert!(
        !pair_eq.status.success(),
        "pair EQ must fail through the target Type/domain path"
    );
}

#[test]
fn current_cond_accepts_only_exact_d1_and_exhausts_to_structural_empty() {
    let pair = current_mechanism(
        RichCompilerMechanismRef::PairConstruct,
        vec![Ir::Int(1), Ir::Nil],
    );
    let no = current_mechanism(RichCompilerMechanismRef::AtomPredicateD1, vec![pair]);
    let yes = current_mechanism(RichCompilerMechanismRef::AtomPredicateD1, vec![Ir::Int(1)]);

    let selected_after_no = exact_cond(vec![(no.clone(), Ir::Int(10)), (yes, Ir::Int(42))]);
    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(
            &[selected_after_no],
            "cond-no-then-yes"
        )),
        wsm_os_target::encode_fixnum(42).expect("42 fits")
    );

    let exhausted = exact_cond(vec![(no, Ir::Int(10))]);
    assert_eq!(
        output_word(&compile_and_run_with_exact_d1_runtime(
            &[exhausted],
            "cond-exhausted"
        )),
        wsm_os_target::NIL
    );

    for (name, wrong) in [
        ("fixnum-zero", Ir::Int(0)),
        ("symbol-t", Ir::True),
        ("structural-empty", Ir::Nil),
    ] {
        let invalid = exact_cond(vec![(wrong, Ir::Int(99))]);
        let output = compile_and_run_with_exact_d1_runtime(&[invalid], name);
        assert!(
            !output.status.success(),
            "non-D1 current COND input {name} must fail closed"
        );
    }
}

fn pinned_compiler_export() -> &'static str {
    use std::sync::OnceLock;

    static EXPORT: OnceLock<String> = OnceLock::new();
    EXPORT
        .get_or_init(|| {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let manifest = root.join("external/sens/Cargo.toml");
            let output = Command::new("cargo")
                .current_dir(root.join("external/sens"))
                .args([
                    "run",
                    "--quiet",
                    "--manifest-path",
                    manifest.to_str().expect("UTF-8 SENS manifest path"),
                    "-p",
                    "xtask",
                    "--",
                    "compiler-export",
                ])
                .output()
                .expect("pinned SENS compiler-export must execute");

            assert!(
                output.status.success(),
                "pinned SENS compiler-export failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("compiler export is UTF-8")
        })
        .as_str()
}

#[test]
fn current_sens_source_cond_lowers_to_exact_d1_x86_and_v11_imports() {
    // This source is parsed and semantically lowered by the pinned SENS crate.
    // CML consumes the verified compiler-role export; no historical CML parser,
    // SID table, or PrimOp name lookup participates in this path.
    let source = "(за-умовою ((атом? (як-є кіт)) (як-є відповідь)))";
    let lowered = lower_current_sens_source(source, pinned_compiler_export())
        .expect("current SENS D1/COND source must lower through the verified registry");

    let pinned = cml::sens_domain_bridge::pinned_authority().expect("pinned SENS provenance");
    assert_eq!(lowered.authority, pinned);
    // Preserve exact language-contract provenance. This witnesses the current
    // pinned-SENS -> CML -> target-v11 D1/COND path; it never upgrades the
    // pinned language-contract version by assertion.
    assert!(!lowered.authority.language_contract_version.is_empty());

    fn reject_legacy(ir: &Ir) {
        match ir {
            Ir::Sid(_) | Ir::Builtin(_) => {
                panic!("current SENS lowering leaked legacy callable IR: {ir:?}")
            }
            Ir::Prim { args, .. } => args.iter().for_each(reject_legacy),
            Ir::App { func, args } => {
                reject_legacy(func);
                args.iter().for_each(reject_legacy);
            }
            Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => reject_legacy(body),
            Ir::Cond { branches } => {
                for (test, body) in branches {
                    reject_legacy(test);
                    reject_legacy(body);
                }
            }
            Ir::CondMatch { branches } => {
                for (test, _, body) in branches {
                    reject_legacy(test);
                    reject_legacy(body);
                }
            }
            Ir::Let { bindings, body } => {
                for (_, value) in bindings {
                    reject_legacy(value);
                }
                reject_legacy(body);
            }
            _ => {}
        }
    }

    for expression in &lowered.ir {
        reject_legacy(expression);
    }
    let assembly = X86FreestandingBackend::new()
        .compile_program(&lowered.ir)
        .expect("verified SENS exact-D1 COND must reach freestanding x86");

    assert!(assembly.contains("call wsm_atom_predicate_bit"));
    assert!(assembly.contains("call wsm_predicate_bit_bits"));
    assert!(!assembly.contains("call wsm_atom\\n"));
    assert!(!assembly.contains("call wsm_eq\\n"));

    let undefined = assemble_and_undefined_symbols(&assembly);
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "current SENS D1/COND assembly escaped target ABI v11: {undefined:?}"
    );

    if let Some(path) = std::env::var_os("CML_CURRENT_SENS_X86_ASM_OUT") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .expect("create-only current SENS x86 assembly output");
        file.write_all(assembly.as_bytes())
            .expect("write current SENS x86 assembly output");
    }
}

#[test]
fn current_sens_d1_eq_cond_wraps_explicit_mmio_machine_operations() {
    // Language roles (EQ and COND) are admitted by the SENS compiler export.
    // MMIO calls are not language functions: CML maps only their exact
    // target-ABI names to the closed MachineOp enum at this boundary.
    let offset = "#d24:000000000000000000010100";
    let one = "#d24:000000000000000000000001";
    let source = format!(
        "((функція (mmio) ((функція (_) (за-умовою ((тотожне? (mmio-read32 mmio {offset}) {one}) (як-є відповідь)))) (mmio-write32 mmio {offset} {one}))) (mmio-capability))"
    );
    let lowered = lower_current_sens_source(&source, pinned_compiler_export())
        .expect("current SENS EQ/COND with explicit MMIO operations must lower");

    assert_eq!(
        lowered.authority,
        cml::sens_domain_bridge::pinned_authority().expect("pinned SENS provenance")
    );
    assert!(!lowered.authority.language_contract_version.is_empty());

    fn collect_machine_ops(ir: &Ir, found: &mut Vec<MachineOp>) {
        match ir {
            Ir::MachinePrim { op, args } => {
                found.push(*op);
                args.iter().for_each(|arg| collect_machine_ops(arg, found));
            }
            Ir::Prim { args, .. } => args.iter().for_each(|arg| collect_machine_ops(arg, found)),
            Ir::App { func, args } => {
                collect_machine_ops(func, found);
                args.iter().for_each(|arg| collect_machine_ops(arg, found));
            }
            Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => {
                collect_machine_ops(body, found)
            }
            Ir::Cond { branches } => {
                for (test, body) in branches {
                    collect_machine_ops(test, found);
                    collect_machine_ops(body, found);
                }
            }
            Ir::CondMatch { branches } => {
                for (test, _, body) in branches {
                    collect_machine_ops(test, found);
                    collect_machine_ops(body, found);
                }
            }
            Ir::Let { bindings, body } => {
                for (_, value) in bindings {
                    collect_machine_ops(value, found);
                }
                collect_machine_ops(body, found);
            }
            _ => {}
        }
    }

    let mut machine_ops = Vec::new();
    for expression in &lowered.ir {
        collect_machine_ops(expression, &mut machine_ops);
    }
    assert_eq!(
        machine_ops.len(),
        3,
        "each explicit target operation must be consumed exactly once"
    );
    for operation in [
        MachineOp::MmioCapability,
        MachineOp::MmioWrite32,
        MachineOp::MmioRead32,
    ] {
        assert_eq!(
            machine_ops
                .iter()
                .filter(|actual| **actual == operation)
                .count(),
            1,
            "target mechanism {operation:?} must occur exactly once"
        );
    }

    let assembly = X86FreestandingBackend::new()
        .compile_program(&lowered.ir)
        .expect("verified SENS EQ/COND plus target MMIO ops must compile");
    for import in [
        "wsm_mmio_capability",
        "wsm_mmio_write32",
        "wsm_mmio_read32",
        "wsm_eq_predicate_bit",
        "wsm_predicate_bit_bits",
    ] {
        assert!(
            assembly.contains(&format!("call {import}")),
            "missing {import}"
        );
    }
    assert!(!assembly.contains("call wsm_eq\\n"));
    assert!(!assembly.contains("call wsm_atom\\n"));
    assert!(
        !lowered
            .ir
            .iter()
            .any(|node| matches!(node, Ir::Sid(_) | Ir::Builtin(_))),
        "current SENS/MMIO source must not leak legacy callable IR"
    );

    let undefined = assemble_and_undefined_symbols(&assembly);
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "SENS D1/EQ/COND plus MMIO assembly escaped target ABI v11: {undefined:?}"
    );

    if let Some(path) = std::env::var_os("CML_CURRENT_SENS_MMIO_X86_ASM_OUT") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .expect("create-only current SENS MMIO assembly output");
        file.write_all(assembly.as_bytes())
            .expect("write current SENS MMIO assembly output");
    }
}

#[test]
fn current_sens_selector_on_quoted_atom_uses_typed_runtime_endpoint() {
    // The exact current SENS D3 SelectorHead role (ук "перше") must reach the
    // WSM runtime as a typed mechanism call. A quoted symbol is an atom, not
    // a pair, so the selector must use its typed runtime endpoint, not legacy
    // SID dispatch or an implicit conversion to another value.
    let source = "(перше (як-є кіт))";
    let lowered = lower_current_sens_source(source, pinned_compiler_export())
        .expect("current SENS SelectorHead source must lower through verified registry");
    assert_eq!(
        lowered.authority,
        cml::sens_domain_bridge::pinned_authority().expect("pinned SENS provenance")
    );
    assert!(!lowered.authority.language_contract_version.is_empty());
    assert!(matches!(
        lowered.ir.as_slice(),
        [Ir::Prim {
            op: PrimOp::CompilerMechanism(RichCompilerMechanismRef::SelectorHead),
            args
        }] if matches!(args.as_slice(), [Ir::Quote(Quoted::Sym { .. })])
    ));

    let assembly = X86FreestandingBackend::new()
        .compile_program(&lowered.ir)
        .expect("verified current SENS SelectorHead must compile");
    assert!(assembly.contains("call wsm_car"));
    assert!(!assembly.contains("call wsm_eq\\n"));
    assert!(!assembly.contains("call wsm_atom\\n"));

    let undefined = assemble_and_undefined_symbols(&assembly);
    assert!(
        undefined.contains("wsm_car"),
        "typed selector must use the runtime car import: {undefined:?}"
    );
    let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    assert!(
        undefined.is_subset(&ratified),
        "current SENS selector escaped target ABI v11: {undefined:?}"
    );

    if let Some(path) = std::env::var_os("CML_CURRENT_SENS_TYPE_FAILURE_ASM_OUT") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .expect("create-only current SENS type-failure assembly output");
        file.write_all(assembly.as_bytes())
            .expect("write current SENS type-failure assembly output");
    }
}

fn bounded_current_sens_mmio_poll_source(expected_status: u64) -> String {
    // A finite 64-clause D3:110 scan. Numeric operands carry explicit D24
    // identity; no unqualified host-number literal enters the SENS reader.
    let offset = "#d24:000000000000000000010100";
    let write_value = "#d24:000000000000000000000001";
    let expected = format!("#d24:{expected_status:024b}");
    let branch_value = "(як-є підтверджено)";
    let mut clauses = String::new();
    for _ in 0..64 {
        clauses.push_str(&format!(
            "((тотожне? (mmio-read32 mmio {offset}) {expected}) {branch_value}) "
        ));
    }
    format!(
        "((функція (mmio) ((функція (_) (за-умовою {clauses})) \
         (mmio-write32 mmio {offset} {write_value}))) (mmio-capability))"
    )
}

fn write_current_sens_asm_from_env(name: &str, assembly: &str) {
    if let Some(path) = std::env::var_os(name) {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap_or_else(|error| panic!("create-only {name} assembly output: {error}"));
        file.write_all(assembly.as_bytes())
            .unwrap_or_else(|error| panic!("write {name} assembly output: {error}"));
    }
}

#[test]
fn current_sens_bounded_mmio_poll_uses_only_d1_eq_cond_and_typed_machine_ops() {
    for (name, expected_status, output_env) in [
        ("ack", 1_u64, "CML_CURRENT_SENS_MMIO_ACK_ASM_OUT"),
        (
            "never-ready",
            4_u64,
            "CML_CURRENT_SENS_MMIO_NEVER_READY_ASM_OUT",
        ),
    ] {
        let source = bounded_current_sens_mmio_poll_source(expected_status);
        let lowered = lower_current_sens_source(&source, pinned_compiler_export())
            .expect("current SENS bounded MMIO poll source must lower");

        assert_eq!(
            lowered.authority,
            cml::sens_domain_bridge::pinned_authority().expect("pinned SENS provenance")
        );
        assert!(!lowered.authority.language_contract_version.is_empty());

        fn count_machine(ir: &Ir, counts: &mut [usize; 3]) {
            match ir {
                Ir::MachinePrim { op, args } => {
                    match op {
                        MachineOp::MmioCapability => counts[0] += 1,
                        MachineOp::MmioWrite32 => counts[1] += 1,
                        MachineOp::MmioRead32 => counts[2] += 1,
                        other => panic!("unexpected machine op in bounded poll: {other:?}"),
                    }
                    args.iter().for_each(|arg| count_machine(arg, counts));
                }
                Ir::Prim { args, .. } => args.iter().for_each(|arg| count_machine(arg, counts)),
                Ir::App { func, args } => {
                    count_machine(func, counts);
                    args.iter().for_each(|arg| count_machine(arg, counts));
                }
                Ir::Lambda { body, .. } | Ir::Def { value: body, .. } => {
                    count_machine(body, counts)
                }
                Ir::Cond { branches } => {
                    for (test, body) in branches {
                        count_machine(test, counts);
                        count_machine(body, counts);
                    }
                }
                Ir::CondMatch { branches } => {
                    for (test, _, body) in branches {
                        count_machine(test, counts);
                        count_machine(body, counts);
                    }
                }
                Ir::Let { bindings, body } => {
                    for (_, value) in bindings {
                        count_machine(value, counts);
                    }
                    count_machine(body, counts);
                }
                _ => {}
            }
        }

        let mut machine_counts = [0_usize; 3];
        for expression in &lowered.ir {
            count_machine(expression, &mut machine_counts);
        }
        assert_eq!(
            machine_counts,
            [1, 1, 64],
            "{name}: expect one capability, one write, and exactly 64 read operations"
        );

        let assembly = X86FreestandingBackend::new()
            .compile_program(&lowered.ir)
            .expect("bounded current-SENS D1 EQ/COND must compile");
        assert_eq!(assembly.matches("call wsm_mmio_capability").count(), 1);
        assert_eq!(assembly.matches("call wsm_mmio_write32").count(), 1);
        assert_eq!(assembly.matches("call wsm_mmio_read32").count(), 64);
        assert_eq!(assembly.matches("call wsm_eq_predicate_bit").count(), 64);
        assert_eq!(assembly.matches("call wsm_predicate_bit_bits").count(), 64);
        assert!(!assembly.contains("call wsm_eq\\n"));
        assert!(!assembly.contains("call wsm_atom\\n"));

        let undefined = assemble_and_undefined_symbols(&assembly);
        let ratified: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        assert!(
            undefined.is_subset(&ratified),
            "{name}: bounded D1/EQ/COND MMIO assembly escaped target ABI v11: {undefined:?}"
        );
        write_current_sens_asm_from_env(output_env, &assembly);
    }
}

#[test]
fn unverified_generic_prim_remains_rejected() {
    let error = X86FreestandingBackend::new()
        .compile_program(&[Ir::Prim {
            op: PrimOp::Cons,
            args: vec![sym("a"), Ir::Nil],
        }])
        .expect_err("generic Prim must not inherit current-SENS admission");
    assert_eq!(error, CompileError::UnsupportedVariant("Prim"));
}
