//! Stable machine-readable specification diagnostics.

use std::fmt;

use crate::contract_decode::ContractDecodeError;
use crate::contract_encode::ContractEncodeError;
use crate::validation::{ReferenceProblem, StructuralError};

/// Stable diagnostic classifications for specification operations.
///
/// Codes describe failure categories independently of human-readable
/// messages. Additional categories may be introduced in future versions.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpecErrorCode {
    /// Input exceeds the configured byte limit.
    InputTooLarge,

    /// JSON exceeds the configured nesting limit.
    NestingTooDeep,

    /// Invalid JSON or incompatible contract grammar.
    InvalidJson,

    /// Duplicate step identity.
    DuplicateStep,

    /// Reference to an undeclared input.
    UnknownInput,

    /// Reference to an undeclared step.
    UnknownStep,

    /// Reference to the current step or a future step.
    ForwardReference,

    /// Reference to an unavailable check result.
    CheckResult,

    /// JSON serialization failure.
    Serialization,

    /// Output writer failure.
    OutputIo,
}

impl SpecErrorCode {
    /// Returns the stable machine-readable diagnostic identifier.
    ///
    /// The string representation does not depend on error messages,
    /// source positions or the Rust enum discriminant.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InputTooLarge => "spec.decode.input_too_large",
            Self::NestingTooDeep => "spec.decode.nesting_too_deep",
            Self::InvalidJson => "spec.decode.invalid_json",
            Self::DuplicateStep => "spec.structure.duplicate_step",
            Self::UnknownInput => "spec.structure.unknown_input",
            Self::UnknownStep => "spec.structure.unknown_step",
            Self::ForwardReference => "spec.structure.forward_reference",
            Self::CheckResult => "spec.structure.check_result",
            Self::Serialization => "spec.encode.serialization",
            Self::OutputIo => "spec.encode.io",
        }
    }
}

impl fmt::Display for SpecErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ReferenceProblem {
    /// Returns the stable diagnostic code for this reference problem.
    pub const fn code(self) -> SpecErrorCode {
        match self {
            Self::UnknownInput => SpecErrorCode::UnknownInput,
            Self::UnknownStep => SpecErrorCode::UnknownStep,
            Self::ForwardReference => SpecErrorCode::ForwardReference,
            Self::CheckResult => SpecErrorCode::CheckResult,
        }
    }
}

impl StructuralError {
    /// Returns the stable diagnostic code for this structural failure.
    pub const fn code(&self) -> SpecErrorCode {
        match self {
            Self::DuplicateStep { .. } => SpecErrorCode::DuplicateStep,

            Self::InvalidReference { problem, .. } => problem.code(),
        }
    }
}

impl ContractDecodeError {
    /// Returns the stable diagnostic code for this decoding failure.
    pub const fn code(&self) -> SpecErrorCode {
        match self {
            Self::InputTooLarge { .. } => SpecErrorCode::InputTooLarge,

            Self::NestingTooDeep { .. } => SpecErrorCode::NestingTooDeep,

            Self::Json(_) => SpecErrorCode::InvalidJson,

            Self::Structural(error) => error.code(),
        }
    }
}

impl ContractEncodeError {
    /// Returns the stable diagnostic code for this encoding failure.
    pub fn code(&self) -> SpecErrorCode {
        match self {
            Self::Structural(error) => error.code(),

            Self::Json(error) if error.is_io() => SpecErrorCode::OutputIo,

            Self::Json(_) => SpecErrorCode::Serialization,
        }
    }
}
