//! CML-CONTRACT-SCOPE-REALIGN-M1 + CML-AUTO-CHECK-CONTRACT-VERSION-CLAIM
//!
//! Fail-closed guard: the global language contract claim in compatibility.my
//! must stay (2 0) until an explicit, evidence-backed claim upgrade. Partial
//! higher-contract features are allowed only when their status tokens contain
//! "partial" (or are explicitly subset-supported like reader 4.0) and never
//! silently imply a raised global claim.
//!
//! Secondary authority: claim-authority.my is merged when present so partial
//! status can land before the full compatibility.my rewrite is pushed.

use std::fs;
use std::path::PathBuf;

fn compatibility_path() -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("compatibility.lisp");
    if p.exists() {
        p
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("compatibility.my")
    }
}

fn load_compat() -> String {
    let main = fs::read_to_string(compatibility_path()).expect("compatibility contract must exist");
    let authority_lisp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("claim-authority.lisp");
    let authority = if authority_lisp.exists() {
        authority_lisp
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("claim-authority.my")
    };
    if let Ok(extra) = fs::read_to_string(&authority) {
        format!("{main}\n{extra}")
    } else {
        main
    }
}

fn parse_global_contract(text: &str) -> (u32, u32) {
    if let Some(idx) = text.find("(global-contract . (") {
        let rest = &text[idx + "(global-contract . (".len()..];
        return parse_pair(rest);
    }
    let lang = text
        .find("(language .")
        .expect("compatibility.my must contain (language .");
    let after = &text[lang..];
    let marker = "(contract . (";
    let cidx = after
        .find(marker)
        .expect("language section must contain (contract . (N M))");
    parse_pair(&after[cidx + marker.len()..])
}

fn parse_pair(rest: &str) -> (u32, u32) {
    let end = rest.find(')').expect("closing paren for contract pair");
    let nums: Vec<u32> = rest[..end]
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();
    assert!(
        nums.len() >= 2,
        "expected (MAJOR MINOR) contract pair, got {:?}",
        &rest[..end]
    );
    (nums[0], nums[1])
}

fn parse_observed_upstream(text: &str) -> (u32, u32) {
    let marker = "(observed-upstream-contract . (";
    // ВАЖЛИВО: файли зливаються як `compatibility + "\n" + claim-authority`, і
    // маркер є в обох. Пошук першого входження завжди повертав compatibility,
    // тож застаріле значення в claim-authority було невидимим — саме так
    // (observed-upstream-contract . (9 0)) прожило три minor-версії.
    // Тепер читаємо ВСІ входження й вимагаємо згоди.
    let mut pairs = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = text[cursor..].find(marker) {
        let at = cursor + rel + marker.len();
        pairs.push(parse_pair(&text[at..]));
        cursor = at;
    }
    assert!(
        !pairs.is_empty(),
        "observed-upstream-contract must be recorded"
    );
    let first = pairs[0];
    for pair in &pairs {
        assert_eq!(
            *pair, first,
            "observed-upstream-contract розійшовся між файлами: {pairs:?}.              Другорядний файл мусить називати те саме, що й основний."
        );
    }
    first
}

#[test]
fn global_language_contract_claim_is_2_0() {
    let text = load_compat();
    let (major, minor) = parse_global_contract(&text);
    assert_eq!(
        (major, minor),
        (2, 0),
        "global claim must remain (2 0) until an explicit upgrade with multi-backend evidence"
    );
}

#[test]
fn observed_upstream_is_at_least_claimed() {
    let text = load_compat();
    let claimed = parse_global_contract(&text);
    let observed = parse_observed_upstream(&text);
    assert!(
        observed >= claimed,
        "observed-upstream-contract {observed:?} must be >= claimed {claimed:?}"
    );
}

#[test]
fn higher_contract_gap_entries_are_not_full_claims() {
    let text = load_compat();
    for (label, forbidden_full) in [
        ("contract-3.0-gap", true),
        ("contract-5.0-decimal-separator", true),
        ("contract-6.0-canon-reservation", true),
    ] {
        let idx = text
            .find(label)
            .unwrap_or_else(|| panic!("missing gap entry {label}"));
        let window = &text[idx..idx.saturating_add(400).min(text.len())];
        let status_idx = window
            .find("(status . ")
            .unwrap_or_else(|| panic!("{label} missing status"));
        let status_rest = &window[status_idx + "(status . ".len()..];
        let end = status_rest
            .find(')')
            .unwrap_or_else(|| panic!("{label} status unclosed"));
        let status = status_rest[..end].trim();
        if forbidden_full {
            assert!(
                status.contains("partial") || status == "unsupported" || status.contains("subset"),
                "{label} status `{status}` must remain partial/unsupported/subset — \
                 a bare full claim would silently raise authority past global 2.0"
            );
        }
    }
}

#[test]
fn claim_authority_block_is_present() {
    let text = load_compat();
    assert!(
        text.contains("claim-authority"),
        "compatibility.my or claim-authority.my must declare claim-authority"
    );
    assert!(
        text.contains("partial-features-do-not-raise-claim"),
        "claim-authority must state partial-features-do-not-raise-claim"
    );
    assert!(
        text.contains("tests/contract_claim_authority_test.rs"),
        "claim-authority must point at this enforcing test"
    );
}
