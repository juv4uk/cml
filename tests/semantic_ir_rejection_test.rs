//! SEMANTIC-IR-RECOVERY: named rejection for admitted-but-unimplemented IR.
use cml::compiler::Compiler;
use cml::ir::{Ir, Quoted};

#[test]
fn builtin_is_typed_rejection_not_panic_on_fpga() {
    let err = Compiler::new()
        .compile(&[Ir::Builtin("car".to_string())])
        .expect_err("Builtin must not compile on FPGA");
    let s = err.to_string();
    assert!(
        s.contains("Builtin") || s.contains("Unsupported"),
        "got {s}"
    );
}

#[test]
fn rational_is_typed_rejection_not_panic_on_fpga() {
    let err = Compiler::new()
        .compile(&[Ir::Rational(1, 2)])
        .expect_err("Rational must not compile on FPGA");
    let s = err.to_string();
    assert!(
        s.contains("Rational") || s.contains("Unsupported"),
        "got {s}"
    );
}

#[test]
fn quoted_float_is_typed_rejection_not_panic_on_fpga() {
    let err = Compiler::new()
        .compile(&[Ir::Quote(Quoted::Float(1.5))])
        .expect_err("Quoted::Float must not compile on FPGA");
    let s = err.to_string();
    assert!(s.contains("Float") || s.contains("Unsupported"), "got {s}");
}

/// Рядок під quote мусить відхилятися, а не тихо ставати символом.
///
/// SENS для (як-є "рядок") дає Value::String — окремий варіант значення
/// (crates/sens/src/eval/special_forms/core.rs:313), і
/// (тотожне? (як-є "x") (як-є x)) → 0. Тобто згортання в символ дає ІНШЕ
/// значення, а не інше представлення.
#[test]
fn quoted_string_is_typed_rejection_not_silent_symbol_on_fpga() {
    let err = Compiler::new()
        .compile(&[Ir::Quote(Quoted::Str("привіт".to_string()))])
        .expect_err("Quoted::Str must not compile on FPGA");
    let s = err.to_string();
    assert!(
        s.contains("Str") || s.contains("Unsupported"),
        "очікували названу відмову, отримали {s}"
    );
}

#[test]
fn int_still_emits() {
    let asm = Compiler::new()
        .compile(&[Ir::Int(42)])
        .expect("Int must emit");
    assert!(asm.contains("LOADI") || asm.contains("42") || !asm.is_empty());
}

/// SID-виклик, якого бекенд не вміє емітувати, мусить давати названу відмову,
/// а не panic!.
///
/// compile_sid_call диспетчеризує 14 механізмів, а на решті робить
/// `panic!("unsupported SID8 call")` (src/compiler.rs:507). Panic — не названа
/// відмова, і саме цього вимагає docs/heterogeneous-backends.md:95.
#[test]
fn unsupported_sid_call_is_typed_rejection_not_panic() {
    // 00001110 = mul, 00001111 = div: гілок для них у compile_sid_call немає.
    for sid in [
        sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10110).unwrap())),
        sens::DomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11110110).unwrap(),
        )),
    ] {
        let err = Compiler::new()
            .compile(&[Ir::App {
                func: Box::new(Ir::Sid(sid)),
                args: vec![Ir::Int(2), Ir::Int(3)],
            }])
            .expect_err("непідтримуваний SID мусить давати помилку, а не паніку");
        let s = err.to_string();
        assert!(
            s.contains("SID8") || s.contains("Unsupported"),
            "очікували названу відмову, отримали {s}"
        );
    }
}
