//! Structural validation independent of the primitive catalog.

use std::collections::BTreeMap;
use std::fmt;

use crate::argument::{Argument, ReadArgument};
use crate::contract::{Contract, Step};
use crate::identity::Identifier;
use crate::reference::ValueReference;

/// Location of a symbolic reference within a contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceSite {
    /// An argument belonging to an ordered step.
    StepArgument {
        /// Zero-based step index.
        step_index: usize,
        /// Argument identity.
        argument: Identifier,
    },

    /// A named contract output.
    Output(Identifier),
}

impl fmt::Display for ReferenceSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StepArgument {
                step_index,
                argument,
            } => write!(f, "steps[{step_index}].args.{}", argument.as_str(),),

            Self::Output(output) => {
                write!(f, "outputs.{}", output.as_str())
            }
        }
    }
}

/// Reason why a symbolic reference is structurally invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceProblem {
    /// The referenced input is not declared.
    UnknownInput,

    /// The referenced step does not exist.
    UnknownStep,

    /// The referenced step is the current step or a future step.
    ForwardReference,

    /// Checks do not expose referenceable output values.
    CheckResult,
}

impl fmt::Display for ReferenceProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownInput => "unknown input",
            Self::UnknownStep => "unknown step",
            Self::ForwardReference => "forward or self reference",
            Self::CheckResult => "reference to a check result",
        })
    }
}

/// Failure of a structural contract invariant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuralError {
    /// Two steps declare the same identity.
    DuplicateStep {
        /// Duplicated step identity.
        id: Identifier,
        /// Index of the first declaration.
        first_index: usize,
        /// Index of the duplicate declaration.
        duplicate_index: usize,
    },

    /// A reference violates the contract structure.
    InvalidReference {
        /// Logical location of the reference.
        site: ReferenceSite,
        /// Rejected symbolic reference.
        reference: ValueReference,
        /// Cause of the rejection.
        problem: ReferenceProblem,
    },
}

impl fmt::Display for StructuralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateStep {
                id,
                first_index,
                duplicate_index,
            } => write!(
                f,
                "duplicate step {} at indices \
                 {first_index} and {duplicate_index}",
                id.as_str(),
            ),

            Self::InvalidReference {
                site,
                reference,
                problem,
            } => write!(f, "invalid reference {reference} at {site}: {problem}",),
        }
    }
}

impl std::error::Error for StructuralError {}

impl Contract {
    /// Validates contract structure without a primitive catalog.
    ///
    /// Checks step identity uniqueness, input references,
    /// ordered step dependencies and final output references.
    ///
    /// Primitive existence, output identities, signatures,
    /// predicate purity and access compatibility are deferred
    /// to semantic compilation.
    ///
    /// # Errors
    ///
    /// Returns the first structural violation in deterministic
    /// validation order.
    pub fn validate_structure(&self) -> Result<(), StructuralError> {
        let mut steps = BTreeMap::new();

        // Index step identities and detect duplicates first.
        for (index, step) in self.steps.iter().enumerate() {
            if let Some((first_index, _)) =
                steps.insert(step.id().as_str(), (index, step.is_check()))
            {
                return Err(StructuralError::DuplicateStep {
                    id: step.id().clone(),
                    first_index,
                    duplicate_index: index,
                });
            }
        }

        // Validate references in declaration order.
        for (index, step) in self.steps.iter().enumerate() {
            match step {
                Step::Call(call) => {
                    for (argument, value) in &call.args {
                        let reference = match value {
                            Argument::Literal(_) => continue,
                            Argument::Ref(reference) | Argument::InOut(reference) => reference,
                        };

                        self.validate_reference(&steps, index, reference, || {
                            ReferenceSite::StepArgument {
                                step_index: index,
                                argument: argument.clone(),
                            }
                        })?;
                    }
                }

                Step::Check(check) => {
                    for (argument, value) in &check.args {
                        let reference = match value {
                            ReadArgument::Literal(_) => continue,
                            ReadArgument::Ref(reference) => reference,
                        };

                        self.validate_reference(&steps, index, reference, || {
                            ReferenceSite::StepArgument {
                                step_index: index,
                                argument: argument.clone(),
                            }
                        })?;
                    }
                }
            }
        }

        // Outputs resolve against the final contract state.
        for (output, reference) in &self.outputs {
            self.validate_reference(&steps, self.steps.len(), reference, || {
                ReferenceSite::Output(output.clone())
            })?;
        }

        Ok(())
    }

