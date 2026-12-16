//! Verified current SENS source -> CML mechanism IR for the selfhost nucleus.
//!
//! Production admission is deliberately upstream of this module:
//!
//!   pinned SENS compiler-semantic-input/1
//!     -> parse_compiler_export
//!     -> verify_exported_request
//!     -> VerifiedCurrentRegistry
//!     -> exact DomainCall lookup
//!     -> CML-private mechanism IR
//!
//! This module never derives language meaning from DomainIdentity coordinates,
//! surface names, legacy byte carriers, or a second compiler-role table.

use crate::compiler_mechanism::RichCompilerMechanismRef;
use crate::ir::{Ir, Params, PrimOp, Quoted};
use crate::sens_compiler_export::{
    CompilerExportError,
    parse_compiler_export, verify_exported_request,
};
use crate::sens_domain_bridge::AuthorityProvenance;
use crate::sens_rich_bridge::{
    RichBridgeError, VerifiedRichMechanism,
    bind_sens_verified_program_request,
};
use sens::syntax::{Exactness, Expr, ExprKind};
use std::fmt;

const CURRENT_COMPILER_CLOSURE_SIZE: usize = 9;

#[derive(Debug, Clone, PartialEq)]
pub struct CurrentSensProgram {
    pub ir: Vec<Ir>,
    pub authority: AuthorityProvenance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedCurrentRegistry {
    entries: Vec<VerifiedRichMechanism>,
    authority: AuthorityProvenance,
}

impl VerifiedCurrentRegistry {
    /// Build a mechanism registry from a whole-program artifact that has
    /// already passed the SENS-owned semantic verifier.
    ///
    /// The artifact may contain repeated requests for the same exact identity
    /// because it records every call site. CML deduplicates only after SENS has
    /// verified identity -> role/proof meaning; this layer never decodes domain
    /// coordinates into language meaning.
    pub fn from_verified_program_artifact(
        artifact: &sens::VerifiedCompilerProgramArtifact,
    ) -> Result<Self, CurrentLowerError> {
        let carried_authority = AuthorityProvenance {
            repository: "juv4uk/sens".to_string(),
            revision: artifact.sens_revision.clone(),
            authority_path: artifact.authority_path.clone(),
            authority_sha256: artifact.authority_sha256.clone(),
            language_contract_version: artifact.language_contract_version.clone(),
        };

        let mut entries = Vec::new();
        for request in &artifact.requests {
            let verified = bind_sens_verified_program_request(request, &carried_authority)?;
            if let Some(existing) = entries
                .iter()
                .find(|entry: &&VerifiedRichMechanism| entry.identity() == verified.identity())
            {
                if existing.lowering_role() != verified.lowering_role()
                    || existing.mechanism_ref() != verified.mechanism_ref()
                {
                    return Err(CurrentLowerError::ConflictingVerifiedIdentity);
                }
                continue;
            }
            entries.push(verified);
        }

        if entries.len() != CURRENT_COMPILER_CLOSURE_SIZE {
            return Err(CurrentLowerError::UnexpectedVerifiedClosureSize {
                expected: CURRENT_COMPILER_CLOSURE_SIZE,
                actual: entries.len(),
            });
        }

        let authority = entries
            .first()
            .expect("nine-role verified program artifact is non-empty")
            .provenance()
            .clone();
        if entries.iter().any(|entry| entry.provenance() != &authority) {
            return Err(CurrentLowerError::MixedVerifiedAuthority);
        }

        Ok(Self { entries, authority })
    }

    /// Build the only production mechanism registry from the real SENS export.
    pub fn from_export(text: &str) -> Result<Self, CurrentLowerError> {
        let exported = parse_compiler_export(text)?;
        if exported.len() != CURRENT_COMPILER_CLOSURE_SIZE {
            return Err(CurrentLowerError::UnexpectedVerifiedClosureSize {
                expected: CURRENT_COMPILER_CLOSURE_SIZE,
                actual: exported.len(),
            });
        }

        let mut entries = Vec::with_capacity(exported.len());
        for request in exported {
            let verified = verify_exported_request(request)?;
            if entries
                .iter()
                .any(|entry: &VerifiedRichMechanism| entry.identity() == verified.identity())
            {
                return Err(CurrentLowerError::DuplicateVerifiedIdentity);
            }
            entries.push(verified);
        }

        let authority = entries
            .first()
            .expect("nine-role compiler export is non-empty")
            .provenance()
            .clone();
        if entries.iter().any(|entry| entry.provenance() != &authority) {
            return Err(CurrentLowerError::MixedVerifiedAuthority);
        }

        Ok(Self { entries, authority })
    }

