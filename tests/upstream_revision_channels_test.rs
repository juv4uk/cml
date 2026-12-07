use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn quoted_field(text: &str, name: &str) -> Option<String> {
    let marker = format!("({name} . \"");
    let tail = text.split_once(&marker)?.1;
    Some(tail.split_once("\")")?.0.to_string())
}

fn head(path: &Path) -> String {
    let output = Command::new("git")
        .arg("-c")
        .arg(format!("safe.directory={}", path.display()))
        .arg("-C")
        .arg(path)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git should be available for upstream revision-channel checks");
    assert!(
        output.status.success(),
        "git rev-parse failed for {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git SHA should be UTF-8")
        .trim()
        .to_owned()
}

fn sibling(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("cml should have a parent directory")
        .join(name)
}

#[test]
fn upstream_revision_channels_are_explicit_and_checkout_aligned() {
    let manifest = fs::read_to_string("upstream-revisions.lisp")
        .expect("#84 requires machine-readable upstream-revisions.lisp");

    assert!(
        manifest.contains("(kind . cml-upstream-revision-channels)"),
        "#84 revision manifest must declare its kind"
    );
    assert!(
        manifest.contains("(repository . \"juv4uk/sens\")"),
        "#310 active upstream revision channels must follow the renamed juv4uk/sens repository"
    );
    assert!(
        manifest.contains("(supported-pin-source . external/sens-gitlink)"),
        "#84 supported-pin must be the checked-in external/sens gitlink"
    );
    assert!(
        manifest.contains("(observed-current-source . exact-github-commit)"),
        "#84 observed-current must be an exact reproducible upstream commit"
    );

    let supported = quoted_field(&manifest, "supported-pin-sha")
        .expect("#84 manifest must declare supported-pin-sha");
    let observed = quoted_field(&manifest, "observed-current-sha")
        .expect("#84 manifest must declare observed-current-sha");
    assert_eq!(
        supported.len(),
        40,
        "supported-pin-sha must be a full git SHA"
    );
    assert_eq!(
        observed.len(),
        40,
        "observed-current-sha must be a full git SHA"
    );

    let gitmodules = fs::read_to_string(".gitmodules")
        .expect("#310 requires the active upstream submodule declaration");
    assert!(
        gitmodules.contains("url = https://github.com/juv4uk/sens.git"),
        "#310 external/sens may remain the local path, but its fetch URL must be juv4uk/sens"
    );
    assert!(
        !gitmodules.contains("github.com/juv4uk/my-lisp"),
        "#310 the retired repository URL must not remain active in .gitmodules"
    );

    let supported_checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("external/sens");
    assert_eq!(
        head(&supported_checkout),
        supported,
        "#84 supported-pin declaration must match the external/sens gitlink checkout"
    );

    let observed_checkout = sibling("sens");
    assert_eq!(
        head(&observed_checkout),
        observed,
        "#84 CI sibling my-lisp checkout must be the declared observed-current revision"
    );

    let compatibility =
        fs::read_to_string("compatibility.lisp").expect("compatibility.lisp should be readable");
    let observed_authority_sha = format!("(observed-sens-sha . \"{observed}\")");
    assert!(
        compatibility.contains(&observed_authority_sha),
        "compatibility.lisp observed SENS SHA must match upstream-revisions.lisp",
    );
    assert!(
        compatibility.contains("(supported-revision-channel . supported-pin)"),
        "#84 compatibility must consume the canonical supported-pin channel"
    );
    assert!(
        compatibility.contains("(observed-revision-channel . observed-current)"),
        "#84 compatibility must consume the canonical observed-current channel"
    );
}

