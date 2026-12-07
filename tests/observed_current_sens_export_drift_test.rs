use cml::sens_compiler_export::{
    CompilerExportError, parse_compiler_export, verify_exported_request,
};
use std::collections::BTreeSet;
use std::fs;

const OBSERVED_CURRENT_SENS_SHA: &str = "229ebbe06e8ea04b2d2bca485eda1b680c331f1b";

// УВАГА: константа нижче мусить дорівнювати `observed-current-sha` з
// `upstream-revisions.lisp`, а НЕ production-піну.
//
// Історія помилки: після порту (`f6ede47`) production пін став `a1438816`, і
// хтось оновив цю константу до того ж значення. Але `observed-current-sha` у
// маніфесті — `229ebbe0`, інший. Зі старою константою тест порівнював би
// ревізію експорту з production-піном замість observed-current і перевіряв би
// не те, що треба.
//
// Дрейф, який цей тест ловить, існує: observed `229ebbe0` != supported `a1438816`.
#[test]
#[ignore = "requires the exact observed-current SENS compiler export supplied by its dedicated CI workflow"]
fn observed_current_contract_12_export_parses_but_is_not_admitted_when_pinned_nucleus_digest_differs() {
    let export_path = std::env::var("CML_OBSERVED_CURRENT_SENS_COMPILER_EXPORT")
        .expect("workflow must provide the exact observed-current SENS compiler export");
    let text = fs::read_to_string(export_path)
        .expect("observed-current SENS compiler export must be readable");
    let requests = parse_compiler_export(&text)
        .expect("observed-current compiler-semantic-input/1 must parse");

    assert_eq!(
        requests.len(),
        9,
        "the observed-current producer corpus is nine rows"
    );

    let mut d3 = 0usize;
    let mut d4 = 0usize;
    let mut roles = BTreeSet::new();

    for request in requests {
        assert_eq!(request.provenance.repository, "juv4uk/sens");
        assert_eq!(
            request.provenance.revision, OBSERVED_CURRENT_SENS_SHA,
            "the export must identify the exact observed-current commit"
        );
        assert_eq!(
            request.provenance.language_contract_version, "12.0",
            "the observed-current producer must declare SENS Contract 12.0"
        );
        assert_eq!(
            request.provenance.authority_path, "language-contract.lisp",
            "the export must identify the exact SENS authority file"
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
            other => panic!("unexpected observed-current compiler identity: {other:?}"),
        }
        roles.insert(format!("{:?}", request.lowering_role));

        let error = verify_exported_request(request).expect_err(
            "Contract-12 observed-current export must not be admitted by the 11.8 production pin",
        );
        assert_eq!(
            error,
            CompilerExportError::CompilerNucleusDigestMismatch,
            "the 12.0 compiler nucleus must remain isolated from the checked-in 11.8 nucleus"
        );
    }

    assert_eq!(
        d3, 7,
        "the observed-current compiler corpus has seven D3 identities"
    );
    assert_eq!(
        d4, 2,
        "the observed-current compiler corpus has two D4 identities"
    );
    assert_eq!(
        roles.len(),
        9,
        "all nine SENS-derived roles must be preserved by transport even while production admission remains blocked"
    );
}
