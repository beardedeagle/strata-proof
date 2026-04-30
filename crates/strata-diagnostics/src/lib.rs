#![forbid(unsafe_code)]

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiagnosticCode {
    UnsupportedFeature,
    UnsupportedClaimSurface,
    AuthorityDenied,
    ArchiveValidationFailed,
    TypehashMismatch,
    AttestationVerificationFailed,
    FeatureDeclarationMismatch,
    IfcViolation,
    ConstantTimeViolation,
    RevocationObservedDenied,
    RuntimeInvariantFailed,
}

impl DiagnosticCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedFeature => "unsupported_feature",
            Self::UnsupportedClaimSurface => "unsupported_claim_surface",
            Self::AuthorityDenied => "authority_denied",
            Self::ArchiveValidationFailed => "archive_validation_failed",
            Self::TypehashMismatch => "typehash_mismatch",
            Self::AttestationVerificationFailed => "attestation_verification_failed",
            Self::FeatureDeclarationMismatch => "feature_declaration_mismatch",
            Self::IfcViolation => "ifc_violation",
            Self::ConstantTimeViolation => "constant_time_violation",
            Self::RevocationObservedDenied => "revocation_observed_denied",
            Self::RuntimeInvariantFailed => "runtime_invariant_failed",
        }
    }
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceSpan {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub message: String,
    pub primary_span: Option<SourceSpan>,
}

impl Diagnostic {
    pub fn error(code: DiagnosticCode, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            primary_span: None,
        }
    }

    pub fn with_span(mut self, line: usize, column: usize) -> Self {
        self.primary_span = Some(SourceSpan { line, column });
        self
    }
}
