//! Тимчасовий byte-SID compatibility layer для збірного pin SENS 11.8.
//!
//! Це НЕ реалізація SENS Contract 12 і НЕ доменна тотожність.
//! Старі frontends/IR CML ще переносять восьмибітний transport identity; до
//! завершення міграції зберігаємо його точне значення без вигаданого mapping.
//! Contract-12 reader/backend не мають трактувати цей тип як semantic authority,
//! callable role або дозвіл на dispatch. Поточна межа лишається fail-closed.

/// Historical byte carrier, kept only while the pinned CML 11.8 paths migrate.
pub type Sid8 = sens::Sens8;

/// Historical spelling retained for call sites during the same migration.
pub type Sens8 = sens::Sens8;

/// Preserve the exact eight source bits. No byte-to-domain remapping occurs here.
#[macro_export]
macro_rules! sid {
    ($bits:literal) => {{ sens::sens!($bits) }};
}

/// Preserve the exact eight source bits. This is not a Contract-12 identity constructor.
#[macro_export]
macro_rules! sens {
    ($bits:literal) => {{ sens::sens!($bits) }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_sid_macro_preserves_the_exact_eight_bit_carrier() {
        // #[macro_export] places this macro at the crate root, not in this module.
        let identity = crate::sid!(01011001);
        assert_eq!(identity.packed_byte(), 0b01011001);
        assert_eq!(identity, sens::sens!(01011001));
    }
}
