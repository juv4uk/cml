//! SENS AST bridge. Exact DomainIdentity nodes retain their complete domain
//! width; historical CoreDomainIdentity/Sid nodes are rejected rather than
//! being collapsed into a CML legacy byte or promoted into a current identity.
//!
//! # Авторитет (Authority)
//!
//! SENS володіє exact-domain identity та законами; CML не відновлює домен
//! з байта, slot або surface-імені. Історичний `ExprKind::Sid` є
//! compatibility/wire вузлом і не входить до Contract-12 execution path.
//! Точний `ExprKind::DomainIdentity` переноситься без втрати ширини, але
//! сам по собі ще не означає callable/admitted backend mechanism.

use crate::ast::Expr as CExpr;
use sens::DomainIdentity;
use sens::semantic_registry_export::{admitted_surfaces_for_semantic_id, semantic_id_bits};

/// Convert one raw my-lisp S-expression into a CML `Expr`.
///
/// Exact identities preserve their domain-qualified payload. Historical
/// `ExprKind::Sid` is rejected: its compatibility status is not permission
/// to reinterpret it as either a CML byte token or a current DomainIdentity.
/// Symbols, numbers, strings and container structure otherwise pass through.
pub fn convert_lisp_expr(expr: &sens::Expr) -> Result<CExpr, BridgeError> {
    use sens::ExprKind;
    match &expr.kind {
        ExprKind::Sid(_) => Err(BridgeError::LegacyCompatibilityIdentity),
        ExprKind::DomainIdentity(identity) => Ok(CExpr::DomainIdentity(*identity)),
        ExprKind::Symbol(s) => Ok(CExpr::Symbol(s.to_string())),
        ExprKind::Number(n, _) => Ok(CExpr::Integer(*n as i64)),
        ExprKind::String(s) => Ok(CExpr::String(s.to_string())),
        ExprKind::List(items) => items
            .iter()
            .map(convert_lisp_expr)
            .collect::<Result<Vec<_>, _>>()
            .map(CExpr::List),
        ExprKind::Pair(a, b) => Ok(CExpr::DottedList(
            vec![convert_lisp_expr(a)?],
            Box::new(convert_lisp_expr(b)?),
        )),
        other => Err(BridgeError::UnsupportedAst(format!("{other:?}"))),
    }
}

/// Render a `LegacyByteToken` as its canonical 8-bit ASCII address string.
pub fn address_of(sid: sens::DomainIdentity) -> String {
    semantic_id_bits(sid.packed_byte())
}

/// Resolve a `LegacyByteToken` to its Lisp-owned canonical surface spelling: the first
/// `en` (or fallback first) admitted surface row. This is registry-owned
/// identity, never a CML hardcoded table.
pub fn surface_of(sid: sens::DomainIdentity) -> String {
    // SENS explicitly supports the raw u8 argument for this historical
    // projection-only API. It is never used to construct a semantic identity.
    let rows = admitted_surfaces_for_semantic_id(sid.packed_byte());
    rows.iter()
        .find(|r| r.namespace == "en")
        .or_else(|| rows.first())
        .map(|r| r.name.to_string())
        .unwrap_or_else(|| address_of(sid))
}

/// Transitional helper for a legacy byte-form DEFINE fixture. The byte head
/// is only a historical syntax marker; the target is upgraded through SENS's
/// own admitted-surface projection to a width-qualified DomainIdentity.
/// Non-callable or unknown names remain unchanged. The result is still
/// fail-closed at CML lowering until a verified role/mechanism is supplied.
pub fn key_definition_by_sid(mut expr: CExpr) -> CExpr {
    if let CExpr::List(items) = &mut expr {
        let is_legacy_define_marker = matches!(
            items.first(),
            Some(CExpr::Sid(sid)) if *sid == sens::DomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap()))
        );
        if is_legacy_define_marker {
            if let Some(CExpr::Symbol(name)) = items.get(1) {
                if let Some(identity) =
                    sens::semantic_registry_export::semantic_id_for_admitted_surface(name)
                {
                    let is_callable_role = matches!(
                        sens::semantic_registry_export::function_role(identity),
                        Some("library" | "primitive")
                    );
                    if is_callable_role {
                        items[1] = CExpr::DomainIdentity(sens::DomainIdentity::from(identity));
                    }
                }
            }
        }
    }
    expr
}

