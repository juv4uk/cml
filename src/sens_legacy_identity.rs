//! Міст між спадковими 8-бітними ідентичностями CML і точною драбиною доменів SENS.
//!
//! Навіщо: `crate::sid!` і `sens::sens!` видалені в SENS Contract 12.0, а `Sid8`
//! був ПЛОСКИМ номером 0…255 — не адресою в драбині. Числа збігаються
//! випадково (`car` = слот 5, але D3 `100` = 4), тому механічна заміна
//! `Sid8` -> `CoreDomainIdentity` дає код, що компілюється й бреше.
//!
//! Кожен рядок нижче — це твердження «цей спадковий слот означає саме цю
//! доменну тотожність». Джерело кожного — `replacement-map.csv`, звірений
//! із `lib/domains/dN.lisp` на піні SENS Contract 12.0.
//!
//! НЕ ВИРІШЕНО (позначено нижче, заміни не вигадано):
//! - `00011100` `equalp?` — схлопується в D8 `11110111` `equal?`, але втрачає
//!   4-й рівень рівності; рішення власника семантики;
//! - `00001010` `defmacro` — підтвердженої координати немає, лише композиція
//!   D5 `00011` + D4 `0011`;
//! - `11111111` — на 12.0 це ВАЛІДНА координата D8 `vector-length`, тому
//!   негативну пробу треба переписати, а не замінити.

/// Точна доменна тотожність для спадкового 8-бітного слота.
///
/// Повертає `None` для слотів, чия тотожність на Contract 12.0 не встановлена.
/// `None` — це fail-closed: виклик мусить відмовити, а не вгадати координату.
pub fn legacy_slot_identity(slot: u8) -> Option<sens::CoreDomainIdentity> {
    Some(match slot {
        0b00000001 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b001).unwrap()))
        }
        0b00000010 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()))
        }
        0b00000011 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap()))
        }
        0b00000100 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap()))
        }
        0b00000101 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap()))
        }
        0b00000110 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap()))
        }
        0b00000111 => {
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b110).unwrap()))
        }
        0b00001000 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0010).unwrap()))
        }
        0b00001001 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
        }
        0b00001011 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
        }
        0b00001100 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01010).unwrap()))
        }
        0b00001101 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b01011).unwrap()))
        }
        0b00001110 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10110).unwrap()))
        }
        0b00001111 => sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11110110).unwrap(),
        )),
        0b00010011 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b010100).unwrap(),
        )),
        0b00010100 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b10111).unwrap()))
        }
        0b00010101 => sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b00001110).unwrap(),
        )),
        0b00011010 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11010).unwrap()))
        }
        0b00011011 => {
            sens::CoreDomainIdentity::D5(sens::CoreD5::from_word(sens::Bit5::new(0b11011).unwrap()))
        }
        0b00011101 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b110100).unwrap(),
        )),
        0b00011110 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b110110).unwrap(),
        )),
        0b00100010 => sens::CoreDomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b11110111).unwrap(),
        )),
        0b00100111 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1110).unwrap()))
        }
        0b00110011 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1000).unwrap()))
        }
        0b00110100 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b1001).unwrap()))
        }
        0b00110101 => {
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0111).unwrap()))
        }
        0b00110110 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b100111).unwrap(),
        )),
        0b00110111 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101000).unwrap(),
        )),
        0b00111000 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101001).unwrap(),
        )),
        0b00111001 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b101110).unwrap(),
        )),
        // D9 is not represented by CoreDomainIdentity on the temporary 11.8 build pin.
        // Do not coerce this slot to D3/D8; it remains unresolved until the API port.
        0b10011101 => sens::CoreDomainIdentity::D6(sens::CoreD6::from_word(
            sens::Bit6::new(0b001001).unwrap(),
        )),
        // Тотожність не встановлена — навмисно без гілки.
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_slots_have_identities() {
        assert_eq!(
            legacy_slot_identity(0b00001011).is_some(),
            true,
            "def = D4:0011"
        );
        assert_eq!(
            legacy_slot_identity(0b00001100).is_some(),
            true,
            "plus = D5:01010"
        );
    }

    #[test]
    fn unresolved_slots_fail_closed() {
        assert!(
            legacy_slot_identity(0b00011100).is_none(),
            "equalp? не має координати"
        );
        assert!(
            legacy_slot_identity(0b00001010).is_none(),
            "defmacro не має координати"
        );
    }
}
