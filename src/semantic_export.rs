//! Consumer for the SENS `cml-export-1` contract (CML-SEMANTIC-EXPORT-V1).
//!
//! my-lisp is the sole authority for program meaning. This module only
//! parses the versioned export artifact and fails closed on drift — it does
//! not invent semantic form identities or evaluation rules.
//!
//! Design: my-lisp `docs/cml-semantic-export-v1-design.md`.
//! Producer: `juv4uk/sens` `cml-export` binary; artifact vendored verbatim
//! from the producer repo as `sens-cml-export.contract`.

use std::fmt;

/// Schema tag expected at the root of the export file.
pub const SCHEMA: &str = "cml-export-1";

/// Semantic IDs required by vertical slice 1 (named def + recursion).
/// Exact bit words of the forms the first vertical slice needs, spelled as the
/// producer spells them: width is part of the identity, so `001` (D3) and
/// `0001` (D4) are different forms. `001` quote, `101` eq?, `110` cond,
/// `0010` lambda, `0011` define, `01011` difference.
pub const SLICE_1_FORM_IDS: &[&str] = &["001", "101", "110", "0010", "0011", "01011"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    Syntax,
    Primitive,
    Library,
    Registry,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub id: String,
    pub role: Role,
    pub callable: bool,
    pub surfaces: Vec<(String, String)>, // (namespace, name)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticExport {
    pub contract_major: u32,
    pub contract_minor: u32,
    pub digest: String,
    pub forms: Vec<Form>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    MissingSchema,
    MissingDigest,
    MissingForms,
    Malformed(String),
    DigestMismatch { expected: String, found: String },
    MissingSlice1Form(String),
    RoleCallableInconsistency(String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::MissingSchema => write!(f, "semantic export: missing {SCHEMA}"),
            ExportError::MissingDigest => write!(f, "semantic export: missing digest"),
            ExportError::MissingForms => write!(f, "semantic export: missing forms block"),
            ExportError::Malformed(m) => write!(f, "semantic export: malformed: {m}"),
            ExportError::DigestMismatch { expected, found } => {
                write!(
                    f,
                    "semantic export: digest mismatch expected={expected} found={found}"
                )
            }
            ExportError::MissingSlice1Form(id) => {
                write!(f, "semantic export: missing slice-1 form id {id}")
            }
            ExportError::RoleCallableInconsistency(id) => {
                write!(f, "semantic export: role/callable inconsistency for {id}")
            }
        }
    }
}

impl std::error::Error for ExportError {}

fn parse_role(s: &str) -> Role {
    match s {
        "syntax" => Role::Syntax,
        "primitive" => Role::Primitive,
        "library" => Role::Library,
        "registry" => Role::Registry,
        other => Role::Other(other.to_string()),
    }
}

/// Minimal structural parse of `cml-export-1` text (not a full sexpr parser).
pub fn parse_export(text: &str) -> Result<SemanticExport, ExportError> {
    if !text.contains(SCHEMA) {
        return Err(ExportError::MissingSchema);
    }

    let digest = extract_quoted_field(text, "digest").ok_or(ExportError::MissingDigest)?;

    let major = extract_paren_int(text, "major").unwrap_or(0);
    let minor = extract_paren_int(text, "minor").unwrap_or(0);

    let forms_start = text.find("(forms").ok_or(ExportError::MissingForms)?;
    let forms_region = &text[forms_start..];

    let mut forms = Vec::new();
    // Rows are one-per-line in `cml-export-1`. The identifier is a QUOTED bit
    // string of the form's own domain width (3, 4, 5, ... bits), not a fixed
    // 8-bit slot: the producer renders `CoreDomainIdentity` as
    // `{:0width$b}`, and width is part of the identity.
    for line in forms_region.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix('(') else {
            continue;
        };
        let Some(after_quote) = rest.strip_prefix('"') else {
            continue;
        };
        let Some(close) = after_quote.find('"') else {
            continue;
        };
        let id = &after_quote[..close];
        if id.is_empty() || !id.chars().all(|c| c == '0' || c == '1') {
            continue;
        }
        // The closing quote must be followed by whitespace before `(surfaces`.
        if !after_quote.as_bytes().get(close + 1).is_some_and(|b| *b == b' ') {
            continue;
        }
        let rest = &after_quote[close + 1..];
        let role = extract_symbol_field(rest, "role")
            .map(|s| parse_role(&s))
            .unwrap_or(Role::Other("?".into()));
        let callable = extract_symbol_field(rest, "callable")
            .map(|s| s == "t")
            .unwrap_or(false);
        forms.push(Form {
            id: id.into(),
            role,
            callable,
            surfaces: extract_surfaces(rest),
        });
    }

    if forms.is_empty() {
        return Err(ExportError::MissingForms);
    }

    Ok(SemanticExport {
        contract_major: major,
        contract_minor: minor,
        digest,
        forms,
    })
}

fn extract_quoted_field(text: &str, field: &str) -> Option<String> {
    let marker = format!("({field} \"");
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find('"')? + start;
    Some(text[start..end].to_string())
}