#[test]
fn ci_resolves_active_my_lisp_revisions_from_the_channel_manifest() {
    let workflow =
        fs::read_to_string(".github/workflows/ci.yml").expect("CI workflow should be readable");
    assert!(
        workflow.contains("upstream-revisions.lisp"),
        "#84 CI must resolve revision channels from the canonical manifest"
    );
    assert!(
        workflow.contains("steps.upstream_revisions.outputs.observed_current_sha"),
        "#84 observed-current checkout must consume the manifest-derived CI output"
    );
    assert!(
        !workflow.contains("d4ad7e7c7717a610599875ffb90123b713ac05c7"),
        "#84 old frozen sibling SHA must not remain an active CI pin"
    );

    let focused_export_workflow = fs::read_to_string(
        ".github/workflows/issue-620-sens-export-consumer.yml",
    )
    .expect("focused SENS compiler-export workflow should be readable");
    assert!(
        focused_export_workflow.contains("pin=\"$(git -C external/sens rev-parse HEAD)\"")
            && focused_export_workflow.contains("(build-source-sha . \\\"$pin\\\")")
            && focused_export_workflow.contains("(supported-pin-sha . \\\"$pin\\\")"),
        "focused compiler-export gate must validate the exact build-source/supported gitlink",
    );
    assert!(
        focused_export_workflow.contains(r#"\(observed-current-sha \. "[0-9a-f]{40}"\)"#),
        "observed-current must remain a separate exact SHA channel",
    );
    assert!(
        !focused_export_workflow.contains("f2e7797283c8dfc2aa67935a02b3735a8290041f"),
        "focused compiler-export gate must not retain the retired hard-coded SENS pin",
    );

    let revision_test = fs::read_to_string("tests/revision_contract_test.rs")
        .expect("revision contract test should be readable");
    assert!(
        !revision_test.contains("const MY_LISP_SHA"),
        "#84 revision contract test must not own a second my-lisp SHA constant"
    );

    let hosted_workflow = fs::read_to_string(".github/workflows/ci-hosted.yml")
        .expect("manual hosted workflow should be readable");
    assert!(
        hosted_workflow.contains("steps.revisions.outputs.supported_pin_sha")
            && hosted_workflow.contains("path: sens-supported")
            && hosted_workflow.contains("--sens-dir ../sens-supported"),
        "Contract 11.8 oracle evidence must come from the explicit supported-pin checkout"
    );
}

#[test]
fn every_upstream_workload_names_its_observed_current_channel_and_exact_revision() {
    let workloads = fs::read_to_string("benchmarks/upstream-workloads.lisp")
        .expect("upstream workload manifest should be readable");

    let records = workloads.matches("(kind . cml-upstream-workload)").count();
    let channels = workloads
        .matches("(upstream-channel . observed-current)")
        .count();
    let exact_refs = workloads.matches("(upstream-ref . \"").count()
        + workloads.matches("(observed-ref . \"").count();

    assert!(
        records > 0,
        "expected at least one upstream workload record"
    );
    assert_eq!(
        channels, records,
        "#84 every #80 workload record must name upstream-channel=observed-current"
    );
    assert_eq!(
        exact_refs, records,
        "#84 every #80 workload record must retain an exact upstream revision"
    );
}

#[test]
fn exact_rational_authority_witness_declares_supported_pin_channel() {
    let witness = fs::read_to_string("tests/exact_rational_upstream_authority_test.rs")
        .expect("exact-rational upstream authority witness should be readable");
    assert!(
        witness.contains("upstream-channel: supported-pin"),
        "#84 #105/#123 authority witness must state that it consumes supported-pin evidence"
    );
}

#[test]
fn observed_current_exposes_new_math_witness_without_promoting_supported_pin() {
    let observed_fixture = sibling("sens").join("tests/fixtures/mathematical-result-v1.lisp");

    // Channel separation must survive future convergence: supported-pin may
    // eventually gain this fixture without invalidating #84. The invariant
    // here is only that observed-current exposes the authoritative witness.
    let observed = fs::read_to_string(&observed_fixture).unwrap_or_else(|error| {
        panic!(
            "#84 observed-current must expose {} for #105 without moving supported-pin: {error}",
            observed_fixture.display()
        )
    });
    assert!(
        observed.contains("(expr . \"(додати 1/3 1/6)\")"),
        "#84 observed-current must expose the authoritative exact-rational sum witness"
    );
}

#[test]
fn historical_reader_contract_workflow_is_not_an_active_my_lisp_channel() {
    let workflow = fs::read_to_string(".github/workflows/reader-contract-4.yml")
        .expect("Reader Contract 4 workflow should be readable");

    assert!(
        workflow.contains("submodules: true"),
        "#84 Reader Contract 4 must initialize the supported-pin submodule required by Cargo"
    );
    assert!(
        !workflow.contains("repository: juv4uk/sens"),
        "#84 Reader Contract 4 historical evidence must not create a third active my-lisp checkout"
    );
    assert!(
        !workflow.contains("compatibility_my_contract_version_matches_language_contract_my"),
        "#84 historical Reader Contract 4 workflow must not drive active revision-channel compatibility"
    );
}

#[test]
fn historical_utf8_profile_snapshot_does_not_masquerade_as_observed_current() {
    let workflow = fs::read_to_string(".github/workflows/issue-79-observed-utf8-stage-profile.yml")
        .expect("issue-79 profile workflow should be readable");
    let probe = fs::read_to_string("benchmarks/observed-my-lisp-utf8-stage-probe/src/main.rs")
        .expect("issue-79 probe should be readable");

    assert!(
        workflow.contains("MY_LISP_HISTORICAL_WORKLOAD_SHA"),
        "#84 fixed #79 benchmark revision must be classified as historical workload evidence"
    );
    assert!(
        workflow.contains("upstream_channel=historical-workload-snapshot"),
        "#84 #79 workflow output must not call a fixed historical SHA observed-current"
    );
    assert!(
        probe.contains("(upstream-channel . historical-workload-snapshot)"),
        "#84 #79 probe record must classify its fixed revision as historical workload snapshot"
    );
    assert!(
        probe.contains("MY_LISP_HISTORICAL_WORKLOAD_SHA"),
        "#84 #79 probe must emit the exact historical workload SHA supplied by its workflow"
    );
    assert!(
        probe.contains("(kind . cml-historical-my-lisp-utf8-stage-profile)"),
        "#84 #79 probe record kind must not masquerade as active observed-current evidence"
    );
}
