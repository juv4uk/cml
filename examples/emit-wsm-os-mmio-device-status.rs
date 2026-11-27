use cml::ir::{Ir, MachineOp};
use cml::x86_freestanding::X86FreestandingBackend;

fn capability() -> Ir {
    Ir::MachinePrim {
        op: MachineOp::MmioCapability,
        args: vec![],
    }
}

fn main() {
    // This is a target-mechanism witness, not a new SENS language operation.
    // It obtains the runtime-issued MMIO capability, writes ACKNOWLEDGE (1)
    // to the virtio-blk common-config device_status register (offset 20), and
    // returns the raw read-back word as the program result.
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
        .expect("current compiler-owned MMIO mechanism must compile");
    print!("{assembly}");
}
