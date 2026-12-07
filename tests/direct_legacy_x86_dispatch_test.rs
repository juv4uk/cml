use cml::parser;

/// Contract 12.0 відхиляє спадковий восьмибітний токен **у читачі**, до
/// побудови AST. Раніше він доходив до бекенду й падав там
/// (`LegacyIdentityForbidden`). Обидві межі fail-closed; тепер межа раніша,
/// тому цей хелпер фіксує саме її.
fn legacy_call_is_rejected_at_read(source: &str) {
    let error = parser::parse(source)
        .err()
        .expect("Contract 12.0 must reject a retired eight-bit SID token in the reader");
    let message = error.to_string();
    assert!(
        message.contains("retired eight-bit SID token"),
        "rejection must name the retired SID surface, got: {message}"
    );
}

#[test]
fn legacy_car_sid_call_is_rejected_before_machine_code_emission() {
    legacy_call_is_rejected_at_read("(00000101 (quote (A B)))");
}

#[test]
fn legacy_cons_sid_call_is_rejected_before_machine_code_emission() {
    legacy_call_is_rejected_at_read("(00000100 (quote A) (quote B))");
}

#[test]
fn unknown_legacy_sid_call_is_rejected_without_name_fallback() {
    legacy_call_is_rejected_at_read("(11111111 (quote A))");
}
