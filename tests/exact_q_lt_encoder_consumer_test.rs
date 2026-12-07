use cml::build::{Observation, compile_and_run};
use cml::ir::Ir;
use cml::{lower, parser};

fn assert_exact_q_lt_surface(source: &str) {
    let expressions = parser::parse(source).expect("exact-Q < witness must parse");
    let lowered = lower::lower_program(&expressions)
        .expect("admitted exact-Q < witness must reach structural lowering");
    let [node] = lowered.as_slice() else {
        panic!("expected one lowered exact-Q comparison for {source}, got {lowered:?}");
    };

    match node {
        Ir::App { func, args } => {
            assert!(
                matches!(func.as_ref(), Ir::Sid(sid) if *sid == sens::DomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11010).unwrap()))),
                "source: {source}"
            );
            assert_eq!(args, &[Ir::Int(42), Ir::Int(512)], "source: {source}");
        }
        other => panic!("semantic 1014 surface {source} must lower as SID8 App, got {other:?}"),
    }
}

#[test]
fn exact_q_lt_surfaces_reach_one_distinct_numeric_comparison_ir() {
    for source in ["(< 42 512)", "(менше? 42 512)"] {
        assert_exact_q_lt_surface(source);
    }
}

#[test]
fn exact_q_lt_executes_as_numeric_one_for_encoder_integer_domain() {
    let observed =
        compile_and_run("(< 42 512)").expect("C backend exact-Q < witness should build and run");
    assert_eq!(observed, Observation::Value("1".to_string()));
}
