use wsm_os_target::{BoxedKind, BoxedPredicateBit, ErrorCode, PREDICATE_BIT_BITS, Tag};

const EXPECTED_TARGET_ABI_REVISION: &str = "a4b6c44f59385dce3b3fdef6e40847fb42798ed1";
const EXPECTED_TARGET_ABI_PROJECTION_SHA256: &str =
    "ca9eab483faac8a09ff05adfe547b93e03580e1c78ee896c698ea2453e375ed5";
const CARGO_MANIFEST: &str = include_str!("../Cargo.toml");
const CARGO_LOCK: &str = include_str!("../Cargo.lock");
const REPLAY_WORKFLOW: &str =
    include_str!("../.github/workflows/contract12-d1-v11-replay.yml");

#[test]
fn pinned_target_abi_is_contract12_v11_authority() {
    assert_eq!(wsm_os_target::CONTRACT_SCHEMA, "wsm-os-target-v1");
    assert_eq!(wsm_os_target::CONTRACT_VERSION, 11);
    assert_eq!(Tag::Boxed as u8, 7);
    assert_eq!(BoxedKind::PredicateBit as u8, 5);
    assert_eq!(PREDICATE_BIT_BITS, 1);
    assert_eq!(ErrorCode::NumericOverflow as u32, 5);

    let bit0 = BoxedPredicateBit::new(0).expect("v11 admits exact bit 0");
    let bit1 = BoxedPredicateBit::new(1).expect("v11 admits exact bit 1");
    assert_eq!(bit0.kind, BoxedKind::PredicateBit);
    assert_eq!(bit1.kind, BoxedKind::PredicateBit);
    assert_eq!(bit0.exact_bit(), 0);
    assert_eq!(bit1.exact_bit(), 1);
    assert_eq!(BoxedPredicateBit::new(2), None);

    for required in [
        "wsm_rational_new",
        "wsm_rational_numerator",
        "wsm_rational_denominator",
        "wsm_predicate_bit_0",
        "wsm_predicate_bit_1",
        "wsm_predicate_bit_bits",
        "wsm_atom_predicate_bit",
        "wsm_eq_predicate_bit",
    ] {
        assert!(
            wsm_os_target::RUNTIME_IMPORTS.contains(&required),
            "pinned target ABI omitted required representation import: {required}"
        );
    }

    for retired in ["wsm_atom", "wsm_eq", "wsm_sid8_new", "wsm_sid8_bits"] {
        assert!(
            !wsm_os_target::RUNTIME_IMPORTS.contains(&retired),
            "retired import remains active in target ABI v11: {retired}"
        );
    }

    assert!(
        wsm_os_target::CONTRACT_PROJECTION.contains("(version . 11)"),
        "pinned projection must name target ABI v11"
    );
    assert!(
        wsm_os_target::CONTRACT_PROJECTION.contains("(semantics . sens-contract-12)"),
        "target ABI must identify SENS Contract 12.0 as semantic authority"
    );
    assert!(
        wsm_os_target::CONTRACT_PROJECTION
            .contains("juv4uk/sens:contracts/language-contract-12.lisp"),
        "projection must point at the normative SENS Contract 12.0 file"
    );
    assert!(
        wsm_os_target::CONTRACT_PROJECTION.contains("(numeric-overflow . 5)"),
        "pinned projection omitted NumericOverflow=5"
    );
    assert!(
        wsm_os_target::CONTRACT_PROJECTION.contains("predicate-bit"),
        "pinned projection omitted PredicateBit representation"
    );
}

#[test]
fn target_abi_revision_and_projection_digest_are_pinned_across_build_and_replay() {
    assert!(CARGO_MANIFEST.contains(EXPECTED_TARGET_ABI_REVISION));
    assert!(CARGO_LOCK.contains(EXPECTED_TARGET_ABI_REVISION));
    assert!(REPLAY_WORKFLOW.contains(EXPECTED_TARGET_ABI_REVISION));

    let projection_digest = sens::sha256_source(wsm_os_target::CONTRACT_PROJECTION.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    assert_eq!(projection_digest, EXPECTED_TARGET_ABI_PROJECTION_SHA256);
}
