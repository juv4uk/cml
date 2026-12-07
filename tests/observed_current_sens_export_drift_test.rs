use cml::sens_compiler_export::{
    CompilerExportError, parse_compiler_export, verify_exported_request,
};
use cml::sens_domain_bridge::BridgeError;
use cml::sens_rich_bridge::RichBridgeError;
use std::fs;

const CANDIDATE_SENS_SHA: &str = "d64a9bbee6f6b92289ec4e6bfe62307177e1b1ef";

#[test]
#[ignore = "requires the exact observed-current SENS export supplied by its dedicated CI workflow"]
fn candidate_contract_12_export_parses_but_cannot_be_admitted_against_the_11_8_pin() {
    let export_path = std::env::var("CML_OBSERVED_CURRENT_COMPILER_EXPORT")
        .expect("workflow must provide the exact observed-current SENS compiler export");
    let text =
        fs::read_to_string(export_path).expect("observed-current compiler export must be readable");
    let requests = parse_compiler_export(&text)
        .expect("candidate SENS compiler-semantic-input/1 must parse");

    assert_eq!(
        requests.len(),
        9,
        "the candidate producer corpus is nine rows"
    );

    let mut d3 = 0usize;
    let mut d4 = 0usize;

    for request in requests {
        assert_eq!(request.provenance.repository, "juv4uk/sens");
        assert_eq!(
            request.provenance.revision, CANDIDATE_SENS_SHA,
            "the export must identify the exact observed-current commit"
        );
        assert_eq!(
            request.provenance.language_contract_version, "12.0",
            "the observed producer must declare SENS Contract 12.0"
        );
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
            other => panic!("unexpected observed compiler identity: {other:?}"),
        }

        // Current producer parsing is not production admission. The build pin
        // remains SENS 11.8, so 12.0 provenance/digests must fail closed.
        let admission = verify_exported_request(request);
        assert!(
            matches!(
                admission,
                Err(CompilerExportError::CompilerNucleusDigestMismatch)
                    | Err(CompilerExportError::Verification(
                        RichBridgeError::Authority(BridgeError::StaleAuthorityRevision)
                    ))
            ),
            "Contract 12.0 observed-current export must remain fail-closed against the 11.8 build pin"
        );
    }

    assert_eq!(
        d3, 7,
        "the observed compiler corpus has seven D3 identities"
    );
    assert_eq!(d4, 2, "the observed compiler corpus has two D4 identities");
}
