//! End-to-end: SENS semantic export slice-1 program shape through CML C path.
//!
//! Fixture #69 mechanism shape (named def + recursion), replayed through
//! the current predicate surface with an explicit YES fallback.
//! Forms covered by export: quote, cond, lambda, define, equality, subtraction.

use cml::build::{Observation, compile_and_run};
use cml::semantic_export::{check_digest, parse_export, validate_slice1};

const EXPORT: &str = include_str!("../contracts/mylisp-cml-export.lisp");

/// Real producer digest (`juv4uk/sens` `cml-export` binary output), vendored
/// verbatim as `contracts/mylisp-cml-export.lisp`. Kept as a separate constant
/// rather than read off the file, so a drifted vendor copy fails this test
/// instead of trivially agreeing with itself.
///
/// FNV-1a 64 over the producer's `(forms …)` block. Regenerate by copying
/// `sens-cml-export.contract` from the producer repo; the producer's own
/// `scripts/check-cml-export-contract.sh` proves the digest matches its body.
const EXPECTED_PRODUCER_DIGEST: &str = "c016086d58cbd33b";

#[test]
fn export_slice1_validates() {
    let export = parse_export(EXPORT).expect("parse export");
    validate_slice1(&export).expect("validate slice1");
}

#[test]
fn export_digest_matches_pinned_producer_digest() {
    let export = parse_export(EXPORT).expect("parse export");
    check_digest(&export, EXPECTED_PRODUCER_DIGEST)
        .expect("digest must match the pinned producer run");
}

#[test]
fn export_digest_check_fails_closed_on_drift() {
    let export = parse_export(EXPORT).expect("parse export");
    let result = check_digest(&export, "some-other-digest-entirely");
    assert!(
        result.is_err(),
        "check_digest must fail closed on a real mismatch, not silently pass"
    );
}

#[test]
fn count_down_compiles_and_returns_done() {
    // Small N so the test stays fast; same shape as fixture #69.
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
