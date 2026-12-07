//! Контракт 5.0 — десятковий розділювач.
//!
//! `12,455` мусить бути тим самим значенням, що `12.455`; крапка й кома
//! рівноправні, експоненційний запис працює з обома.
//!
//! Цей файл закриває прогалину: реалізація з'явилася в `src/parser.rs`
//! комітом ba43ada (2026-09-10), але тесту на неї не було, і
//! `compatibility.lisp` досі казав «comma handling is entirely absent».
//! Твердження було застаріле — тепер воно або підтвердиться цим тестом,
//! або ні.

use cml::ast::Expr;
use cml::parser::parse;

/// Головне твердження контракту: кома й крапка дають те саме значення.
#[test]
fn decimal_comma_equals_dot() {
    for (comma, dot) in [
        ("12,455", "12.455"),
        ("0,5", "0.5"),
        ("-0,25", "-0.25"),
        ("100,0", "100.0"),
    ] {
        assert_eq!(
            parse(comma).expect("comma form should parse"),
            parse(dot).expect("dot form should parse"),
            "контракт 5.0: {comma} мусить дорівнювати {dot}"
        );
    }
}

/// Експоненційний запис працює з комою так само, як з крапкою.
#[test]
fn exponent_notation_accepts_comma() {
    assert_eq!(
        parse("1,5e3").expect("comma with exponent should parse"),
        parse("1.5e3").expect("dot with exponent should parse"),
    );
    assert_eq!(
        parse("1,5e-3").expect("negative exponent should parse"),
        parse("1.5e-3").expect("negative exponent should parse"),
    );
}

/// Форма з комою дає точне раціональне, а не float.
#[test]
fn comma_form_stays_exact() {
    // 0,25 = 1/4; якщо колись з'явиться float-шлях, цей тест його зловить.
    assert_eq!(
        parse("0,25").expect("comma form should parse"),
        parse("1/4").expect("rational should parse"),
    );
}

/// Змішаний запис (і кома, і крапка) НЕ стає числом.
///
/// Парсер на невдалому розборі числа повертає символ, а не помилку
/// (`src/parser.rs`, гілка `Ok(Expr::Symbol(token.text))`). Тому перевіряємо
/// саме те, що токен лишився символом: інакше `1,234.5` мав би два читання.
#[test]
fn mixed_separators_do_not_become_numbers() {
    for token in ["1,234.5", "1.234,5"] {
        let parsed = parse(token).expect("reader accepts any token as a symbol");
        assert_eq!(parsed.len(), 1, "{token} мусить бути одним виразом");
        assert!(
            matches!(parsed[0], Expr::Symbol(_)),
            "{token} не має ставати числом: контракт 5.0 не дозволяє кому й крапку разом"
        );
    }
}