fn extract_paren_int(text: &str, field: &str) -> Option<u32> {
    let marker = format!("({field} ");
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find(|c: char| c == ')' || c.is_whitespace())? + start;
    text[start..end].parse().ok()
}

fn extract_symbol_field(text: &str, field: &str) -> Option<String> {
    let marker = format!("({field} ");
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find(|c: char| c == ')' || c.is_whitespace())? + start;
    Some(text[start..end].to_string())
}

/// Strip one layer of surrounding double quotes, if present.
fn unquote(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
        .to_string()
}

fn extract_surfaces(row: &str) -> Vec<(String, String)> {
    let Some(start) = row.find("(surfaces ") else {
        return Vec::new();
    };
    let region = &row[start + "(surfaces ".len()..];
    let end = region
        .find(") (role")
        .or_else(|| region.find(')'))
        .unwrap_or(region.len());
    let body = &region[..end];
    let mut out = Vec::new();
    // (en quote) (uk ...) ...
    let mut rest = body;
    while let Some(open) = rest.find('(') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find(')') else { break };
        let pair = rest[..close].trim();
        let mut parts = pair.split_whitespace();
        if let (Some(ns), Some(name)) = (parts.next(), parts.next()) {
            // Names are quoted string literals in `cml-export-1`
            // (`(ук "як-є")`), unlike the older bare-symbol form. The quoting
            // exists because a bare `'` (quote's own `sym` surface) does not
            // parse when it is the last token before a closing paren.
            out.push((unquote(ns), unquote(name)));
        }
        rest = &rest[close + 1..];
    }
    out
}

/// Validate slice-1 requirements against a parsed export.
pub fn validate_slice1(export: &SemanticExport) -> Result<(), ExportError> {
    for id in SLICE_1_FORM_IDS {
        if !export.forms.iter().any(|f| f.id == *id) {
            return Err(ExportError::MissingSlice1Form((*id).into()));
        }
    }
    for form in &export.forms {
        match form.role {
            Role::Syntax if form.callable => {
                return Err(ExportError::RoleCallableInconsistency(form.id.clone()));
            }
            Role::Primitive | Role::Library if !form.callable => {
                return Err(ExportError::RoleCallableInconsistency(form.id.clone()));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Pin the vendored export's digest against the expected producer digest.
/// Fail-closed: issue cml#3 item 2 removed the earlier soft bypass that
/// treated `"pending-producer-byte-pin"` as an automatic match now that
/// `contracts/mylisp-cml-export.lisp` vendors a real producer digest
/// (`c016086d58cbd33b`, the FNV-1a 64 of the producer's `(forms …)` block).
/// Any drift
/// between the vendored file and the pin below must fail the build, not
/// silently pass.
pub fn check_digest(export: &SemanticExport, expected: &str) -> Result<(), ExportError> {
    if export.digest != expected {
        return Err(ExportError::DigestMismatch {
            expected: expected.into(),
            found: export.digest.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VENDORED: &str = include_str!("../contracts/mylisp-cml-export.lisp");

    #[test]
    fn parses_vendored_export() {
        let export = parse_export(VENDORED).expect("parse");
        assert_eq!(export.contract_major, 6);
        assert_eq!(export.forms.len(), 10);
        assert!(export.forms.iter().any(|f| f.id == "001"));
        validate_slice1(&export).expect("slice1");
    }

    #[test]
    fn syntax_forms_are_not_callable() {
        let export = parse_export(VENDORED).unwrap();
        for id in ["001", "110", "0010", "0011"] {
            let f = export.forms.iter().find(|f| f.id == id).unwrap();
            assert!(!f.callable, "{id} must not be callable");
            assert_eq!(f.role, Role::Syntax);
        }
    }

    #[test]
    fn eq_and_sub_are_callable() {
        let export = parse_export(VENDORED).unwrap();
        let eq = export.forms.iter().find(|f| f.id == "101").unwrap();
        assert!(eq.callable);
        let sub = export.forms.iter().find(|f| f.id == "01011").unwrap();
        assert!(sub.callable);
    }

    #[test]
    fn surface_names_are_unquoted() {
        let export = parse_export(VENDORED).unwrap();
        let quote = export.forms.iter().find(|f| f.id == "001").unwrap();
        let en = quote
            .surfaces
            .iter()
            .find(|(ns, _)| ns == "en")
            .map(|(_, name)| name.as_str());
        assert_eq!(en, Some("quote"));
        let ukr = quote
            .surfaces
            .iter()
            .find(|(ns, _)| ns == "укр")
            .map(|(_, name)| name.as_str());
        assert_eq!(ukr, Some("як-є"));
    }

    #[test]
    fn width_is_part_of_the_identity() {
        let export = parse_export(VENDORED).unwrap();
        // `001` (D3 quote) and `0010` (D4 lambda) differ only by width.
        assert!(export.forms.iter().any(|f| f.id == "001"));
        assert!(export.forms.iter().any(|f| f.id == "0010"));
        assert!(export.forms.iter().all(|f| f.id != "0001"));
    }

    #[test]
    fn missing_schema_fails_closed() {
        assert!(matches!(
            parse_export("(forms ...)"),
            Err(ExportError::MissingSchema)
        ));
    }
}
