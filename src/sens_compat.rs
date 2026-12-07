//! Сумісний шар для переходу на SENS Contract 12.0.
//!
//! У 12.0 видалено макроси `crate::sid!`/`sens::sens!` і типи `Sid8`/`Sens8`.
//! Замість 203 правок у місцях виклику цей модуль дає ті самі імена поверх
//! нової API. Місця виклику міняють лише шлях імпорту:
//!
//!     use crate::sens_compat::{sid, Sid8};
//!     sid!(00001100)   // -> CoreDomainIdentity::D5(01010)
//!
//! ЧОМУ ЦЕ НЕ `sed`. `Sid8` був ПЛОСКИМ номером 0…255, а `CoreDomainIdentity` —
//! це (ширина, біти). Числа збігаються випадково: `car` = слот 5, але D3 `100` = 4.
//! Кожна гілка нижче — явне твердження про координату, звірене з `lib/domains/dN.lisp`.
//!
//! НЕ ВКРИТО (навмисно, fail-closed): `00011100` equalp?, `00001010` defmacro.
//! Їхні координати на 12.0 не встановлені — виклик мусить відмовляти на етапі
//! компіляції, а не отримувати вигадану тотожність.

/// Сумісний псевдонім: старий тип-носій тепер є точною доменною тотожністю.
pub type Sid8 = sens::CoreDomainIdentity;
/// Те саме для `sens!`-форми.
pub type Sens8 = sens::CoreDomainIdentity;

/// Точна доменна тотожність для спадкового 8-бітного літерала.
///
/// Літерали, чиєї координати на Contract 12.0 не встановлено, навмисно не мають
/// гілки — виклик із ними не скомпілюється, і це правильно.
#[macro_export]
macro_rules! sid {
    (00000001) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b001).unwrap()))
    };
    (00000010) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()))
    };
    (00000011) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap()))
    };
    (00000100) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap()))
    };
    (00000101) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap()))
    };
    (00000110) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap()))
    };
    (00000111) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b110).unwrap()))
    };
    (00001000) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0010).unwrap()))
    };
    (00001001) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
    };
    (00001011) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
    };
    (00001100) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap()))
    };
    (00001101) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap()))
    };
    (00001110) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10110).unwrap()))
    };
    (00001111) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b11110110).unwrap()))
    };
    (00010011) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b010100).unwrap()))
    };
    (00010100) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10111).unwrap()))
    };
    (00010101) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b00001110).unwrap()))
    };
    (00011010) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11010).unwrap()))
    };
    (00011011) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11011).unwrap()))
    };
    (00011101) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110100).unwrap()))
    };
    (00011110) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110110).unwrap()))
    };
    (00100010) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b11110111).unwrap()))
    };
    (00100111) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))
    };
    (00110011) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap()))
    };
    (00110100) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap()))
    };
    (00110101) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap()))
    };
    (00110110) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap()))
    };
    (00110111) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101000).unwrap()))
    };
    (00111000) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101001).unwrap()))
    };
    (00111001) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101110).unwrap()))
    };
    (01011001) => {
        sens::CoreDomainIdentity::D9(sens::CoreD9::from_word(sens::Bit9::new(0b110011111).unwrap()))
    };
    (10011101) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b001001).unwrap()))
    };
}

/// Те саме, що [`sid!`] — історична назва для іншої форми.
#[macro_export]
macro_rules! sens {
    (00000001) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b001).unwrap()))
    };
    (00000010) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()))
    };
    (00000011) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap()))
    };
    (00000100) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap()))
    };
    (00000101) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap()))
    };
    (00000110) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap()))
    };
    (00000111) => {
        sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b110).unwrap()))
    };
    (00001000) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0010).unwrap()))
    };
    (00001001) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
    };
    (00001011) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
    };
    (00001100) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap()))
    };
    (00001101) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap()))
    };
    (00001110) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10110).unwrap()))
    };
    (00001111) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b11110110).unwrap()))
    };
    (00010011) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b010100).unwrap()))
    };
    (00010100) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10111).unwrap()))
    };
    (00010101) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b00001110).unwrap()))
    };
    (00011010) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11010).unwrap()))
    };
    (00011011) => {
        sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11011).unwrap()))
    };
    (00011101) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110100).unwrap()))
    };
    (00011110) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b110110).unwrap()))
    };
    (00100010) => {
        sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(sens::Bit8::new(0b11110111).unwrap()))
    };
    (00100111) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))
    };
    (00110011) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap()))
    };
    (00110100) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap()))
    };
    (00110101) => {
        sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap()))
    };
    (00110110) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b100111).unwrap()))
    };
    (00110111) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101000).unwrap()))
    };
    (00111000) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101001).unwrap()))
    };
    (00111001) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b101110).unwrap()))
    };
    (01011001) => {
        sens::CoreDomainIdentity::D9(sens::CoreD9::from_word(sens::Bit9::new(0b110011111).unwrap()))
    };
    (10011101) => {
        sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(sens::Bit6::new(0b001001).unwrap()))
    };
}
