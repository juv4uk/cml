use cml::ir::{Ir, MachineOp};
use cml::x86_freestanding::X86FreestandingBackend;

fn capability() -> Ir {
    Ir::MachinePrim {
        op: MachineOp::MmioCapability,
        args: vec![],
    }
}

#[test]
fn current_mmio_machine_mechanism_emits_only_v11_runtime_imports() {
    let program = vec![
        capability(),
        Ir::MachinePrim {
            op: MachineOp::MmioWrite32,
            args: vec![capability(), Ir::Int(20), Ir::Int(1)],
        },
        Ir::MachinePrim {
            op: MachineOp::MmioRead32,
            args: vec![capability(), Ir::Int(20)],
        },
    ];
    let assembly = X86FreestandingBackend::new()
        .compile_program(&program)
        .expect("current MMIO hardware mechanism must compile");
    for import in [
        "call wsm_mmio_capability",
        "call wsm_mmio_write32",
        "call wsm_mmio_read32",
    ] {
        assert!(
            assembly.contains(import),
            "missing machine-mechanism import {import}"
        );
    }
    assert!(!assembly.contains("call wsm_atom\n"));
    assert!(!assembly.contains("call wsm_eq\n"));
    assert!(
        assembly.contains("movabsq $163, %rax"),
        "offset 20 must be an exact target Fixnum"
    );
    assert!(
        assembly.contains("movabsq $11, %rax"),
        "write value 1 must be an exact target Fixnum"
    );
}
