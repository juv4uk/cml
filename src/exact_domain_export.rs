//! Читання SENS-owned exact-domain export (крок 2 доктрини Contract 12).
//!
//! Джерело істини — `lib/domains/dN.lisp` у репозиторії SENS. Цей модуль не
//! виводить координат: він лише читає артефакт, який SENS згенерував із
//! ратифікованих таблиць (`scripts/export_exact_domains.py` у SENS).
//!
//! ЧОМУ НЕ ALIAS. Доктрина (`docs/CONTRACT-12-MIGRATION.md`, крок 2) вимагає
//! розділити `DomainIdentity`, роль викличної поверхні й допущений механізм
//! виконання **в типах, а не через псевдоніми**. Тому рядок експорту тут —
//! окремий тип із власними полями, а не перевтілення `Sid8`.
//!
//! FAIL-CLOSED. Будь-який рядок, що не відповідає схемі, — помилка, а не
//! пропуск: мовчазно відкинутий рядок означав би координату, якої споживач
//! не бачить, і рішення, ухвалене на неповній таблиці.

use std::fmt;

/// Схема артефакту. Зміна схеми мусить ламати читання, а не проходити тихо.
pub const SCHEMA_HEADER: &[&str] = &[
    "domain",
    "bits",
    "width",
    "surface_uk",
    "surface_ukr",
    "surface_san",
    "surface_en",
    "lisp",
    "sym",
    "authority_status",
    "authority_file",
    "ratification_issue",
    "ratified_date",
    "provenance",
];

/// Вендорена копія артефакту SENS. Байт-у-байт та сама, що в SENS.
pub const VENDORED_EXPORT: &str = include_str!("../contracts/sens-exact-domain-export-v1.tsv");

/// Один ратифікований рядок експорту.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDomainRow {
    /// Номер домену, починаючи з 1.
    pub domain: u8,
    /// Точні біти координати в межах домену.
    pub bits: String,
    /// Ширина домену. Мусить дорівнювати `bits.len()`.
    pub width: u8,
    pub surface_uk: String,
    pub surface_ukr: String,
    pub surface_san: String,
    pub surface_en: String,
    pub lisp: String,
    pub sym: String,
    /// Статус влади, як його записав SENS: `owner-ratified` або
    /// `owner-ratified-active`. Значення не узагальнюється.
    pub authority_status: String,
    pub authority_file: String,
    pub ratification_issue: String,
    pub ratified_date: String,
    /// `lib/domains/dN.lisp:рядок` — щоб кожне твердження можна було перевірити.
    pub provenance: String,
}

// rustfmt переформатує ці два блоки по-різному залежно від ширини повідомлень
// кирилицею, і кожна ітерація коштує прогону CI. `#[rustfmt::skip]` фіксує
// форму явно — це узгоджено, а не «не відформатовано».
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    MissingHeader,
    WrongColumnCount {
        line: usize,
        got: usize,
    },
    BadDomain {
        line: usize,
        value: String,
    },
    BadBits {
        line: usize,
        value: String,
    },
    WidthMismatch {
        line: usize,
        bits: String,
        width: u8,
    },
    MissingAuthority {
        line: usize,
    },
    MissingProvenance {
        line: usize,
    },
}

#[rustfmt::skip]
impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader => write!(f, "exact-domain export: відсутній заголовок схеми"),
            Self::WrongColumnCount { line, got } => write!(
                f,
                "exact-domain export: рядок {line} має {got} колонок, очікується {}",
                SCHEMA_HEADER.len()
            ),
            Self::BadDomain { line, value } => {
                write!(
                    f,
                    "exact-domain export: рядок {line} має некоректний домен {value:?}"
                )
            }
            Self::BadBits { line, value } => {
                write!(
                    f,
                    "exact-domain export: рядок {line} має некоректні біти {value:?}"
                )
            }
            Self::WidthMismatch { line, bits, width } => write!(
                f,
                "exact-domain export: рядок {line} має ширину {width}, але {} бітів",
                bits.len()
            ),
            Self::MissingAuthority { line } => write!(
                f,
                "exact-domain export: рядок {line} без ратифікованої влади"
            ),
            Self::MissingProvenance { line } => {
                write!(f, "exact-domain export: рядок {line} без provenance")
            }
        }
    }
}

