//! Два джерела правди не мають розходитися.
//!
//! `capability-matrix.lisp` — авторитет для CI-гейтів і per-backend контрактів.
//! `compatibility.lisp` — другорядний, але його читають люди й тести.
//!
//! У грудні 2026 ці файли розійшлися на три місяці: `compatibility.lisp`
//! заявляв Contract 5.0 і 6.0 як «not implemented», тоді як код і тести вже
//! існували. Ніщо цього не ловило, бо кожен файл перевірявся окремо.
//!
//! Цей тест ловить саме розходження, а не правильність кожного файлу.

use std::fs;

fn read(name: &str) -> String {
    let alt = name.replace(".lisp", ".my");
    for candidate in [name, alt.as_str()] {
        if let Ok(text) = fs::read_to_string(candidate) {
            return text;
        }
    }
    panic!("{name} не знайдено (перевірено також {alt})");
}

/// Витягує пару (MAJOR MINOR) після маркера виду `(global-contract . (`.
fn pair_after(text: &str, marker: &str) -> (u32, u32) {
    let idx = text
        .find(marker)
        .unwrap_or_else(|| panic!("маркер `{marker}` не знайдено"));
    let rest = &text[idx + marker.len()..];
    let end = rest
        .find(')')
        .unwrap_or_else(|| panic!("пара після `{marker}` не закрита"));
    let nums: Vec<u32> = rest[..end]
        .split_whitespace()
        .filter_map(|t| t.parse().ok())
        .collect();
    assert!(
        nums.len() >= 2,
        "очікувалась пара (MAJOR MINOR) після `{marker}`, отримано {:?}",
        &rest[..end]
    );
    (nums[0], nums[1])
}

/// Глобальне число мусить бути однаковим в обох файлах.
#[test]
fn global_contract_matches_between_matrix_and_compatibility() {
    let matrix = read("capability-matrix.lisp");
    let compat = read("compatibility.lisp");

    let from_matrix = pair_after(&matrix, "(global-contract . (");
    let from_compat = pair_after(&compat, "(contract . (");

    assert_eq!(
        from_matrix, from_compat,
        "capability-matrix каже {from_matrix:?}, а compatibility — {from_compat:?}. \
         Два джерела правди розійшлися: виправте другорядний файл, а не число."
    );
}

/// Якщо матриця каже, що C-бекенд підтримує річ, compatibility не має
/// заявляти її як `unsupported` без пояснення.
#[test]
fn compatibility_does_not_contradict_matrix_on_named_errors() {
    let matrix = read("capability-matrix.lisp");
    let compat = read("compatibility.lisp");

    // Матриця фіксує, що C-бекенд реалізує Contract 3.0 названі помилки.
    let c_backend_claims_named_errors = matrix.contains("Contract 3.0 named errors");

    if c_backend_claims_named_errors {
        // Тоді 3.0 у compatibility не може бути голим `unsupported`.
        let idx = compat
            .find("contract-3.0-gap")
            .expect("contract-3.0-gap мусить існувати");
        let window = &compat[idx..idx.saturating_add(400).min(compat.len())];
        let status_idx = window
            .find("(status . ")
            .expect("contract-3.0-gap без status");
        let rest = &window[status_idx + "(status . ".len()..];
        let status = rest[..rest.find(')').expect("status не закритий")].trim();

        assert!(
            status != "unsupported",
            "матриця каже, що C-бекенд реалізує названі помилки Contract 3.0, \
             а compatibility заявляє `{status}` — це те саме розходження, \
             через яке 5.0 і 6.0 три місяці значилися нереалізованими"
        );
    }
}
