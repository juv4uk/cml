//! Точна доменна тотожність для 8-бітних координат — заміна історичного `CoreDomainIdentity`.
//!
//! SENS Contract 12.0 видалив 8-бітну коробку `CoreDomainIdentity`/`sens!`. Канонічна
//! тотожність — [`sens::CoreDomainIdentity`]; шапка `crates/sens/src/sens.rs`
//! на 12.0 каже: «No historical eight-bit carrier remains in the runtime».
//!
//! Усі літерали в CML 8-бітні, а 8 бітів — це ширина D8 (перевірено проти
//! `lib/domains/d1..d11.lisp`: кожен літерал знайдено рівно в одній таблиці).
//! Тому відображення механічне й не потребує рішень про семантику.
//!
//! Шлях побудови скопійовано з самого SENS, не вигадано:
//! `crates/sens/src/binary_framing.rs` (`BinarySourceWord::W8(Bit8::new(x).unwrap())`)
//! і `crates/sens/src/source_words.rs` (`d8() -> Option<CoreD8>`).

/// Точна тотожність D8 із заданих 8 бітів.
///
/// # Panics
///
/// Якщо `bits` не є коректною 8-бітною координатою. Значення завжди літеральні,
/// тож паніка тут означає помилку в коді, а не вхідні дані.
pub const fn d8(bits: u8) -> sens::CoreDomainIdentity {
    match sens::Bit8::new(bits) {
        Some(word) => sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(word)),
        None => panic!("D8 coordinate must be a valid 8-bit word"),
    }
}