    fn lookup(
        &self,
        identity: sens::DomainIdentity,
    ) -> Result<&VerifiedRichMechanism, CurrentLowerError> {
        self.entries
            .iter()
            .find(|entry| entry.identity() == identity)
            .ok_or(CurrentLowerError::MissingVerifiedIdentity)
    }

    pub fn authority(&self) -> &AuthorityProvenance {
        &self.authority
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrentLowerError {
    Parse(String),
    Export(CompilerExportError),
    Rich(RichBridgeError),
    UnsupportedLegacyIdentity,
    UnsupportedDomainIdentity,
    UnsupportedLiteral(&'static str),
    Arity {
        role: &'static str,
        expected: usize,
        actual: usize,
    },
    InvalidCondClause(usize),
    UnexpectedVerifiedClosureSize {
        expected: usize,
        actual: usize,
    },
    DuplicateVerifiedIdentity,
    ConflictingVerifiedIdentity,
    MixedVerifiedAuthority,
    MissingVerifiedIdentity,
}

impl fmt::Display for CurrentLowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "SENS current-source parse/lower failure: {message}"),
            Self::Export(error) => write!(f, "SENS compiler export rejected: {error}"),
            Self::Rich(error) => write!(f, "SENS verified-artifact bridge rejected: {error}"),
            Self::UnsupportedLegacyIdentity => {
                write!(
                    f,
                    "legacy byte/Call identity is forbidden in current SENS lowering"
                )
            }
            Self::UnsupportedDomainIdentity => {
                write!(
                    f,
                    "bare DomainIdentity cannot execute outside a verified DomainCall"
                )
            }
            Self::UnsupportedLiteral(kind) => {
                write!(
                    f,
                    "current SENS nucleus literal is unsupported in CML IR: {kind}"
                )
            }
            Self::Arity {
                role,
                expected,
                actual,
            } => write!(f, "{role} expects {expected} argument(s), got {actual}"),
            Self::InvalidCondClause(index) => {
                write!(
                    f,
                    "current D3 COND clause {index} must contain exactly (test expression)"
                )
            }
            Self::UnexpectedVerifiedClosureSize { expected, actual } => {
                write!(
                    f,
                    "verified compiler export contains {actual} identities, expected {expected}"
                )
            }
            Self::DuplicateVerifiedIdentity => {
                write!(
                    f,
                    "verified compiler export contains a duplicate exact identity"
                )
            }
            Self::ConflictingVerifiedIdentity => {
                write!(
                    f,
                    "verified whole-program artifact repeats one identity with conflicting mechanism binding"
                )
            }
            Self::MixedVerifiedAuthority => {
                write!(f, "verified compiler export mixes authority provenance")
            }
            Self::MissingVerifiedIdentity => {
                write!(
                    f,
                    "current DomainCall identity is absent from the verified SENS compiler export"
                )
            }
        }
    }
}

impl std::error::Error for CurrentLowerError {}

impl From<CompilerExportError> for CurrentLowerError {
    fn from(error: CompilerExportError) -> Self {
        Self::Export(error)
    }
}

impl From<RichBridgeError> for CurrentLowerError {
    fn from(error: RichBridgeError) -> Self {
        Self::Rich(error)
    }
}

fn symbol_name(symbol: &str) -> Ir {
    Ir::Var(symbol.to_uppercase())
}

