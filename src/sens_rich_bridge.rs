//! Verified current-domain SENS lowering-role admission into CML rich mechanisms.
//!
//! SENS owns identity -> lowering-role meaning. CML verifies the pinned
//! authority/provenance, re-asks the pinned SENS executable law for the role,
//! compares the carried role, then chooses one CML-private mechanism through
//! the single #605 binding layer. No domain bits, surface names or legacy
//! callable identity are interpreted here.

use crate::compiler_mechanism::{select_rich_compiler_mechanism, RichCompilerMechanismRef};
use crate::sens_domain_bridge::{
    verify_authority_provenance, AuthorityProvenance, BridgeError, MechanismStatus, SemanticStatus,
};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct RichSemanticRequest {
    pub identity: sens::DomainIdentity,
    pub lowering_role: sens::CompilerLoweringRole,
    pub law_ref: String,
    pub proof_ref: String,
    pub semantic_status: SemanticStatus,
    pub mechanism_status: MechanismStatus,
    pub provenance: AuthorityProvenance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedRichMechanism {
    identity: sens::DomainIdentity,
    lowering_role: sens::CompilerLoweringRole,
    mechanism_ref: RichCompilerMechanismRef,
    provenance: AuthorityProvenance,
}

impl VerifiedRichMechanism {
    pub const fn identity(&self) -> sens::DomainIdentity {
        self.identity
    }

    pub const fn lowering_role(&self) -> sens::CompilerLoweringRole {
        self.lowering_role
    }

    pub const fn mechanism_ref(&self) -> RichCompilerMechanismRef {
        self.mechanism_ref
    }

    pub fn provenance(&self) -> &AuthorityProvenance {
        &self.provenance
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RichBridgeError {
    Authority(BridgeError),
    RoleProjectionFailure(String),
    UnsupportedOrResearchIdentity,
    UnsupportedLoweringRole,
    SemanticStatusNotCurrent,
    MechanismNotAdmitted,
    LoweringRoleMismatch,
}

impl fmt::Display for RichBridgeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Authority(error) => write!(formatter, "authority verification failed: {error}"),
            Self::RoleProjectionFailure(message) => {
                write!(formatter, "SENS lowering-role projection failed: {message}")
            }
            Self::UnsupportedOrResearchIdentity => {
                write!(
                    formatter,
                    "identity is not an admitted current Core identity"
                )
            }
            Self::UnsupportedLoweringRole => {
                write!(
                    formatter,
                    "identity is outside the current compiler-nucleus role closure"
                )
            }
            Self::SemanticStatusNotCurrent => write!(formatter, "semantic status is not current"),
            Self::MechanismNotAdmitted => write!(formatter, "mechanism status is not admitted"),
            Self::LoweringRoleMismatch => {
                write!(
                    formatter,
                    "carried lowering role disagrees with pinned SENS authority"
                )
            }
        }
    }
}

impl std::error::Error for RichBridgeError {}

impl From<BridgeError> for RichBridgeError {
    fn from(error: BridgeError) -> Self {
        Self::Authority(error)
    }
}

/// Ask pinned SENS for the complete current compiler-law input.
///
/// SENS derives the role and selects its law/proof references; CML only checks
/// that transported evidence matches this exact result before choosing a
/// private mechanism.
fn authoritative_compiler_input(
    identity: sens::DomainIdentity,
) -> Result<sens::CompilerSemanticInput, RichBridgeError> {
    let core = identity
        .core_operation()
        .ok_or(RichBridgeError::UnsupportedOrResearchIdentity)?;
    sens::compiler_semantic_input_from_sens(core)
        .map_err(|error| RichBridgeError::RoleProjectionFailure(error.to_string()))?
        .ok_or(RichBridgeError::UnsupportedLoweringRole)
}

/// Ask the pinned SENS compiler law for the complete current nucleus role.
pub fn authoritative_lowering_role(
    identity: sens::DomainIdentity,
) -> Result<sens::CompilerLoweringRole, RichBridgeError> {
    Ok(authoritative_compiler_input(identity)?.lowering_role)
}

fn verify_role_evidence(
    authoritative: &sens::CompilerSemanticInput,
    law_ref: &str,
    proof_ref: &str,
) -> Result<(), RichBridgeError> {
    if law_ref.trim().is_empty() {
        return Err(BridgeError::MissingLawReference.into());
    }
    if proof_ref.trim().is_empty() {
        return Err(BridgeError::MissingProofReference.into());
    }
    if law_ref != authoritative.authority_ref {
        return Err(BridgeError::UnknownLawReference.into());
    }
    if proof_ref != authoritative.proof_ref {
        return Err(BridgeError::UnknownProofReference.into());
    }
    Ok(())
}

/// Bind one SENS whole-program request to a CML-private mechanism before IR
/// construction.
///
/// The public SENS transport structs are constructible by callers, so CML
/// rechecks the carried role and proof against the exact pinned SENS law before
/// selecting a private mechanism.
pub(crate) fn bind_sens_verified_program_request(
    request: &sens::VerifiedCompilerProgramRequest,
    provenance: &AuthorityProvenance,
) -> Result<VerifiedRichMechanism, RichBridgeError> {
    let pinned = verify_authority_provenance(provenance)?;
    let identity: sens::DomainIdentity = request.identity.into();
    let authoritative = authoritative_compiler_input(identity)?;

    if authoritative.lowering_role != request.lowering_role {
        return Err(RichBridgeError::LoweringRoleMismatch);
    }
    if authoritative.proof_ref != request.proof_ref {
        return Err(BridgeError::UnknownProofReference.into());
    }

    let mechanism_ref = select_rich_compiler_mechanism(authoritative.lowering_role);

    Ok(VerifiedRichMechanism {
        identity,
        lowering_role: authoritative.lowering_role,
        mechanism_ref,
        provenance: pinned,
    })
}

