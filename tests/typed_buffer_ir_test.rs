use cml::ast::{Expr, NumericBufferLiteral};
use cml::compute::{
    ComputeKernel, EffectClass, ExecutionShape, NumericDomain, ScalarExpr, StorageClass, analyze,
};
use cml::ir::{BufferLiteral, Ir, Params};
use cml::{c_backend::CBackend, compiler::Compiler, lower, parser};

fn lower_one(source: &str) -> Ir {
    let expressions = parser::parse(source).unwrap();
    lower::lower_program(&expressions).unwrap().remove(0)
}

fn f32_map_ir(values: &[f32], body: Ir) -> Ir {
    Ir::App {
        func: Box::new(Ir::Sid(sens::DomainIdentity::D9(sens::CoreD9::from_word(
            sens::Bit9::new(0b110011111).unwrap(),
        )))),
        args: vec![
            Ir::Lambda {
                params: Params::Fixed(vec!["X".to_string()]),
                body: Box::new(body),
            },
            Ir::Buffer(BufferLiteral::F32(
                values.iter().map(|value| value.to_bits()).collect(),
            )),
        ],
    }
}

#[test]
fn canonical_i32_buffer_lowers_without_losing_width_or_order() {
    assert_eq!(
        lower_one("#i32(1 -2 2147483647)"),
        Ir::Buffer(BufferLiteral::I32(vec![1, -2, i32::MAX]))
    );
}

#[test]
fn parser_preserves_f32_bits_below_the_fail_closed_semantic_gate() {
    assert_eq!(
        parser::parse("#f32(-0.0 0.1 3.0)").unwrap(),
        vec![Expr::NumericBuffer(NumericBufferLiteral::F32(vec![
            (-0.0_f32).to_bits(),
            0.1_f32.to_bits(),
            3.0_f32.to_bits(),
        ]))]
    );
}

#[test]
fn ratified_buffer_makes_map_a_fail_closed_gpu_candidate() {
    let analysis = analyze(&lower_one(
        "(numeric-buffer-map (lambda (x) (+ x 1)) #i32(1 2 3))",
    ));
    assert_eq!(analysis.shape, ExecutionShape::ElementWise);
    assert_eq!(analysis.effect, EffectClass::Pure);
    assert_eq!(analysis.storage, StorageClass::ContiguousBuffer);
    assert_eq!(analysis.numeric_domain, NumericDomain::FixedWidthInteger);
    assert_eq!(
        analysis.region.as_ref().unwrap().kernel,
        Some(ComputeKernel {
            parameter_count: 1,
            body: ScalarExpr::CheckedAdd(
                Box::new(ScalarExpr::Parameter(0)),
                Box::new(ScalarExpr::ExactInteger(1)),
            ),
        })
    );
    assert!(analysis.gpu_eligible());
}

#[test]
fn i32_overflow_without_a_range_proof_blocks_offload() {
    let analysis = analyze(&lower_one(
        "(numeric-buffer-map (lambda (x) (+ x 1)) #i32(2147483647))",
    ));
    assert!(
        analysis
            .gpu_blockers
            .contains(&cml::compute::AdmissionBlocker::IntegerOverflowNotProven)
    );
    assert!(!analysis.gpu_eligible());
}

#[test]
fn intermediate_i32_overflow_is_not_hidden_by_later_cancellation() {
    let analysis = analyze(&lower_one(
        "(numeric-buffer-map (lambda (x) (+ (+ x 2147483647) -2147483647)) #i32(1))",
    ));
    assert!(
        analysis
            .gpu_blockers
            .contains(&cml::compute::AdmissionBlocker::IntegerOverflowNotProven)
    );
    assert!(!analysis.gpu_eligible());
}

#[test]
fn internal_affine_f32_ir_has_a_single_rounding_proof() {
    let analysis = analyze(&f32_map_ir(
        &[1.0, 2.0],
        Ir::App {
            func: Box::new(Ir::Sid(sens::DomainIdentity::D5(sens::CoreD5::from_word(
                sens::Bit5::new(0b01010).unwrap(),
            )))),
            args: vec![Ir::Var("X".to_string()), Ir::Int(0)],
        },
    ));
    assert!(analysis.gpu_eligible());
}

#[test]
fn internal_non_affine_f32_ir_stays_blocked() {
    let analysis = analyze(&f32_map_ir(
        &[1.0, 2.0],
        Ir::App {
            func: Box::new(Ir::Sid(sens::DomainIdentity::D5(sens::CoreD5::from_word(
                sens::Bit5::new(0b01010).unwrap(),
            )))),
            args: vec![Ir::Var("X".to_string()), Ir::Var("X".to_string())],
        },
    ));
    assert!(
        analysis
            .gpu_blockers
            .contains(&cml::compute::AdmissionBlocker::FloatRoundingNotDefined)
    );
    assert!(!analysis.gpu_eligible());
}

#[test]
fn fpga_rejects_buffers_while_c_backend_accepts_i32_buffers() {
    let program = vec![lower_one("#i32(1 2 3)")];
    let fpga_error = Compiler::new().compile(&program).unwrap_err().to_string();
    assert!(fpga_error.contains("Unsupported: typed numeric buffer for FPGA target"));

    let c_source = CBackend::new().compile_program(&program).unwrap();
    assert!(c_source.contains("TAG_I32_BUFFER"));
    assert!(c_source.contains("mk_i32_buffer"));
}

#[test]
fn malformed_or_non_finite_buffer_literals_fail_in_the_frontend() {
    assert!(parser::parse("#i32(2147483648)").is_err());
    assert!(parser::parse("#f32(inf)").is_err());
    assert!(parser::parse("#i32(1/2)").is_err());
}
