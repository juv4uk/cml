//! Parser for the SENS `cml-export-1` surface/role inventory (export contract 6.0).
//!
//! This format is an auxiliary projection. It contains producer row
//! codewords, surfaces, role labels, a callable flag, and a digest; it does
//! NOT contain the explicit domain, admitted law, proof/authority chain, or
//! execution-mechanism admission required by SENS Contract 12. Therefore a
//! parsed `Form.id` is an opaque producer codeword, not a Contract 12
//! `DomainIdentity`. This module MUST NOT be used for source admission,
//! semantic callability decisions, IR/lowering, or backend dispatch.
//!
//! Current typed compiler intake is the separate
//! `compiler-semantic-input/1` path consumed by
//! `src/sens_compiler_export.rs` and its authority/domain bridge.
//!
//! Design history: SENS `docs/cml-semantic-export-v1-design.md`.
//! Producer: SENS `cml-export` binary. The earlier `cml-export/1` spelling
//! belonged to the legacy 8-bit, 170-row inventory and is no longer produced.

use std::fmt;

/// Schema tag expected at the root of the export file.
pub const SCHEMA: &str = "cml-export-1";

/// Producer row codewords present in the first inventory slice.
/// These strings are not domain-qualified identities and must not be used
/// as a substitute for SENS Contract 12 DomainIdentity values.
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
    /// Opaque producer row codeword; this type carries no domain qualification.
    pub id: String,
    /// Descriptive export label; not an admitted compiler mechanism.
    pub role: Role,
    /// Producer-exported metadata only; not permission for source admission or execution.
    pub callable: bool,
    /// Source/UI projection aliases, paired as (namespace, name).
    pub surfaces: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticExport {
    pub contract_major: u32,
    pub contract_minor: u32,
    pub digest: String,
    /// FNV-1a 64 recomputed from the exact canonical form rows in the input.
    pub computed_forms_digest: String,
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

/// Minimal structural parse of the SENS surface/role inventory (not a full sexpr parser).
pub fn parse_export(text: &str) -> Result<SemanticExport, ExportError> {
    let expected_header = format!("({SCHEMA}\n");
    if !text.starts_with(&expected_header) {
        return Err(ExportError::MissingSchema);
    }

    let digest = extract_quoted_field(text, "digest").ok_or(ExportError::MissingDigest)?;

    let major = extract_paren_int(text, "major")
        .ok_or_else(|| ExportError::Malformed("missing or invalid contract major".into()))?;
    let minor = extract_paren_int(text, "minor")
        .ok_or_else(|| ExportError::Malformed("missing or invalid contract minor".into()))?;

    // Hash the exact raw form rows with the same byte selection as the SENS
    // producer-side guard; do not reconstruct or normalize the rows first.
    let forms_block = extract_forms_block(text)?;
    let computed_forms_digest = fnv1a_hex(forms_block.as_bytes());

    let mut forms = Vec::new();
    // Parse every row in the producer inventory. The row codeword is retained
    // exactly as written; it is not padded or interpreted as a domain key.
    for line in forms_block.lines() {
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
        let rest = &after_quote[close + 1..];
        if !rest.starts_with(' ') {
            continue;
        }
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
        computed_forms_digest,
        forms,
    })
}

/// Extract rows exactly as the SENS producer-side checker does:
/// lines beginning with four spaces and "(" after the forms header.
fn extract_forms_block(text: &str) -> Result<String, ExportError> {
    let forms_start = text.find("(forms").ok_or(ExportError::MissingForms)?;
    let rows: Vec<&str> = text[forms_start..]
        .lines()
        .filter(|line| line.starts_with("    ("))
        .collect();
    if rows.is_empty() {
        return Err(ExportError::MissingForms);
    }
    Ok(rows.join("\n"))
}

/// FNV-1a 64, matching SENS's cml-export producer.
fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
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
    // (en "quote") (ук "як-є") ... — names are retained without quotes.
    let mut rest = body;
    while let Some(open) = rest.find('(') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find(')') else { break };
        let pair = rest[..close].trim();
        let mut parts = pair.split_whitespace();
        if let (Some(ns), Some(name)) = (parts.next(), parts.next()) {
            let name = name.trim_matches('"');
            out.push((ns.to_string(), name.to_string()));
        }
        rest = &rest[close + 1..];
    }
    out
}

