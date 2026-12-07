//! Contract 6.0 SENS export-inventory parser/pin tests plus separate C-path smoke witnesses.
//!
//! The inventory parser and the compile_and_run smoke tests below are
//! independent checks: compile_and_run does not consume the parsed export.
//! Fixture #69 has the named-definition + recursion shape. These tests do
//! not establish Contract 12 source admission or typed backend integration.

use cml::build::{Observation, compile_and_run};
use cml::semantic_export::{check_digest, parse_export, validate_slice1};

const EXPORT: &str = include_str!("../contracts/mylisp-cml-export.lisp");

/// Producer digest pinned independently of the vendored file, so drift
/// between the inventory artifact and its expected producer snapshot fails.
const EXPECTED_PRODUCER_DIGEST: &str = "c016086d58cbd33b";

#[test]
fn export_slice1_inventory_validates() {
    let export = parse_export(EXPORT).expect("parse export inventory");
    validate_slice1(&export).expect("validate inventory slice 1");
}

#[test]
fn export_digest_matches_pinned_producer_digest() {
    let export = parse_export(EXPORT).expect("parse export inventory");
    check_digest(&export, EXPECTED_PRODUCER_DIGEST)
        .expect("digest must match the pinned producer snapshot");
}

#[test]
fn export_digest_check_fails_closed_on_drift() {
    let export = parse_export(EXPORT).expect("parse export inventory");
    let result = check_digest(&export, "some-other-digest-entirely");
    assert!(
        result.is_err(),
        "check_digest must fail closed on a real mismatch, not silently pass"
    );
}

#[test]
fn export_digest_check_fails_when_form_content_changes() {
    // Keep the pinned header unchanged but mutate one exported surface.
    let edited = EXPORT.replacen("(en \"quote\")", "(en \"changed\")", 1);
    assert_ne!(
        edited, EXPORT,
        "fixture mutation must change the source bytes"
    );
    let export = parse_export(&edited).expect("mutated export remains parseable");
    assert!(
        check_digest(&export, EXPECTED_PRODUCER_DIGEST).is_err(),
        "a stale header digest must not hide edited form rows"
    );
}

#[test]
fn count_down_compiles_and_returns_done() {
    // Separate C-path smoke check; same source shape as fixture #69.
    let src = r#"
(def count-down
  (lambda (n)
    (cond ((тотожне? n 0) (quote done))
          ((тотожне? n n) (count-down (- n 1))))))
(count-down 5)
"#;
    match compile_and_run(src).expect("compile_and_run") {
        Observation::Value(v) => {
            assert_eq!(v.to_uppercase(), "DONE");
        }
        other => panic!("expected Value DONE, got {other:?}"),
    }
}

#[test]
fn count_down_zero_is_done() {
    let src = r#"
(def count-down
  (lambda (n)
    (cond ((тотожне? n 0) (quote done))
          ((тотожне? n n) (count-down (- n 1))))))
(count-down 0)
"#;
    match compile_and_run(src).expect("compile_and_run") {
        Observation::Value(v) => assert_eq!(v.to_uppercase(), "DONE"),
        other => panic!("expected DONE, got {other:?}"),
    }
}