pub fn verify_rich_request(
    request: RichSemanticRequest,
) -> Result<VerifiedRichMechanism, RichBridgeError> {
    if request.semantic_status != SemanticStatus::Current {
        return Err(RichBridgeError::SemanticStatusNotCurrent);
    }
    if request.mechanism_status != MechanismStatus::Admitted {
        return Err(RichBridgeError::MechanismNotAdmitted);
    }

    let pinned = verify_authority_provenance(&request.provenance)?;
    let authoritative = authoritative_compiler_input(request.identity)?;

    if authoritative.lowering_role != request.lowering_role {
        return Err(RichBridgeError::LoweringRoleMismatch);
    }

    verify_role_evidence(&authoritative, &request.law_ref, &request.proof_ref)?;
    let mechanism_ref = select_rich_compiler_mechanism(authoritative.lowering_role);

    Ok(VerifiedRichMechanism {
        identity: request.identity,
        lowering_role: authoritative.lowering_role,
        mechanism_ref,
        provenance: pinned,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sens_domain_bridge::pinned_authority;

    fn d3(raw: u8) -> sens::DomainIdentity {
        sens::DomainIdentity::D3(sens::Bija3::from_word(
            sens::Bit3::new(raw).expect("D3 test word"),
        ))
    }

    fn d4(raw: u8) -> sens::DomainIdentity {
        sens::DomainIdentity::D4(sens::CoreD4::from_word(
            sens::Bit4::new(raw).expect("D4 test word"),
        ))
    }

    fn current(identity: sens::DomainIdentity) -> RichSemanticRequest {
        let authoritative = authoritative_compiler_input(identity)
            .expect("test identity has SENS-derived selfhost role");
        RichSemanticRequest {
            identity,
            lowering_role: authoritative.lowering_role,
            law_ref: authoritative.authority_ref.into(),
            proof_ref: authoritative.proof_ref.into(),
            semantic_status: SemanticStatus::Current,
            mechanism_status: MechanismStatus::Admitted,
            provenance: pinned_authority().expect("pinned authority parses"),
        }
    }

    #[test]
    fn verified_atom_role_reaches_only_current_d1_atom_mechanism() {
        let verified = verify_rich_request(current(d3(0b010))).unwrap();
        assert_eq!(
            verified.lowering_role(),
            sens::CompilerLoweringRole::AtomPredicate
        );
        assert_eq!(
            verified.mechanism_ref(),
            RichCompilerMechanismRef::AtomPredicateD1
        );
    }

    #[test]
    fn verified_d4_lambda_role_reaches_only_rich_lambda_mechanism() {
        let verified = verify_rich_request(current(d4(0b0010))).unwrap();
        assert_eq!(
            verified.lowering_role(),
            sens::CompilerLoweringRole::LambdaForm
        );
        assert_eq!(verified.mechanism_ref(), RichCompilerMechanismRef::Lambda);
    }

    #[test]
    fn carried_role_cannot_override_sens_authority() {
        let mut request = current(d3(0b010));
        request.lowering_role = sens::CompilerLoweringRole::QuoteForm;
        assert_eq!(
            verify_rich_request(request).unwrap_err(),
            RichBridgeError::LoweringRoleMismatch
        );
    }

    #[test]
    fn law_and_proof_refs_are_required_and_role_scoped() {
        let mut request = current(d3(0b010));
        request.law_ref.clear();
        assert_eq!(
            verify_rich_request(request).unwrap_err(),
            RichBridgeError::Authority(BridgeError::MissingLawReference)
        );

        let d3_proof_ref = current(d3(0b010)).proof_ref;
        let mut request = current(d4(0b0010));
        request.proof_ref = d3_proof_ref;
        assert_eq!(
            verify_rich_request(request).unwrap_err(),
            RichBridgeError::Authority(BridgeError::UnknownProofReference)
        );

        let mut request = current(d3(0b010));
        request.law_ref = "lib/compiler-nucleus.lisp:compiler-lowering-role-from-laws".into();
        assert_eq!(
            verify_rich_request(request).unwrap_err(),
            RichBridgeError::Authority(BridgeError::UnknownLawReference)
        );
    }

    #[test]
    fn stale_authority_fails_before_mechanism_selection() {
        let mut request = current(d4(0b0011));
        request.provenance.revision = "0".repeat(40);
        assert_eq!(
            verify_rich_request(request).unwrap_err(),
            RichBridgeError::Authority(BridgeError::StaleAuthorityRevision)
        );
    }

    #[test]
    fn d8_fails_closed_before_any_rich_mechanism() {
        let identity = sens::DomainIdentity::D8(sens::CoreD8::from_word(
            sens::Bit8::new(0b0000_0010).unwrap(),
        ));
        assert_eq!(
            authoritative_lowering_role(identity).unwrap_err(),
            RichBridgeError::UnsupportedOrResearchIdentity
        );
    }

    #[test]
    fn bridge_source_has_no_identity_decode_or_legacy_semantic_route() {
        let source = include_str!("sens_rich_bridge.rs");
        let forbidden = [
            ["packed", "_bits("].concat(),
            ["Sid", "8"].concat(),
            ["Sens", "8"].concat(),
            ["compiler_execution_", "role("].concat(),
            ["domain_identity_for_", "surface"].concat(),
        ];
        for forbidden in &forbidden {
            assert!(
                !source.contains(forbidden),
                "rich bridge reintroduced forbidden semantic route: {forbidden}"
            );
        }
        assert!(source.contains("sens::compiler_semantic_input_from_sens("));
        assert!(source.contains("select_rich_compiler_mechanism(authoritative.lowering_role)"));
    }
}
