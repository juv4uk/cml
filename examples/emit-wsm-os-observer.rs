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

fn main() {
    // A nested three-symbol pair exercises the target's generic symbol-id
    // renderer without routing through the retired flat SID8 operation table.
    // The current mechanism IR assigns the sorted symbol ids A=1, B=2, C=3.
    let program = vec![pair(symbol("A"), pair(symbol("B"), symbol("C")))];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("current PairConstruct mechanism must compile");
    print!("{assembly}");
}
