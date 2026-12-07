use cml::sens_compiler_export::{parse_compiler_export, verify_exported_request};
use std::collections::BTreeSet;
use std::fs;

const PINNED_SENS_SHA: &str = "a1438816cd3fa4490e592a69dcc2b9084f68d960";

#[test]
#[ignore = "requires the exact pinned SENS compiler export supplied by its dedicated CI workflow"]
fn pinned_contract_12_export_parses_and_is_admitted_against_the_exact_pin() {
    let export_path = std::env::var("CML_PINNED_SENS_COMPILER_EXPORT")
        .expect("workflow must provide the exact pinned SENS compiler export");
    let text =
        fs::read_to_string(export_path).expect("pinned SENS compiler export must be readable");
    let requests =
        parse_compiler_export(&text).expect("pinned SENS compiler-semantic-input/1 must parse");

    assert_eq!(requests.len(), 9, "the pinned producer corpus is nine rows");

    let mut d3 = 0usize;
    let mut d4 = 0usize;
    let mut mechanisms = BTreeSet::new();

    for request in requests {
        assert_eq!(request.provenance.repository, "juv4uk/sens");
        assert_eq!(
            request.provenance.revision, PINNED_SENS_SHA,
            "the export must identify the exact build-source/supported-pin commit"
        );
        assert_eq!(
            request.provenance.language_contract_version, "12.0",
            "the pinned producer must declare SENS Contract 12.0"
        );
        assert_eq!(
            request.provenance.authority_path, "language-contract.lisp",
            "the exported authority must be the exact pinned root authority"
        );
        assert_eq!(request.provenance.authority_sha256.len(), 64);
        assert!(
            !request.law_ref.is_empty(),
            "SENS law reference is required"
        );
        assert!(
            !request.proof_ref.is_empty(),
            "SENS proof reference is required"
        );
        assert_eq!(
            request.compiler_nucleus_sha256.len(),
            64,
            "the SENS producer must carry the compiler nucleus digest"
        );

        match request.identity {
            sens::DomainIdentity::D3(_) => d3 += 1,
            sens::DomainIdentity::D4(_) => d4 += 1,
            other => panic!("unexpected compiler identity: {other:?}"),
        }

        let verified = verify_exported_request(request)
            .expect("the exact pinned SENS authority, law, proof, and compiler nucleus must admit");
        assert_eq!(verified.provenance().revision, PINNED_SENS_SHA);
        assert_eq!(verified.provenance().language_contract_version, "12.0");
        mechanisms.insert(verified.mechanism_ref().as_str().to_string());
    }

    assert_eq!(d3, 7, "the pinned compiler corpus has seven D3 identities");
    assert_eq!(d4, 2, "the pinned compiler corpus has two D4 identities");
    assert_eq!(
        mechanisms.len(),
        9,
        "each of the nine SENS-authorized roles must reach a distinct CML-private mechanism"
    );
}
