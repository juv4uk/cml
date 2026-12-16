use cml::ast::Expr;
use cml::macros::{MacroError, MacroExpander};
use cml::parser;

fn expand_error(source: &str) -> MacroError {
    let parsed = parser::parse(source).expect("fixture must parse");
    MacroExpander::new()
        .process(&parsed)
        .expect_err("invalid macro input must return an error, never panic")
}

fn assert_arity(source: &str, form: &str, expected: &str, actual: usize) {
    match expand_error(source) {
        MacroError::InvalidArity {
            form: actual_form,
            expected: actual_expected,
            actual: actual_count,
        } => {
            assert_eq!(actual_form, form);
            assert_eq!(actual_expected, expected);
            assert_eq!(actual_count, actual);
        }
        other => panic!("expected InvalidArity for {form}, got {other:?}"),
    }
}

#[test]
fn macro_meta_operators_check_arity_before_indexing() {
    let cases = [
        ("(defmacro bad (x) (quote)) (bad 1)", "quote", "1", 0),
        ("(defmacro bad (x) (cons x)) (bad 1)", "cons", "2", 1),
        ("(defmacro bad (x) (car)) (bad 1)", "car", "1", 0),
        ("(defmacro bad (x) (cdr x x)) (bad 1)", "cdr", "1", 2),
        ("(defmacro bad (x) (atom)) (bad 1)", "atom", "1", 0),
        ("(defmacro bad (x) (eq x)) (bad 1)", "eq", "2", 1),
    ];

    for (source, form, expected, actual) in cases {
        assert_arity(source, form, expected, actual);
    }
}

#[test]
fn fixed_macro_parameters_reject_missing_and_extra_arguments() {
    assert_arity(
        "(defmacro first (left right) left) (first 1)",
        "macro first",
        "2",
        1,
    );
    assert_arity(
        "(defmacro first (left right) left) (first 1 2 3)",
        "macro first",
        "2",
        3,
    );
}

#[test]
fn dotted_macro_parameters_require_fixed_prefix_and_bind_the_rest() {
    assert_arity(
        "(defmacro at-least-one (head . tail) tail) (at-least-one)",
        "macro at-least-one",
        "at least 1",
        0,
    );

    let parsed = parser::parse("(defmacro rest (head . tail) tail) (rest 1 2 3)")
        .expect("fixture must parse");
    let expanded = MacroExpander::new()
        .process(&parsed)
        .expect("dotted rest macro should accept extra arguments");
    assert_eq!(
        expanded,
        vec![Expr::List(vec![Expr::Integer(2), Expr::Integer(3)])]
    );
}

#[test]
fn malformed_defmacro_with_multiple_body_forms_is_rejected() {
    assert_arity(
        "(defmacro broken (x) x x) (broken 1)",
        "defmacro",
        "3",
        4,
    );
}

#[test]
fn macro_cond_rejects_non_list_and_wrong_arity_clauses() {
    let non_list = expand_error("(defmacro bad (x) (cond x)) (bad 1)");
    assert_eq!(
        non_list,
        MacroError::InvalidCondClause { index: 0 },
        "a non-list clause must not be silently ignored"
    );

    let wrong_arity = expand_error("(defmacro bad (x) (cond (t 1 2))) (bad 1)");
    assert_eq!(
        wrong_arity,
        MacroError::InvalidArity {
            form: "cond clause #0".to_string(),
            expected: "2".to_string(),
            actual: 3,
        },
        "a malformed clause must not silently turn into NIL"
    );
}
