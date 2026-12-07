//! CML-local carrier for historical eight-bit byte tokens.
//!
//! This module is a migration boundary only. These bits are not a SENS
//! Contract-12 identity, do not carry a domain width, and cannot be promoted
//! to DomainIdentity or CoreDomainIdentity. Current source lowering must use
//! SENS's exact-domain, proof-carrying compiler interface.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct LegacyByteToken(u8);

impl std::fmt::Display for LegacyByteToken {
    /// Preserve the historical eight-bit wire/debug spelling only.
    /// This formats an opaque transport byte; it does not assign a SENS domain.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:08b}", self.0)
    }
}

impl LegacyByteToken {
    /// Construct the old transport byte from exactly eight source bits.
    /// This preserves bytes for legacy serialization only; it grants no role.
    pub const fn from_binary_literal(bits: &str) -> Self {
        let raw = bits.as_bytes();
        if raw.len() != 8 {
            panic!("legacy SID8 transport literal must contain exactly eight bits");
        }

        let mut byte = 0u8;
        let mut index = 0usize;
        while index < raw.len() {
            byte <<= 1;
            match raw[index] {
                b'0' => {}
                b'1' => byte |= 1,
                _ => panic!("legacy SID8 transport literal must contain only 0 or 1"),
            }
            index += 1;
        }
        Self(byte)
    }

    /// Exact historical byte, for compatibility serialization only.
    pub const fn packed_byte(self) -> u8 {
        self.0
    }
}

/// Legacy internal spelling. Not re-exported by SENS.
pub type Sid8 = LegacyByteToken;
/// Legacy internal spelling. Not re-exported by SENS.
pub type Sens8 = LegacyByteToken;

/// Parse a historical byte token without assigning it domain meaning.
#[macro_export]
macro_rules! sid {
    ($bits:literal) => {{ $crate::sens_compat::LegacyByteToken::from_binary_literal(stringify!($bits)) }};
}

/// Historical spelling for the same CML-local byte carrier.
#[macro_export]
macro_rules! sens {
    ($bits:literal) => {{ $crate::sens_compat::LegacyByteToken::from_binary_literal(stringify!($bits)) }};
}

#[cfg(test)]
mod tests {
    use super::LegacyByteToken;

    #[test]
    fn historical_macros_preserve_exact_bits_without_domain_promotion() {
        let sid = crate::sid!(01011001);
        let sens = crate::sens!(01011001);
        assert_eq!(sid.packed_byte(), 0b01011001);
        assert_eq!(sid.to_string(), "01011001");
        assert_eq!(sid, sens);
        assert_eq!(
            LegacyByteToken::from_binary_literal("00000001").packed_byte(),
            1
        );
    }

    #[test]
    #[should_panic(expected = "exactly eight bits")]
    fn rejects_wrong_width_in_legacy_literal() {
        let _ = LegacyByteToken::from_binary_literal("001");
    }

    #[test]
    #[should_panic(expected = "only 0 or 1")]
    fn rejects_non_binary_legacy_literal() {
        let _ = LegacyByteToken::from_binary_literal("0000000x");
    }
}
