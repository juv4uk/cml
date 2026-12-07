//! Точні доменні тотожності SENS для місць виклику CML.
//!
//! ЗАМІНЮЄ `::sens::CoreDomainIdentity`. Той тип був непрозорим 8-бітним
//! байтом: він не ніс ні домену, ні ширини, і його власна документація
//! забороняла підвищувати його до тотожності. Контракт 12 такого носія не має.
//!
//! ТУТ НЕМА ПЕРЕКЛАДУ СЛОТІВ. Кожен макрос приймає домен і точні біти
//! безпосередньо — так, як вони записані в ратифікованій таблиці
//! `lib/domains/dN.lisp` і в `sens-exact-domain-export-v1.tsv`. Числа в
//! дужках — це координата, а не спадковий номер слота.
//!
//! Джерело кожного відображення — `contracts/legacy-slot-map.tsv`, де
//! тотожність зіставлена з рядком експорту ЗА ПОВЕРХНЕЮ. Слоти, чиєї
//! координати на 12.0 не встановлено, тут відсутні навмисно: виклик із ними
//! не скомпілюється, і це правильна відмова, а не вигадана тотожність.

/// Побудувати точну тотожність домену з бітового літерала.
///
/// ```ignore
/// let quote = cml::exact!(D3, 0b001);      // як-є / quote
/// let plus  = cml::exact!(D5, 0b01010);    // додати / plus
/// ```
#[macro_export]
macro_rules! exact {
    (D3, $bits:literal) => {
        ::sens::CoreDomainIdentity::D3(::sens::Bija3::from_word(
            ::sens::Bit3::new($bits).expect("D3 coordinate must fit three bits"),
        ))
    };
    (D4, $bits:literal) => {
        ::sens::CoreDomainIdentity::D4(::sens::CoreD4::from_word(
            ::sens::Bit4::new($bits).expect("D4 coordinate must fit four bits"),
        ))
    };
    (D5, $bits:literal) => {
        ::sens::CoreDomainIdentity::D5(::sens::CoreD5::from_word(
            ::sens::Bit5::new($bits).expect("D5 coordinate must fit five bits"),
        ))
    };
    (D6, $bits:literal) => {
        ::sens::CoreDomainIdentity::D6(::sens::CoreD6::from_word(
            ::sens::Bit6::new($bits).expect("D6 coordinate must fit six bits"),
        ))
    };
    (D8, $bits:literal) => {
        ::sens::CoreDomainIdentity::D8(::sens::CoreD8::from_word(
            ::sens::Bit8::new($bits).expect("D8 coordinate must fit eight bits"),
        ))
    };
    (D9, $bits:literal) => {
        ::sens::CoreDomainIdentity::D9(::sens::CoreD9::from_word(
            ::sens::Bit9::new($bits).expect("D9 coordinate must fit nine bits"),
        ))
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn coordinates_carry_their_domain() {
        use sens::CoreDomainIdentity;

        let quote = crate::exact!(D3, 0b001);
        let plus = crate::exact!(D5, 0b01010);

        assert!(matches!(quote, CoreDomainIdentity::D3(_)));
        assert!(matches!(plus, CoreDomainIdentity::D5(_)));
        assert_ne!(quote, plus);
    }

    #[test]
    fn same_payload_in_different_domains_is_not_the_same_identity() {
        // Ширина є частиною тотожності: D3 001 і D4 0001 — різні координати.
        let three_bit = crate::exact!(D3, 0b001);
        let four_bit = crate::exact!(D4, 0b0001);
        assert_ne!(three_bit, four_bit);
    }
}