/// Розібрати артефакт. Порожній вхід — помилка, а не порожня таблиця.
pub fn parse_export(text: &str) -> Result<Vec<ExactDomainRow>, ExportError> {
    let mut lines = text.lines();
    let header = lines.next().ok_or(ExportError::MissingHeader)?;
    let columns: Vec<&str> = header.split('\t').collect();
    if columns != SCHEMA_HEADER {
        return Err(ExportError::MissingHeader);
    }

    let mut rows = Vec::new();
    for (offset, line) in lines.enumerate() {
        let line_number = offset + 2; // 1-based, після заголовка
        if line.is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != SCHEMA_HEADER.len() {
            return Err(ExportError::WrongColumnCount {
                line: line_number,
                got: cells.len(),
            });
        }

        let domain_text = cells[0];
        let domain = domain_text
            .strip_prefix('D')
            .and_then(|value| value.parse::<u8>().ok())
            .filter(|value| *value >= 1)
            .ok_or_else(|| ExportError::BadDomain {
                line: line_number,
                value: domain_text.to_string(),
            })?;

        let bits = cells[1];
        if bits.is_empty() || !bits.bytes().all(|b| b == b'0' || b == b'1') {
            return Err(ExportError::BadBits {
                line: line_number,
                value: bits.to_string(),
            });
        }

        let width = cells[2].parse::<u8>().map_err(|_| ExportError::BadBits {
            line: line_number,
            value: cells[2].to_string(),
        })?;
        if usize::from(width) != bits.len() {
            return Err(ExportError::WidthMismatch {
                line: line_number,
                bits: bits.to_string(),
                width,
            });
        }

        if !cells[9].starts_with("owner-ratified") {
            return Err(ExportError::MissingAuthority { line: line_number });
        }
        if cells[13].is_empty() {
            return Err(ExportError::MissingProvenance { line: line_number });
        }

        rows.push(ExactDomainRow {
            domain,
            bits: bits.to_string(),
            width,
            surface_uk: cells[3].to_string(),
            surface_ukr: cells[4].to_string(),
            surface_san: cells[5].to_string(),
            surface_en: cells[6].to_string(),
            lisp: cells[7].to_string(),
            sym: cells[8].to_string(),
            authority_status: cells[9].to_string(),
            authority_file: cells[10].to_string(),
            ratification_issue: cells[11].to_string(),
            ratified_date: cells[12].to_string(),
            provenance: cells[13].to_string(),
        });
    }

    if rows.is_empty() {
        return Err(ExportError::MissingHeader);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendored_export_parses() {
        let rows =
            parse_export(VENDORED_EXPORT).expect("вендорений експорт мусить читатися");
        assert_eq!(rows.len(), 1022, "1022 ратифіковані рядки D1-D9");
    }

    #[test]
    fn every_row_carries_authority_and_provenance() {
        let rows = parse_export(VENDORED_EXPORT).expect("parse");
        for row in &rows {
            assert!(
                row.authority_status.starts_with("owner-ratified"),
                "{} без влади",
                row.provenance
            );
            assert!(
                !row.authority_file.is_empty(),
                "{} без файлу влади",
                row.provenance
            );
            assert!(
                row.provenance.starts_with("lib/domains/d"),
                "{} має provenance не з таблиці домену",
                row.provenance
            );
        }
    }

    #[test]
    fn each_domain_is_complete() {
        let rows = parse_export(VENDORED_EXPORT).expect("parse");
        for domain in 1u8..=9 {
            let count = rows.iter().filter(|row| row.domain == domain).count();
            let expected = 1usize << usize::from(domain);
            assert_eq!(count, expected, "D{domain} мусить мати {expected} рядків");
        }
    }

    #[test]
    fn coordinate_is_unique_within_domain() {
        let rows = parse_export(VENDORED_EXPORT).expect("parse");
        let mut seen = std::collections::HashSet::new();
        for row in &rows {
            assert!(
                seen.insert((row.domain, row.bits.clone())),
                "повтор координати D{}:{}",
                row.domain,
                row.bits
            );
        }
    }

    #[test]
    fn tampered_row_fails_closed() {
        let mut text = VENDORED_EXPORT.to_string();
        // Ламаємо ширину в першому рядку: 1 -> 9.
        text = text.replacen("\tD1\t", "\tD1\t", 1);
        let broken = text.replacen("D1\t0\t1\t", "D1\t0\t9\t", 1);
        assert!(matches!(
            parse_export(&broken),
            Err(ExportError::WidthMismatch { .. })
        ));
    }

    #[test]
    fn row_without_authority_fails_closed() {
        let broken = VENDORED_EXPORT.replacen("owner-ratified-active", "unratified", 1);
        assert!(matches!(
            parse_export(&broken),
            Err(ExportError::MissingAuthority { .. })
        ));
    }
}