/// CML's current freestanding machine ABI admits explicitly qualified D24
/// integer atoms in this narrow scalar path. The exact-width two's-complement
/// word is checked before projection to the target's signed scalar register.
fn lower_d24_abi_integer(number: &sens::BinaryNumber) -> Result<Ir, CurrentLowerError> {
    if number.numeric_domain_width() != Some(24) {
        return Err(CurrentLowerError::UnsupportedLiteral(
            "machine scalar projection currently requires exact D24 identity",
        ));
    }

    let bits = number
        .exact_numeric_domain_bits()
        .ok_or(CurrentLowerError::UnsupportedLiteral(
            "invalid exact D24 numeric carrier",
        ))?;
    if bits.len() != 24 || bits.iter().any(|bit| *bit > 1) {
        return Err(CurrentLowerError::UnsupportedLiteral(
            "invalid exact D24 numeric word",
        ));
    }

    let raw = bits
        .iter()
        .fold(0i64, |value, bit| (value << 1) | i64::from(*bit));
    let signed = if bits[0] == 1 {
        raw - (1i64 << 24)
    } else {
        raw
    };
    Ok(Ir::Int(signed))
}

/// D24 is projected only at a known CML machine-ABI or D1 atom-equality
/// boundary. Unqualified numbers and wider numeric domains remain rejected.
fn lower_d24_abi_argument(
    expression: &Expr,
    registry: &VerifiedCurrentRegistry,
) -> Result<Ir, CurrentLowerError> {
    match &expression.kind {
        ExprKind::BinaryNumber(number) => lower_d24_abi_integer(number),
        _ => lower_expr(expression, registry),
    }
}

fn lower_quoted(expr: &Expr) -> Result<Quoted, CurrentLowerError> {
    match &expr.kind {
        ExprKind::Number(_, Exactness::Exact) => Err(CurrentLowerError::UnsupportedLiteral(
            "unqualified exact number; numeric source requires an admitted D24+ carrier",
        )),
        ExprKind::Number(value, Exactness::Inexact) if value.is_finite() => {
            Ok(Quoted::Float(*value))
        }
        ExprKind::Number(_, Exactness::Inexact) => Err(CurrentLowerError::UnsupportedLiteral(
            "non-finite inexact number",
        )),
        ExprKind::Rational(_) => Err(CurrentLowerError::UnsupportedLiteral("rational")),
        ExprKind::String(value) => Ok(Quoted::Str(value.to_string())),
        // In the current SENS path a quoted symbol is semantic data, not
        // a CML target identifier. Preserve its exact source bytes so the
        // compiled self-host artifact has the same canonical evidence as the
        // SENS oracle. Generic CML lowering may keep its legacy identifier
        // normalization; this authority path must not.
        ExprKind::Symbol(symbol) => Ok(Quoted::Sym {
            uppercased: symbol.to_string(),
            original: symbol.to_string(),
        }),
        ExprKind::List(items) => Ok(Quoted::List(
            items
                .iter()
                .map(lower_quoted)
                .collect::<Result<Vec<_>, _>>()?,
        )),
        ExprKind::Pair(head, tail) => Ok(Quoted::DottedList(
            vec![lower_quoted(head)?],
            Box::new(lower_quoted(tail)?),
        )),
        ExprKind::BinaryNumber(_) => Err(CurrentLowerError::UnsupportedLiteral("binary number")),
        ExprKind::NumericBuffer(_) => Err(CurrentLowerError::UnsupportedLiteral("numeric buffer")),
        ExprKind::Sid(_) | ExprKind::Call(_, _) => {
            Err(CurrentLowerError::UnsupportedLegacyIdentity)
        }
        ExprKind::DomainIdentity(_) => Err(CurrentLowerError::UnsupportedDomainIdentity),
        ExprKind::DomainCall(_, _) => Err(CurrentLowerError::UnsupportedLiteral("call in quote")),
        ExprKind::Local { .. } => Err(CurrentLowerError::UnsupportedLiteral(
            "resolved local in quote",
        )),
    }
}

