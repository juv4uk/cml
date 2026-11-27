use cml::compiler_mechanism::RichCompilerMechanismRef;
use cml::ir::{Ir, PrimOp, Quoted};
use cml::x86_freestanding::X86FreestandingBackend;

fn symbol(name: &str) -> Ir {
    Ir::Quote(Quoted::Sym {
        uppercased: name.to_uppercase(),
        original: name.to_string(),
    })
}

fn pair(car: Ir, cdr: Ir) -> Ir {
    Ir::Prim {
        op: PrimOp::CompilerMechanism(RichCompilerMechanismRef::PairConstruct),
        args: vec![car, cdr],
    }
}

#[test]
fn current_pair_mechanism_emits_the_third_generic_symbol_id() {
    let program = vec![pair(
        symbol("A"),
        pair(symbol("B"), symbol("C")),
    )];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("current PairConstruct mechanism must compile");
    assert!(
        assembly.contains("movabsq $28, %rax"),
        "C must be encoded as the third generic symbol id; generated assembly:\n{assembly}"
    );
    assert!(assembly.contains("call wsm_cons"));
    assert!(!assembly.contains("call wsm_atom\n"));
    assert!(!assembly.contains("call wsm_eq\n"));
}
