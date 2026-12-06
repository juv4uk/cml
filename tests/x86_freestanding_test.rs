use cml::ir::{Ir, MachineOp, Params, Quoted};
use cml::x86_freestanding::{CompileError, X86FreestandingBackend};
use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn assemble_and_undefined_symbols(assembly: &str, stem: &str) -> BTreeSet<String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let base = std::env::temp_dir().join(format!("cml-contract12-{stem}-{nonce}"));
    let source = base.with_extension("s");
    let object = base.with_extension("o");
    fs::write(&source, assembly).expect("write assembly");

    let assembled = Command::new("cc")
        .args(["-c", "-x", "assembler"])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .output()
        .expect("cc assembler must execute");
    assert!(
        assembled.status.success(),
        "assembly must parse: {}\n{assembly}",
        String::from_utf8_lossy(&assembled.stderr)
    );

    let nm = Command::new("nm")
        .arg("-u")
        .arg(&object)
        .output()
        .expect("nm must execute");
    assert!(nm.status.success(), "nm must inspect object");
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(object);

    String::from_utf8(nm.stdout)
        .expect("nm output UTF-8")
        .lines()
        .filter_map(|line| line.split_whitespace().last().map(str::to_string))
        .collect()
}

#[test]
fn scalar_and_quoted_data_compile_deterministically() {
    let program = vec![
        Ir::Int(42),
        Ir::Quote(Quoted::Sym {
            uppercased: "RADIO".into(),
            original: "radio".into(),
        }),
    ];
    let backend = X86FreestandingBackend::new();
    let first = backend
        .compile_program(&program)
        .expect("scalar data admitted");
    let second = backend
        .compile_program(&program)
        .expect("repeat build admitted");
    assert_eq!(first, second);
    let expected = wsm_os_target::encode_fixnum(42).expect("42 fits the target");
    assert!(first.contains(&format!("movabsq ${expected}, %rax")));
    assert!(assemble_and_undefined_symbols(&first, "scalar").is_empty());
}

#[test]
fn x86_rational_literal_uses_only_the_ratified_boxed_constructor() {
    let assembly = X86FreestandingBackend::new()
        .compile_program(&[Ir::Rational(-7, 3)])
        .expect("canonical signed-i64 rational literal is admitted");

    assert!(assembly.contains("movq %r12, %rdi"));
    assert!(assembly.contains("movabsq $-7, %rsi"));
    assert!(assembly.contains("movabsq $3, %rdx"));
    assert!(assembly.contains("call wsm_rational_new"));

    let imports = assemble_and_undefined_symbols(&assembly, "rational-literal");
    assert_eq!(
        imports,
        BTreeSet::from([String::from("wsm_rational_new")]),
        "literal must use exactly one ratified ABI import"
    );
    let allowed: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|item| (*item).to_string())
        .collect();
    assert!(
        imports.is_subset(&allowed),
        "unratified runtime imports: {imports:?}"
    );
}

#[test]
fn x86_rational_literal_is_admitted_inside_a_bounded_lambda_body() {
    let program = vec![Ir::Lambda {
        params: Params::Fixed(vec![]),
        body: Box::new(Ir::Rational(i64::MIN, i64::MAX as u64)),
    }];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("rational constant in a bounded closure body is admitted");
    assert!(assembly.contains("call wsm_rational_new"));
    let imports = assemble_and_undefined_symbols(&assembly, "rational-lambda");
    let allowed: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|item| (*item).to_string())
        .collect();
    assert!(
        imports.is_subset(&allowed),
        "unratified runtime imports: {imports:?}"
    );
}

#[test]
fn x86_rational_literal_rejects_invalid_or_unrepresentable_denominators() {
    let backend = X86FreestandingBackend::new();
    assert_eq!(
        backend.compile_program(&[Ir::Rational(1, 0)]),
        Err(CompileError::UnsupportedVariant(
            "zero rational denominator"
        ))
    );
    assert_eq!(
        backend.compile_program(&[Ir::Rational(1, (i64::MAX as u64) + 1)]),
        Err(CompileError::UnsupportedVariant(
            "rational denominator exceeds signed 64-bit runtime"
        ))
    );
}

#[test]
fn bounded_lambda_uses_the_runtime_closure_mechanism() {
    let program = vec![Ir::Lambda {
        params: Params::Fixed(vec!["x".into()]),
        body: Box::new(Ir::Var("x".into())),
    }];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("bounded unary closure is an admitted mechanism");
    assert!(assembly.contains("call wsm_closure_new"));
    let imports = assemble_and_undefined_symbols(&assembly, "closure");
    assert!(imports.contains("wsm_closure_new"));
    let allowed: BTreeSet<String> = wsm_os_target::RUNTIME_IMPORTS
        .iter()
        .map(|item| (*item).to_string())
        .collect();
    assert!(
        imports.is_subset(&allowed),
        "unratified runtime imports: {imports:?}"
    );
}

#[test]
fn machine_rdtsc_remains_a_compiler_owned_hardware_mechanism() {
    let program = vec![Ir::MachinePrim {
        op: MachineOp::Rdtsc,
        args: vec![],
    }];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("compiler-owned RDTSC mechanism admitted");
    assert!(assembly.contains("rdtsc"));
    assert!(assemble_and_undefined_symbols(&assembly, "rdtsc").is_empty());
}

#[test]
fn legacy_nil_truthiness_and_three_part_cond_are_rejected() {
    let backend = X86FreestandingBackend::new();
    let old_cond = Ir::Cond {
        branches: vec![(Ir::Nil, Ir::Int(1))],
    };
    assert_eq!(
        backend.compile_program(&[old_cond]),
        Err(CompileError::LegacyIdentityForbidden)
    );

    let old_cond_match = Ir::CondMatch {
        branches: vec![(Ir::Int(1), Quoted::Int(1), Ir::Int(2))],
    };
    assert_eq!(
        backend.compile_program(&[old_cond_match]),
        Err(CompileError::LegacyIdentityForbidden)
    );
}
