use cml::ast::Expr;
use cml::c_backend::CBackend;
use cml::compiler::Compiler;
use cml::depth::MAX_NESTING_DEPTH;
use cml::ir::{Ir, Params, Quoted};
use cml::lower::{self, LowerErrorKind};
use cml::parser;
use cml::x86_freestanding::X86FreestandingBackend;

fn nested_ir(layers: usize) -> Ir {
    let mut ir = Ir::Nil;
    for _ in 0..layers {
        ir = Ir::Lambda {
            params: Params::AllRest("ARGS".to_string()),
            body: Box::new(ir),
        };
    }
    ir
}

fn nested_ast(layers: usize) -> Expr {
    let mut expr = Expr::Integer(0);
    for _ in 0..layers {
        expr = Expr::List(vec![expr]);
    }
    expr
}

#[test]
fn parser_accepts_the_shared_depth_limit() {
    let source = format!(
        "{}0{}",
        "(".repeat(MAX_NESTING_DEPTH),
        ")".repeat(MAX_NESTING_DEPTH),
    );

    assert!(parser::parse(&source).is_ok());
}

#[test]
fn parser_rejects_depth_above_the_shared_limit() {
    let layers = MAX_NESTING_DEPTH + 1;
    let source = format!("{}0{}", "(".repeat(layers), ")".repeat(layers));

    let error = parser::parse(&source).expect_err("excessive nesting must be rejected");
    assert!(matches!(
        error,
        cml::parser::ParseError::UnexpectedToken { token, .. }
            if token.contains("maximum AST nesting depth")
    ));
}

#[test]
fn lowering_checks_direct_ast_before_semantic_recursion() {
    let error = lower::lower_expr(&nested_ast(MAX_NESTING_DEPTH + 1))
        .expect_err("direct AST callers must receive a bounded diagnostic");
    assert_eq!(error.kind, LowerErrorKind::NestingTooDeep);
    assert!(error.detail.contains("maximum AST nesting depth"));
}

#[test]
fn fpga_compiler_checks_ir_depth_before_recursive_validation() {
    let mut compiler = Compiler::new();
    let error = compiler
        .compile(&[nested_ir(MAX_NESTING_DEPTH + 1)])
        .expect_err("deep IR must be rejected before recursive validation");

    assert!(matches!(
        error,
        cml::compiler::CompileError::NestingTooDeep { found, max }
            if found == MAX_NESTING_DEPTH + 1 && max == MAX_NESTING_DEPTH
    ));
}

#[test]
fn quoted_data_is_included_in_the_ir_depth_budget() {
    let mut quoted = Quoted::Nil;
    for _ in 0..=MAX_NESTING_DEPTH {
        quoted = Quoted::List(vec![quoted]);
    }

    let mut compiler = Compiler::new();
    assert!(matches!(
        compiler.compile(&[Ir::Quote(quoted)]),
        Err(cml::compiler::CompileError::NestingTooDeep { .. })
    ));
}

#[test]
fn c_backend_checks_direct_ir_depth() {
    let error = CBackend::new()
        .compile_program(&[nested_ir(MAX_NESTING_DEPTH + 1)])
        .expect_err("C backend must reject deep IR before recursive emission");

    assert!(matches!(
        error,
        cml::c_backend::CompileError::NestingTooDeep { .. }
    ));
}

#[test]
fn x86_backend_checks_direct_ir_depth() {
    let error = X86FreestandingBackend::new()
        .compile_program(&[nested_ir(MAX_NESTING_DEPTH + 1)])
        .expect_err("x86 backend must reject deep IR before recursive emission");

    assert!(matches!(
        error,
        cml::x86_freestanding::CompileError::NestingTooDeep { .. }
    ));
}
