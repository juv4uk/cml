use std::process::Command;

#[test]
fn current_pair_mechanism_emits_the_third_generic_symbol_id() {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "emit-wsm-os-observer"])
        .output()
        .expect("current x86 observer example must execute");
    assert!(
        output.status.success(),
        "example failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let assembly = String::from_utf8(output.stdout).expect("assembly UTF-8");
    assert!(
        assembly.contains("movabsq $28, %rax"),
        "C must be encoded as the third generic symbol id; generated assembly:\n{assembly}"
    );
    assert!(assembly.contains("call wsm_cons"));
    assert!(!assembly.contains("call wsm_atom\n"));
    assert!(!assembly.contains("call wsm_eq\n"));
}
