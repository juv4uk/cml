use cml::compiler::{CompileError, Compiler};
use cml::ir::Ir;

fn legacy_callable_identities() -> Vec<(&'static str, sens::DomainIdentity)> {
    vec![
        (
            "atom",
            sens::DomainIdentity::D3(sens::Bija3::from_word(
                sens::Bit3::new(0b010).unwrap(),
            )),
        ),
        (
            "eq",
            sens::DomainIdentity::D3(sens::Bija3::from_word(
                sens::Bit3::new(0b101).unwrap(),
            )),
        ),
        (
            "numeric-eq",
            sens::DomainIdentity::D9(sens::CoreD9::from_word(
                sens::Bit9::new(0b110100101).unwrap(),
            )),
        ),
        (
            "equal",
            sens::DomainIdentity::D8(sens::CoreD8::from_word(
                sens::Bit8::new(0b11110111).unwrap(),
            )),
        ),
        (
            "cons",
            sens::DomainIdentity::D3(sens::Bija3::from_word(
                sens::Bit3::new(0b111).unwrap(),
            )),
        ),
        (
            "car",
            sens::DomainIdentity::D3(sens::Bija3::from_word(
                sens::Bit3::new(0b100).unwrap(),
            )),
        ),
        (
            "cdr",
            sens::DomainIdentity::D3(sens::Bija3::from_word(
                sens::Bit3::new(0b011).unwrap(),
            )),
        ),
        (
            "add",
            sens::DomainIdentity::D5(sens::CoreD5::from_word(
                sens::Bit5::new(0b01010).unwrap(),
            )),
        ),
        (
            "sub",
            sens::DomainIdentity::D5(sens::CoreD5::from_word(
                sens::Bit5::new(0b01011).unwrap(),
            )),
        ),
        (
            "list",
            sens::DomainIdentity::D4(sens::CoreD4::from_word(
                sens::Bit4::new(0b1110).unwrap(),
            )),
        ),
        (
            "caar",
            sens::DomainIdentity::D4(sens::CoreD4::from_word(
                sens::Bit4::new(0b1000).unwrap(),
            )),
        ),
        (
            "cadr",
            sens::DomainIdentity::D4(sens::CoreD4::from_word(
                sens::Bit4::new(0b1001).unwrap(),
            )),
        ),
        (
            "cddr",
            sens::DomainIdentity::D4(sens::CoreD4::from_word(
                sens::Bit4::new(0b0111).unwrap(),
            )),
        ),
        (
            "cadddr",
            sens::DomainIdentity::D6(sens::CoreD6::from_word(
                sens::Bit6::new(0b100111).unwrap(),
            )),
        ),
    ]
}

#[test]
fn legacy_fpga_callable_dispatch_is_unreachable_before_unchecked_argument_indexes() {
    for (name, identity) in legacy_callable_identities() {
        // Zero arguments would panic in the old codegen helpers that read
        // args[0]/args[1]. Current Contract 12 admission must reject the
        // legacy identity before any target-specific codegen can be entered.
        let call = Ir::App {
            func: Box::new(Ir::Sid(identity)),
            args: Vec::new(),
        };

        let attempted = std::panic::catch_unwind(|| Compiler::new().compile(&[call]));
        let error = attempted.unwrap_or_else(|_| {
            panic!("FPGA compiler panicked before rejecting legacy {name} identity")
        });
        match error {
            Err(CompileError::UnsupportedVariant(reason)) => assert_eq!(
                reason,
                "legacy identity call has no Contract 12 mechanism admission",
                "legacy {name} identity must be rejected at the semantic boundary"
            ),
            other => panic!("legacy {name} identity was not rejected: {other:?}"),
        }
    }
}