/// Bridge conversion error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeError {
    /// Historical SENS Sid/FASL/wire node is not a Contract-12 source identity.
    LegacyCompatibilityIdentity,
    /// A my-lisp AST node without a CML projection (e.g. rationals).
    UnsupportedAst(String),
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LegacyCompatibilityIdentity => write!(
                f,
                "historical SENS Sid compatibility node cannot enter the Contract-12 CML bridge"
            ),
            Self::UnsupportedAst(msg) => write!(f, "unsupported my-lisp AST node: {msg}"),
        }
    }
}

impl std::error::Error for BridgeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use sens::{parse, parse_exact_domain_source, semantic_registry_export};

    #[test]
    fn historical_sid_ast_is_rejected_not_reinterpreted_as_a_domain() {
        let legacy = semantic_registry_export::semantic_id_for_admitted_surface("car")
            .expect("SENS compatibility projection should know the historical car item");
        let expr = sens::Expr {
            kind: sens::ExprKind::Sid(legacy),
            span: sens::Span::default(),
        };
        assert_eq!(
            convert_lisp_expr(&expr),
            Err(BridgeError::LegacyCompatibilityIdentity)
        );
    }

    #[test]
    fn exact_domain_ast_preserves_domain_and_width() {
        let exprs = parse_exact_domain_source("00000101")
            .expect("the exact-domain reader must parse a D8 source word");
        let identity = match &exprs[0].kind {
            sens::ExprKind::DomainIdentity(identity) => *identity,
            _ => panic!("exact reader must produce DomainIdentity, never a legacy Sid"),
        };
        let expr = sens::Expr {
            kind: sens::ExprKind::DomainIdentity(identity),
            span: sens::Span::default(),
        };
        assert_eq!(
            convert_lisp_expr(&expr).expect("exact identity bridge"),
            CExpr::DomainIdentity(identity)
        );
    }

    #[test]
    fn ordinary_legacy_eight_bit_text_stays_inert() {
        let exprs = parse("00000101").expect("legacy-compatible reader accepts inert text");
        assert!(matches!(exprs[0].kind, sens::ExprKind::Symbol(_)));
        let converted = convert_lisp_expr(&exprs[0]).expect("symbol bridge");
        assert_eq!(converted, CExpr::Symbol("00000101".to_string()));
    }

    #[test]
    fn define_fixture_keys_only_sens_admitted_callable_domains() {
        let define_marker = CExpr::Sid(sens::DomainIdentity::D4(sens::CoreD4::from_word(
            sens::Bit4::new(0b0011).unwrap(),
        )));
        let form = CExpr::List(vec![
            define_marker,
            CExpr::Symbol("list".to_string()),
            CExpr::List(vec![]),
        ]);
        let keyed = key_definition_by_sid(form);
        let CExpr::List(items) = keyed else {
            panic!("expected a list form");
        };
        let expected = semantic_registry_export::semantic_id_for_admitted_surface("list")
            .filter(|identity| {
                matches!(
                    semantic_registry_export::function_role(*identity),
                    Some("library" | "primitive")
                )
            })
            .map(sens::DomainIdentity::from)
            .expect("list must be a SENS-admitted callable target");
        assert_eq!(items[1], CExpr::DomainIdentity(expected));
    }

    #[test]
    fn non_registry_definition_keeps_local_spelling() {
        let form = CExpr::List(vec![
            CExpr::Sid(sens::DomainIdentity::D4(sens::CoreD4::from_word(
                sens::Bit4::new(0b0011).unwrap(),
            ))),
            CExpr::Symbol("reverse-onto".to_string()),
            CExpr::List(vec![]),
        ]);
        let keyed = key_definition_by_sid(form);
        let CExpr::List(items) = keyed else {
            panic!("expected a list form");
        };
        assert_eq!(items[1], CExpr::Symbol("reverse-onto".to_string()));
    }

    #[test]
    fn legacy_byte_projection_is_explicit_and_lossless_only_for_its_wire_width() {
        let byte = sens::DomainIdentity::D9(sens::CoreD9::from_word(
            sens::Bit9::new(0b110011111).unwrap(),
        ));
        assert_eq!(address_of(byte), "01011001");
        assert!(surface_of(byte).len() > 0);
        assert_eq!(byte.packed_byte(), 0b01011001);
    }
}
