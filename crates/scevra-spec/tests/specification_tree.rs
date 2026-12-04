//! Integration tests for the public Specification Tree API.

use std::collections::BTreeMap;

use scevra_spec::{
    Argument, ArrayValue, CallStep, CheckStep, Contract, ContractVersion, FloatLiteral, Identifier,
    NumericValue, PrimitiveId, ReadArgument, ScalarType, ScalarValue, Step, Value, ValueReference,
    ValueType,
};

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

#[test]
fn constructs_typed_contract_through_public_api() {
    let contract = Contract {
        version: ContractVersion::V0,
        id: id("compute"),
        permissions: Some(scevra_spec::PermissionRequirements {}),
        resources: Some(scevra_spec::ResourceRequirements {
            parallelism: Some(false),
        }),

        inputs: BTreeMap::from([(id("number"), integer(21))]),

        steps: vec![
            Step::Call(CallStep {
                id: id("double"),
                primitive: primitive("int.add@1"),
                args: BTreeMap::from([
                    (id("left"), Argument::Ref(reference("inputs.number"))),
                    (id("right"), Argument::Literal(integer(21))),
                ]),
            }),
            Step::Check(CheckStep {
                id: id("verify"),
                primitive: primitive("int.eq@1"),
                args: BTreeMap::from([
                    (
                        id("left"),
                        ReadArgument::Ref(reference("steps.double.result")),
                    ),
                    (id("right"), ReadArgument::Literal(integer(42))),
                ]),
            }),
        ],

        outputs: BTreeMap::from([(id("result"), reference("steps.double.result"))]),
    };

    assert_eq!(contract.version.as_u32(), 0);
    assert_eq!(
        contract.permissions,
        Some(scevra_spec::PermissionRequirements {})
    );
    assert_eq!(contract.resources.unwrap().parallelism, Some(false));
    assert_eq!(contract.id.as_str(), "compute");
    assert_eq!(contract.inputs.len(), 1);
    assert_eq!(contract.steps.len(), 2);

    assert!(contract.steps[0].is_call());
    assert!(contract.steps[1].is_check());

    assert_eq!(contract.steps[0].id().as_str(), "double");
    assert_eq!(contract.steps[1].id().as_str(), "verify");

    assert_eq!(
        contract.outputs.get(&id("result")),
        Some(&reference("steps.double.result")),
    );

    assert_eq!(contract.clone(), contract);
}

#[test]
fn preserves_numeric_precision_and_array_types() {
    let lexemes = ["1.00000000000000000000000001", "-0.0", "1e9999"];

    let values = lexemes
        .iter()
        .map(|value| FloatLiteral::parse(value).unwrap())
        .collect::<Vec<_>>()
        .into_boxed_slice();

    let value = Value::Array(ArrayValue::Float(values));

    assert_eq!(
        value.value_type(),
        ValueType::Array {
            element: ScalarType::Float,
            length: 3,
        },
    );

    match value {
        Value::Array(ArrayValue::Float(values)) => {
            for (value, expected) in values.iter().zip(lexemes) {
                assert_eq!(value.as_str(), expected);
            }
        }
        _ => panic!("expected floating-point array"),
    }
}

#[test]
fn represents_exclusive_access_to_existing_values() {
    let target = reference("inputs.source");

    let call = CallStep {
        id: id("modify"),
        primitive: primitive("example.modify@1"),
        args: BTreeMap::from([(id("target"), Argument::InOut(target.clone()))]),
    };

    let check = CheckStep {
        id: id("verify"),
        primitive: primitive("example.verify@1"),
        args: BTreeMap::from([(id("target"), ReadArgument::Ref(target.clone()))]),
    };

    assert_eq!(
        call.args.get(&id("target")),
        Some(&Argument::InOut(target.clone())),
    );

    assert_eq!(
        check.args.get(&id("target")),
        Some(&ReadArgument::Ref(target)),
    );
}

#[test]
fn rejects_invalid_public_construction() {
    assert!(Identifier::new("").is_err());
    assert!(Identifier::new("Invalid").is_err());

    assert!(ContractVersion::try_from(1u32).is_err());

    assert!(PrimitiveId::parse("int.add@0").is_err());
    assert!(PrimitiveId::parse("int.add@01").is_err());

    assert!(ValueReference::parse("inputs.*").is_err());
    assert!(ValueReference::parse("steps.compute").is_err());

    assert!(FloatLiteral::parse("NaN").is_err());
    assert!(FloatLiteral::parse("42").is_err());
}