fn lower_expr(expr: &Expr, registry: &VerifiedCurrentRegistry) -> Result<Ir, CurrentLowerError> {
    match &expr.kind {
        ExprKind::Number(_, Exactness::Exact) => Err(CurrentLowerError::UnsupportedLiteral(
            "unqualified exact number; numeric source requires an admitted D24+ carrier",
        )),
        ExprKind::Number(value, Exactness::Inexact) if value.is_finite() => Ok(Ir::Float(*value)),
        ExprKind::Number(_, Exactness::Inexact) => Err(CurrentLowerError::UnsupportedLiteral(
            "non-finite inexact number",
        )),
        ExprKind::Rational(_) => Err(CurrentLowerError::UnsupportedLiteral("rational")),
        ExprKind::String(value) => Ok(Ir::String(value.to_string())),
        ExprKind::Symbol(symbol) => Ok(symbol_name(symbol)),
        ExprKind::List(items) => {
            if items.is_empty() {
                return Ok(Ir::Nil);
            }

            // Target device access is a CML-owned machine mechanism, not a
            // SENS language identity. Admit only the existing closed MachineOp
            // names and arities; pass the operation as typed IR, never as a
            // runtime name or legacy SID. SENS still owns every language role
            // in the surrounding expression (ATOM/EQ/COND, lambda, define).
            if let ExprKind::Symbol(surface) = &items[0].kind {
                if let Some(operation) = crate::lower::target_abi_mechanism(surface) {
                    let expected = crate::lower::target_abi_mechanism_arity(operation);
                    let actual = items.len() - 1;
                    if actual != expected {
                        return Err(CurrentLowerError::Arity {
                            role: crate::lower::target_abi_mechanism_name(operation),
                            expected,
                            actual,
                        });
                    }
                    return Ok(Ir::MachinePrim {
                        op: operation,
                        args: items[1..]
                            .iter()
                            .map(|arg| lower_d24_abi_argument(arg, registry))
                            .collect::<Result<Vec<_>, _>>()?,
                    });
                }
            }

            let func = lower_expr(&items[0], registry)?;
            let args = items[1..]
                .iter()
                .map(|arg| lower_expr(arg, registry))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Ir::App {
                func: Box::new(func),
                args,
            })
        }
        ExprKind::Pair(_, _) => Err(CurrentLowerError::UnsupportedLiteral(
            "executable dotted pair",
        )),
        ExprKind::BinaryNumber(_) => Err(CurrentLowerError::UnsupportedLiteral("binary number")),
        ExprKind::NumericBuffer(_) => Err(CurrentLowerError::UnsupportedLiteral("numeric buffer")),
        ExprKind::Sid(_) | ExprKind::Call(_, _) => {
            Err(CurrentLowerError::UnsupportedLegacyIdentity)
        }
        ExprKind::DomainIdentity(sens::DomainIdentity::D1(bit)) => {
            Ok(Ir::PredicateBit(bit.word() == sens::Bit1::new(1).unwrap()))
        }
        ExprKind::DomainIdentity(_) => Err(CurrentLowerError::UnsupportedDomainIdentity),
        ExprKind::DomainCall(identity, arguments) => {
            lower_domain_call((*identity).into(), arguments, registry)
        }
        ExprKind::Local { .. } => Err(CurrentLowerError::UnsupportedLiteral("resolved local")),
    }
}

