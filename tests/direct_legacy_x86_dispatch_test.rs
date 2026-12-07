use cml::{
    ir::Ir,
    lower, parser,
    x86_freestanding::{CompileError, X86FreestandingBackend},
};

fn lower_legacy_call(source: &str) -> Vec<Ir> {
    let expressions = parser::parse(source)
        .expect("historical spelling must remain readable for migration rejection");
    lower::lower_program(&expressions)
        .expect("legacy call syntax must reach fail-closed backend boundary")
}

#[test]
fn legacy_car_sid_call_is_rejected_before_machine_code_emission() {
    let program = lower_legacy_call("(00000101 (quote (A B)))");
    assert!(matches!(
        program.as_slice(),
        [Ir::App { func, args }]
            if matches!(func.as_ref(), Ir::Sid(_)) && args.len() == 1
    ));
    assert_eq!(
        X86FreestandingBackend::new().compile_program(&program),
        Err(CompileError::LegacyIdentityForbidden)
    );
}

#[test]
fn legacy_cons_sid_call_is_rejected_before_machine_code_emission() {
    let program = lower_legacy_call("(00000100 (quote A) (quote B))");
    assert!(matches!(
        program.as_slice(),
        [Ir::App { func, args }]
            if matches!(func.as_ref(), Ir::Sid(_)) && args.len() == 2
    ));
    assert_eq!(
        X86FreestandingBackend::new().compile_program(&program),
        Err(CompileError::LegacyIdentityForbidden)
    );
}

#[test]
fn unknown_legacy_sid_call_is_rejected_without_name_fallback() {
    let program = lower_legacy_call("(11111111 (quote A))");
    assert_eq!(
        X86FreestandingBackend::new().compile_program(&program),
        Err(CompileError::LegacyIdentityForbidden)
    );
}