    fn validate_reference(
        &self,
        steps: &BTreeMap<&str, (usize, bool)>,
        before: usize,
        reference: &ValueReference,
        site: impl FnOnce() -> ReferenceSite,
    ) -> Result<(), StructuralError> {
        let problem = match reference {
            ValueReference::Input(input) => {
                if self.inputs.contains_key(input) {
                    return Ok(());
                }

                ReferenceProblem::UnknownInput
            }

            ValueReference::StepOutput { step, .. } => match steps.get(step.as_str()) {
                None => ReferenceProblem::UnknownStep,

                Some(&(index, _)) if index >= before => ReferenceProblem::ForwardReference,

                Some(&(_, true)) => ReferenceProblem::CheckResult,

                Some(&(_, false)) => return Ok(()),
            },
        };

        Err(StructuralError::InvalidReference {
            site: site(),
            reference: reference.clone(),
            problem,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::contract::{CallStep, CheckStep};
    use crate::identity::{ContractVersion, PrimitiveId};
    use crate::numeric::NumericValue;
    use crate::value::{ScalarValue, Value};

    fn id(value: &str) -> Identifier {
        Identifier::new(value).unwrap()
    }

    fn reference(value: &str) -> ValueReference {
        ValueReference::parse(value).unwrap()
    }

    fn empty() -> Contract {
        Contract {
            version: ContractVersion::V0,
            id: id("validation"),
            permissions: None,
            resources: None,
            inputs: BTreeMap::new(),
            steps: Vec::new(),
            outputs: BTreeMap::new(),
        }
    }

    fn call(name: &str, argument: Option<Argument>) -> Step {
        let args = argument
            .map(|value| BTreeMap::from([(id("value"), value)]))
            .unwrap_or_default();

        Step::Call(CallStep {
            id: id(name),
            primitive: PrimitiveId::parse("example.call@1").unwrap(),
            args,
        })
    }

    fn check(name: &str, argument: Option<ReadArgument>) -> Step {
        let args = argument
            .map(|value| BTreeMap::from([(id("value"), value)]))
            .unwrap_or_default();

        Step::Check(CheckStep {
            id: id(name),
            primitive: PrimitiveId::parse("example.check@1").unwrap(),
            args,
        })
    }

    fn assert_problem(contract: &Contract, expected: ReferenceProblem) {
        match contract.validate_structure() {
            Err(StructuralError::InvalidReference { problem, .. }) => assert_eq!(problem, expected),

            result => panic!("unexpected validation result: {result:?}"),
        }
    }

    #[test]
    fn accepts_empty_contract() {
        assert!(empty().validate_structure().is_ok());
    }

    #[test]
    fn accepts_ordered_references_without_catalog() {
        let mut contract = empty();

        contract.inputs.insert(
            id("source"),
            Value::Scalar(ScalarValue::Numeric(NumericValue::Int(42))),
        );

        contract.steps = vec![
            call("first", Some(Argument::InOut(reference("inputs.source")))),
            call(
                "second",
                Some(Argument::Ref(reference("steps.first.result"))),
            ),
            check(
                "verify",
                Some(ReadArgument::Ref(reference("steps.second.result"))),
            ),
        ];

        contract
            .outputs
            .insert(id("result"), reference("steps.second.result"));

        contract
            .outputs
            .insert(id("source"), reference("inputs.source"));

        assert!(contract.validate_structure().is_ok());
    }

    #[test]
    fn rejects_duplicate_step_identities() {
        let mut contract = empty();

        contract.steps = vec![call("duplicate", None), check("duplicate", None)];

        assert_eq!(
            contract.validate_structure(),
            Err(StructuralError::DuplicateStep {
                id: id("duplicate"),
                first_index: 0,
                duplicate_index: 1,
            }),
        );
    }

    #[test]
    fn rejects_unknown_input_references() {
        let mut contract = empty();

        contract.steps.push(call(
            "modify",
            Some(Argument::InOut(reference("inputs.missing"))),
        ));

        assert_eq!(
            contract.validate_structure(),
            Err(StructuralError::InvalidReference {
                site: ReferenceSite::StepArgument {
                    step_index: 0,
                    argument: id("value"),
                },
                reference: reference("inputs.missing"),
                problem: ReferenceProblem::UnknownInput,
            }),
        );
    }

    #[test]
    fn rejects_unknown_step_references() {
        let mut contract = empty();

        contract.steps.push(call(
            "consume",
            Some(Argument::Ref(reference("steps.missing.result"))),
        ));

        assert_problem(&contract, ReferenceProblem::UnknownStep);
    }

    #[test]
    fn rejects_forward_and_self_references() {
        for target in ["steps.first.result", "steps.second.result"] {
            let mut contract = empty();

            contract.steps = vec![
                call("first", Some(Argument::Ref(reference(target)))),
                call("second", None),
            ];

            assert_problem(&contract, ReferenceProblem::ForwardReference);
        }
    }

    #[test]
    fn rejects_check_result_references() {
        let mut contract = empty();

        contract.steps = vec![
            check("verify", None),
            call(
                "consume",
                Some(Argument::Ref(reference("steps.verify.result"))),
            ),
        ];

        assert_problem(&contract, ReferenceProblem::CheckResult);
    }

    #[test]
    fn validates_final_output_references() {
        for (target, expected) in [
            ("inputs.missing", ReferenceProblem::UnknownInput),
            ("steps.missing.result", ReferenceProblem::UnknownStep),
            ("steps.verify.result", ReferenceProblem::CheckResult),
        ] {
            let mut contract = empty();

            contract.steps.push(check("verify", None));

            contract.outputs.insert(id("result"), reference(target));

            assert_eq!(
                contract.validate_structure(),
                Err(StructuralError::InvalidReference {
                    site: ReferenceSite::Output(id("result")),
                    reference: reference(target),
                    problem: expected,
                }),
            );
        }
    }
}