fn lower_lambda(
    arguments: &[Expr],
    registry: &VerifiedCurrentRegistry,
) -> Result<Ir, CurrentLowerError> {
    if arguments.len() != 2 {
        return Err(CurrentLowerError::Arity {
            role: "LambdaForm",
            expected: 2,
            actual: arguments.len(),
        });
    }

    let params = match &arguments[0].kind {
        ExprKind::List(items) => Params::Fixed(
            items
                .iter()
                .map(|item| match &item.kind {
                    ExprKind::Symbol(symbol) => Ok(symbol.to_uppercase()),
                    _ => Err(CurrentLowerError::UnsupportedLiteral("lambda parameter")),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        _ => {
            return Err(CurrentLowerError::UnsupportedLiteral(
                "lambda parameter list",
            ));
        }
    };

    let body = lower_expr(&arguments[1], registry)?;
    Ok(Ir::Lambda {
        params,
        body: Box::new(body),
    })
}

fn lower_define(
    arguments: &[Expr],
    registry: &VerifiedCurrentRegistry,
) -> Result<Ir, CurrentLowerError> {
    if arguments.len() != 2 {
        return Err(CurrentLowerError::Arity {
            role: "DefineForm",
            expected: 2,
            actual: arguments.len(),
        });
    }
    let name = match &arguments[0].kind {
        ExprKind::Symbol(symbol) => symbol.to_uppercase(),
        _ => return Err(CurrentLowerError::UnsupportedLiteral("define name")),
    };
    Ok(Ir::Def {
        name,
        value: Box::new(lower_expr(&arguments[1], registry)?),
    })
}

fn lower_cond(
    arguments: &[Expr],
    mechanism: RichCompilerMechanismRef,
    registry: &VerifiedCurrentRegistry,
) -> Result<Ir, CurrentLowerError> {
    let mut flattened = Vec::with_capacity(arguments.len() * 2);
    for (index, clause) in arguments.iter().enumerate() {
        let ExprKind::List(parts) = &clause.kind else {
            return Err(CurrentLowerError::InvalidCondClause(index));
        };
        if parts.len() != 2 {
            return Err(CurrentLowerError::InvalidCondClause(index));
        }
        flattened.push(lower_expr(&parts[0], registry)?);
        flattened.push(lower_expr(&parts[1], registry)?);
    }

    Ok(Ir::Prim {
        op: PrimOp::CompilerConditionalExactD1(mechanism),
        args: flattened,
    })
}

fn mechanism_arity(
    mechanism: RichCompilerMechanismRef,
    arguments: &[Expr],
) -> Result<(), CurrentLowerError> {
    let (name, expected) = match mechanism {
        RichCompilerMechanismRef::AtomPredicateD1
        | RichCompilerMechanismRef::SelectorTail
        | RichCompilerMechanismRef::SelectorHead => ("unary compiler mechanism", 1),
        RichCompilerMechanismRef::AtomEqualityD1 | RichCompilerMechanismRef::PairConstruct => {
            ("binary compiler mechanism", 2)
        }
        RichCompilerMechanismRef::Quote => ("quote", 1),
        RichCompilerMechanismRef::ConditionalD1 => return Ok(()),
        RichCompilerMechanismRef::Lambda => ("lambda", 2),
        RichCompilerMechanismRef::Define => ("define", 2),
    };

    if arguments.len() == expected {
        Ok(())
    } else {
        Err(CurrentLowerError::Arity {
            role: name,
            expected,
            actual: arguments.len(),
        })
    }
}

fn lower_domain_call(
    identity: sens::DomainIdentity,
    arguments: &[Expr],
    registry: &VerifiedCurrentRegistry,
) -> Result<Ir, CurrentLowerError> {
    let verified = registry.lookup(identity)?;
    let mechanism = verified.mechanism_ref();

    mechanism_arity(mechanism, arguments)?;

    match mechanism {
        RichCompilerMechanismRef::Quote => Ok(Ir::Quote(lower_quoted(&arguments[0])?)),
        RichCompilerMechanismRef::Lambda => lower_lambda(arguments, registry),
        RichCompilerMechanismRef::Define => lower_define(arguments, registry),
        RichCompilerMechanismRef::ConditionalD1 => lower_cond(arguments, mechanism, registry),
        RichCompilerMechanismRef::AtomPredicateD1
        | RichCompilerMechanismRef::SelectorTail
        | RichCompilerMechanismRef::SelectorHead
        | RichCompilerMechanismRef::PairConstruct => Ok(Ir::Prim {
            op: PrimOp::CompilerMechanism(mechanism),
            args: arguments
                .iter()
                .map(|arg| lower_expr(arg, registry))
                .collect::<Result<Vec<_>, _>>()?,
        }),
        RichCompilerMechanismRef::AtomEqualityD1 => Ok(Ir::Prim {
            op: PrimOp::CompilerMechanism(mechanism),
            args: arguments
                .iter()
                .map(|arg| lower_d24_abi_argument(arg, registry))
                .collect::<Result<Vec<_>, _>>()?,
        }),
    }
}

/// Lower current SENS source only after constructing the registry from the
/// canonical proof-carrying compiler export.
pub fn lower_current_sens_source(
    source: &str,
    compiler_export: &str,
) -> Result<CurrentSensProgram, CurrentLowerError> {
    let registry = VerifiedCurrentRegistry::from_export(compiler_export)?;
    lower_current_sens_source_with_registry(source, &registry)
}

pub fn lower_current_sens_source_with_registry(
    source: &str,
    registry: &VerifiedCurrentRegistry,
) -> Result<CurrentSensProgram, CurrentLowerError> {
    let parsed = sens::parse_exact_domain_source(source)
        .map_err(|error| CurrentLowerError::Parse(error.to_string()))?;
    let lowered = sens::lower_exact_domain_program(&parsed);

    Ok(CurrentSensProgram {
        ir: lowered
            .iter()
            .map(|expr| lower_expr(expr, registry))
            .collect::<Result<Vec<_>, _>>()?,
        authority: registry.authority().clone(),
    })
}

// Canonical exact-domain entry, not the historical text-reader entry.
// SENS alone owns D2 grammar and recognition of D1..D9 typed words.
// CML only consumes the verified AST and its proof-carrying mechanism export.
pub fn lower_current_sens_binary_projection(
    source: &str,
    compiler_export: &str,
) -> Result<CurrentSensProgram, CurrentLowerError> {
    let registry = VerifiedCurrentRegistry::from_export(compiler_export)?;
    let parsed = sens::parse_canonical_binary(source)
        .map_err(|error| CurrentLowerError::Parse(error.to_string()))?;
    let lowered = sens::lower_exact_domain_program(&parsed);
    Ok(CurrentSensProgram {
        ir: lowered
            .iter()
            .map(|expr| lower_expr(expr, &registry))
            .collect::<Result<Vec<_>, _>>()?,
        authority: registry.authority().clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unchecked_artifact(
        requests: Vec<sens::VerifiedCompilerProgramRequest>,
    ) -> sens::VerifiedCompilerProgramArtifact {
        let pinned = crate::sens_domain_bridge::pinned_authority().unwrap();
        sens::VerifiedCompilerProgramArtifact {
            program_wire_sha256: "0".repeat(64),
            sens_revision: pinned.revision,
            authority_path: pinned.authority_path,
            authority_sha256: pinned.authority_sha256,
            language_contract_version: pinned.language_contract_version,
            semantic_requests_sha256: "0".repeat(64),
            semantic_requests: sens::Value::Nil,
            requests,
        }
    }

    fn verified_requests() -> Vec<sens::VerifiedCompilerProgramRequest> {
        let identities = [
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b001).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b011).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b100).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b101).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b110).unwrap())),
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b111).unwrap())),
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0010).unwrap())),
            sens::CoreDomainIdentity::D4(sens::CoreD4::from_word(sens::Bit4::new(0b0011).unwrap())),
        ];

        identities
            .into_iter()
            .map(|identity| {
                let input = sens::compiler_semantic_input_from_sens(identity)
                    .unwrap()
                    .unwrap();
                sens::VerifiedCompilerProgramRequest {
                    identity,
                    lowering_role: input.lowering_role,
                    proof_ref: input.proof_ref.to_string(),
                }
            })
            .collect()
    }

    #[test]
    fn production_source_has_no_semantic_reconstruction_route() {
        let source = include_str!("sens_current_lowering.rs");
        let forbidden = [
            ["verify_current", "_identity("].concat(),
            ["compiler_lowering_role_", "from_sens("].concat(),
            ["select_rich_compiler_", "mechanism("].concat(),
            ["packed", "_bits("].concat(),
        ];
        for forbidden in forbidden {
            assert!(
                !source.contains(&forbidden),
                "current production lowering reintroduced semantic reconstruction: {forbidden}"
            );
        }
        assert!(source.contains("verify_exported_request(request)?"));
        assert!(source.contains("registry.lookup(identity)?"));
    }

    #[test]
    fn current_quoted_symbol_preserves_exact_source_identity() {
        let expr = Expr {
            kind: ExprKind::Symbol(std::rc::Rc::from("quote-form")),
            span: sens::Span::default(),
        };
        assert_eq!(
            lower_quoted(&expr).unwrap(),
            Quoted::Sym {
                uppercased: "quote-form".to_string(),
                original: "quote-form".to_string(),
            }
        );
    }

    #[test]
    fn missing_verified_identity_fails_closed() {
        let registry = VerifiedCurrentRegistry {
            entries: Vec::new(),
            authority: crate::sens_domain_bridge::pinned_authority().unwrap(),
        };
        let identity =
            sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()));
        assert_eq!(
            lower_domain_call(identity, &[], &registry).unwrap_err(),
            CurrentLowerError::MissingVerifiedIdentity
        );
    }

    #[test]
    fn forged_verified_program_role_is_rechecked_against_pinned_sens_law() {
        let identity =
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()));
        let authoritative = sens::compiler_semantic_input_from_sens(identity)
            .unwrap()
            .unwrap();
        let artifact = unchecked_artifact(vec![sens::VerifiedCompilerProgramRequest {
            identity,
            lowering_role: sens::CompilerLoweringRole::DefineForm,
            proof_ref: authoritative.proof_ref.to_string(),
        }]);

        assert_eq!(
            VerifiedCurrentRegistry::from_verified_program_artifact(&artifact).unwrap_err(),
            CurrentLowerError::Rich(RichBridgeError::LoweringRoleMismatch)
        );
    }

    #[test]
    fn forged_verified_program_proof_is_rechecked_against_pinned_sens_law() {
        let identity =
            sens::CoreDomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b010).unwrap()));
        let authoritative = sens::compiler_semantic_input_from_sens(identity)
            .unwrap()
            .unwrap();
        let artifact = unchecked_artifact(vec![sens::VerifiedCompilerProgramRequest {
            identity,
            lowering_role: authoritative.lowering_role,
            proof_ref: "forged-proof-reference".into(),
        }]);

        assert_eq!(
            VerifiedCurrentRegistry::from_verified_program_artifact(&artifact).unwrap_err(),
            CurrentLowerError::Rich(RichBridgeError::Authority(
                crate::sens_domain_bridge::BridgeError::UnknownProofReference
            ))
        );
    }


    #[test]
    fn explicit_d24_numeric_carrier_projects_signed_two_complement_exactly_at_abi() {
        let mut positive_bits = vec![0; 24];
        positive_bits[22] = 1;
        let positive =
            sens::BinaryNumber::from_numeric_domain_bits(24, &positive_bits).unwrap();
        assert_eq!(lower_d24_abi_integer(&positive).unwrap(), Ir::Int(2));

        let negative_bits = vec![1; 24];
        let negative =
            sens::BinaryNumber::from_numeric_domain_bits(24, &negative_bits).unwrap();
        assert_eq!(lower_d24_abi_integer(&negative).unwrap(), Ir::Int(-1));
    }

    #[test]
    fn machine_abi_projection_rejects_unqualified_and_wider_numeric_values() {
        let unqualified = sens::BinaryNumber::from_bits([1, 0, 1]).unwrap();
        assert!(matches!(
            lower_d24_abi_integer(&unqualified),
            Err(CurrentLowerError::UnsupportedLiteral(_))
        ));

        let mut d48_bits = vec![0; 48];
        d48_bits[47] = 1;
        let d48 = sens::BinaryNumber::from_numeric_domain_bits(48, &d48_bits).unwrap();
        assert!(matches!(
            lower_d24_abi_integer(&d48),
            Err(CurrentLowerError::UnsupportedLiteral(_))
        ));
    }

    #[test]
    fn whole_program_registry_accepts_pinned_sens_role_and_proof_pairs() {
        let artifact = unchecked_artifact(verified_requests());

        let registry = VerifiedCurrentRegistry::from_verified_program_artifact(&artifact).unwrap();

        assert_eq!(registry.entries.len(), CURRENT_COMPILER_CLOSURE_SIZE);
    }
}