/// Validate inventory-slice row presence and role/callable consistency.
/// This is an inventory sanity check, not SENS source admission.
pub fn validate_slice1(export: &SemanticExport) -> Result<(), ExportError> {
    if (export.contract_major, export.contract_minor) != (6, 0) {
        return Err(ExportError::Malformed(format!(
            "expected export contract 6.0, found {}.{}",
            export.contract_major, export.contract_minor
        )));
    }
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

/// Verify the declared producer pin and the raw form bytes independently.
/// Checking only the header string would allow edited rows to retain a stale
/// digest and pass. The byte selection and FNV-1a 64 algorithm mirror SENS's
/// producer-side `scripts/check-cml-export-contract.sh` guard. This is
/// deterministic drift detection, not a cryptographic authenticity claim.
pub fn check_digest(export: &SemanticExport, expected: &str) -> Result<(), ExportError> {
    if export.digest != expected || export.computed_forms_digest != export.digest {
        return Err(ExportError::DigestMismatch {
            expected: expected.into(),
            found: format!(
                "header={} computed={}",
                export.digest, export.computed_forms_digest
            ),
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
        assert_eq!(export.contract_minor, 0);
        assert_eq!(export.computed_forms_digest, export.digest);
        assert_eq!(export.forms.len(), 10);
        assert!(export.forms.iter().any(|f| f.id == "001"));
        validate_slice1(&export).expect("slice1");
    }

    #[test]
    fn syntax_export_flags_are_non_callable_metadata() {
        let export = parse_export(VENDORED).unwrap();
        for id in ["001", "110", "0010", "0011"] {
            let f = export.forms.iter().find(|f| f.id == id).unwrap();
            assert!(!f.callable, "{id} must not be callable");
            assert_eq!(f.role, Role::Syntax);
        }
    }

    #[test]
    fn exported_callable_flags_are_preserved_as_metadata() {
        let export = parse_export(VENDORED).unwrap();
        let eq = export.forms.iter().find(|f| f.id == "101").unwrap();
        assert!(eq.callable);
        let sub = export.forms.iter().find(|f| f.id == "01011").unwrap();
        assert!(sub.callable);
    }

    #[test]
    fn producer_codeword_lengths_are_preserved_without_domain_inference() {
        let export = parse_export(VENDORED).expect("parse export");
        let d3_row = export.forms.iter().find(|f| f.id == "001").unwrap();
        let d4_row = export.forms.iter().find(|f| f.id == "0010").unwrap();
        assert_eq!(d3_row.id.len(), 3);
        assert_eq!(d4_row.id.len(), 4);
        assert_ne!(d3_row.id, d4_row.id);
    }

    #[test]
    fn non_6_0_export_version_fails_closed() {
        let changed = VENDORED.replace("(minor 0)", "(minor 1)");
        let export = parse_export(&changed).expect("structural parse");
        assert!(validate_slice1(&export).is_err());
    }

    #[test]
    fn missing_schema_fails_closed() {
        assert!(matches!(
            parse_export("(forms ...)"),
            Err(ExportError::MissingSchema)
        ));
    }

    #[test]
    fn digest_header_must_match_recomputed_form_bytes() {
        let original = parse_export(VENDORED).expect("producer export");
        let declared = format!("(digest \"{}\")", original.digest);
        let corrupted = VENDORED.replacen(
            &declared,
            "(digest \"0000000000000000\")",
            1,
        );
        assert_ne!(corrupted, VENDORED);

        let parsed = parse_export(&corrupted).expect("header remains structurally valid");
        assert_eq!(
            parsed.computed_forms_digest,
            original.computed_forms_digest,
            "form rows must remain unchanged when only the digest header is altered"
        );
        assert_ne!(parsed.digest, parsed.computed_forms_digest);
        assert!(
            check_digest(&parsed, &parsed.digest).is_err(),
            "a self-consistent-looking declared header must not override the digest recomputed from form bytes"
        );
    }
}
