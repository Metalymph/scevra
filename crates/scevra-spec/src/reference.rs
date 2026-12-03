//! Validated symbolic references to contract values.

use crate::identity::Identifier;
use std::fmt;

/// A symbolic reference to a contract value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValueReference {
    /// A declared input value.
    Input(Identifier),

    /// An output produced by a primitive call.
    StepOutput {
        /// Producing step identity.
        step: Identifier,
        /// Primitive output identity.
        output: Identifier,
    },
}

/// An invalid symbolic reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceError {
    /// Unsupported reference path structure.
    InvalidPath,
    /// Invalid identifier within the path.
    InvalidIdentifier,
}

impl fmt::Display for ReferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath => f.write_str("invalid reference path"),
            Self::InvalidIdentifier => f.write_str("invalid reference identifier"),
        }
    }
}

impl std::error::Error for ReferenceError {}

impl ValueReference {
    /// Parses `inputs.<id>` or `steps.<step_id>.<output_id>`.
    ///
    /// Validates syntax, not the existence of the referenced value.
    pub fn parse(value: &str) -> Result<Self, ReferenceError> {
        let mut parts = value.split('.');

        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some("inputs"), Some(input), None, None) => Ok(Self::Input(parse_identifier(input)?)),
            (Some("steps"), Some(step), Some(output), None) => Ok(Self::StepOutput {
                step: parse_identifier(step)?,
                output: parse_identifier(output)?,
            }),
            _ => Err(ReferenceError::InvalidPath),
        }
    }
}

fn parse_identifier(value: &str) -> Result<Identifier, ReferenceError> {
    Identifier::new(value).map_err(|_| ReferenceError::InvalidIdentifier)
}

impl fmt::Display for ValueReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(input) => {
                write!(f, "inputs.{}", input.as_str())
            }
            Self::StepOutput { step, output } => {
                write!(f, "steps.{}.{}", step.as_str(), output.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_input_reference() {
        assert_eq!(
            ValueReference::parse("inputs.source").unwrap(),
            ValueReference::Input(Identifier::new("source").unwrap())
        );
    }

    #[test]
    fn parses_step_output_reference() {
        assert_eq!(
            ValueReference::parse("steps.replace.text").unwrap(),
            ValueReference::StepOutput {
                step: Identifier::new("replace").unwrap(),
                output: Identifier::new("text").unwrap(),
            }
        );
    }

    #[test]
    fn preserves_reference_paths() {
        for path in [
            "inputs.source",
            "inputs.a0",
            "steps.replace.text",
            "steps.step-1.result_value",
        ] {
            assert_eq!(ValueReference::parse(path).unwrap().to_string(), path);
        }
    }

    #[test]
    fn rejects_invalid_references() {
        for path in [
            "",
            "source",
            "inputs",
            "inputs.",
            "inputs.Source",
            "inputs.1source",
            "inputs.source.extra",
            "inputs.*",
            "inputs.source[0]",
            "inputs.caffè",
            "steps",
            "steps.replace",
            "steps.replace.",
            "steps..text",
            "steps.replace.text.extra",
            "steps.replace.*",
            "outputs.result",
            " inputs.source",
            "inputs.source ",
        ] {
            assert!(
                ValueReference::parse(path).is_err(),
                "unexpected valid reference: {path}"
            );
        }
    }
}
