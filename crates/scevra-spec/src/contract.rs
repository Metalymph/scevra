//! Core typed representation of a Scevra Contract.

use std::collections::BTreeMap;

use crate::argument::{Argument, ReadArgument};
use crate::identity::{ContractVersion, Identifier, PrimitiveId};
use crate::policy::{PermissionRequirements, ResourceRequirements};
use crate::reference::ValueReference;
use crate::value::Value;

/// A primitive invocation within a contract.
///
/// Primitive availability, argument compatibility and access
/// constraints are verified during compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallStep {
    /// Unique step identity within the contract.
    pub id: Identifier,

    /// Versioned primitive identity.
    pub primitive: PrimitiveId,

    /// Named primitive arguments.
    pub args: BTreeMap<Identifier, Argument>,
}

/// An ordered predicate check within a contract.
///
/// Mutable arguments cannot be represented. Predicate purity
/// and boolean result compatibility require semantic verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckStep {
    /// Unique step identity within the contract.
    pub id: Identifier,

    /// Versioned predicate primitive identity.
    pub primitive: PrimitiveId,

    /// Named read-only predicate arguments.
    pub args: BTreeMap<Identifier, ReadArgument>,
}

/// An ordered operation in the Specification Tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// A primitive invocation.
    Call(CallStep),

    /// A predicate check that gates subsequent execution.
    Check(CheckStep),
}

impl Step {
    /// Returns the identity of this step.
    pub fn id(&self) -> &Identifier {
        match self {
            Self::Call(step) => &step.id,
            Self::Check(step) => &step.id,
        }
    }

    /// Returns the primitive identity associated with this step.
    pub fn primitive(&self) -> &PrimitiveId {
        match self {
            Self::Call(step) => &step.primitive,
            Self::Check(step) => &step.primitive,
        }
    }

    /// Returns whether this step is a primitive invocation.
    pub fn is_call(&self) -> bool {
        matches!(self, Self::Call(_))
    }

    /// Returns whether this step is a predicate check.
    pub fn is_check(&self) -> bool {
        matches!(self, Self::Check(_))
    }
}

/// The core typed representation of a Scevra Contract.
///
/// Named collections use deterministic key ordering.
/// Steps preserve their original declaration order.
///
/// Construction does not imply structural or semantic validity.
/// Permission and resource requirements do not grant host privileges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contract {
    /// Contract specification version.
    pub version: ContractVersion,

    /// Contract identity.
    pub id: Identifier,

    /// Optional environmental permission requirements.
    pub permissions: Option<PermissionRequirements>,

    /// Optional resource requirements.
    pub resources: Option<ResourceRequirements>,

    /// Named initial values.
    pub inputs: BTreeMap<Identifier, Value>,

    /// Operations in their declared execution order.
    pub steps: Vec<Step>,

    /// Named references resolved against the final task state.
    pub outputs: BTreeMap<Identifier, ValueReference>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::NumericValue;
    use crate::value::ScalarValue;

    fn id(value: &str) -> Identifier {
        Identifier::new(value).unwrap()
    }

    fn primitive(value: &str) -> PrimitiveId {
        PrimitiveId::parse(value).unwrap()
    }

    fn reference(value: &str) -> ValueReference {
        ValueReference::parse(value).unwrap()
    }

    fn integer(value: i64) -> Value {
        Value::Scalar(ScalarValue::Numeric(NumericValue::Int(value)))
    }

    fn empty_contract() -> Contract {
        Contract {
            version: ContractVersion::V0,
            id: id("example"),
            permissions: None,
            resources: None,
            inputs: BTreeMap::new(),
            steps: Vec::new(),
            outputs: BTreeMap::new(),
        }
    }

    #[test]
    fn represents_empty_contract() {
        let contract = empty_contract();

        assert_eq!(contract.version, ContractVersion::V0);
        assert_eq!(contract.id.as_str(), "example");
        assert_eq!(contract.permissions, None);
        assert_eq!(contract.resources, None);
        assert!(contract.inputs.is_empty());
        assert!(contract.steps.is_empty());
        assert!(contract.outputs.is_empty());
    }

    #[test]
    fn preserves_step_declaration_order() {
        let mut contract = empty_contract();

        contract.steps.push(Step::Call(CallStep {
            id: id("z-first"),
            primitive: primitive("int.add@1"),
            args: BTreeMap::new(),
        }));

        contract.steps.push(Step::Check(CheckStep {
            id: id("a-second"),
            primitive: primitive("int.eq@1"),
            args: BTreeMap::new(),
        }));

        assert_eq!(contract.steps[0].id().as_str(), "z-first");
        assert_eq!(contract.steps[1].id().as_str(), "a-second");

        assert!(contract.steps[0].is_call());
        assert!(!contract.steps[0].is_check());
        assert!(contract.steps[1].is_check());
        assert!(!contract.steps[1].is_call());

        assert_eq!(contract.steps[0].primitive(), &primitive("int.add@1"),);

        assert_eq!(contract.steps[1].primitive(), &primitive("int.eq@1"),);
    }

    #[test]
    fn named_inputs_have_deterministic_order() {
        let mut contract = empty_contract();

        contract.inputs.insert(id("zeta"), integer(1));
        contract.inputs.insert(id("alpha"), integer(2));
        contract.inputs.insert(id("middle"), integer(3));

        let names: Vec<_> = contract.inputs.keys().map(Identifier::as_str).collect();

        assert_eq!(names, vec!["alpha", "middle", "zeta"]);
    }

    #[test]
    fn call_supports_all_argument_modes() {
        let mut args = BTreeMap::new();

        args.insert(id("literal"), Argument::Literal(integer(42)));

        args.insert(id("shared"), Argument::Ref(reference("inputs.source")));

        args.insert(id("exclusive"), Argument::InOut(reference("inputs.target")));

        let step = CallStep {
            id: id("modify"),
            primitive: primitive("example.modify@1"),
            args,
        };

        assert_eq!(
            step.args.get(&id("literal")),
            Some(&Argument::Literal(integer(42))),
        );

        assert_eq!(
            step.args.get(&id("shared")),
            Some(&Argument::Ref(reference("inputs.source"))),
        );

        assert_eq!(
            step.args.get(&id("exclusive")),
            Some(&Argument::InOut(reference("inputs.target"))),
        );
    }

    #[test]
    fn check_supports_read_only_arguments() {
        let mut args = BTreeMap::new();

        args.insert(
            id("left"),
            ReadArgument::Ref(reference("steps.compute.result")),
        );

        args.insert(id("right"), ReadArgument::Literal(integer(42)));

        let step = CheckStep {
            id: id("verify"),
            primitive: primitive("int.eq@1"),
            args,
        };

        assert_eq!(
            step.args.get(&id("left")),
            Some(&ReadArgument::Ref(reference("steps.compute.result"),)),
        );

        assert_eq!(
            step.args.get(&id("right")),
            Some(&ReadArgument::Literal(integer(42))),
        );
    }

    #[test]
    fn outputs_preserve_symbolic_references() {
        let mut contract = empty_contract();

        contract
            .outputs
            .insert(id("original"), reference("inputs.source"));

        contract
            .outputs
            .insert(id("result"), reference("steps.compute.result"));

        assert_eq!(
            contract.outputs.get(&id("original")),
            Some(&reference("inputs.source")),
        );

        assert_eq!(
            contract.outputs.get(&id("result")),
            Some(&reference("steps.compute.result")),
        );
    }
}
