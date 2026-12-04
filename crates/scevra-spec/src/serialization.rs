//! Lossless serialization of typed contract components.
//!
//! JSON numeric lexemes are preserved until target resolution.

use serde::ser::{Error as _, SerializeMap};
use serde::{Serialize, Serializer};
use serde_json::value::RawValue;

use crate::argument::{Argument, ReadArgument};
use crate::identity::{ContractVersion, Identifier, PrimitiveId};
use crate::numeric::{FloatLiteral, NumericValue};
use crate::policy::{PermissionRequirements, ResourceRequirements};
use crate::reference::ValueReference;
use crate::types::{ScalarType, ValueType};
use crate::value::{ArrayValue, ScalarValue, Value};

impl Serialize for Identifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl Serialize for ContractVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u32(self.as_u32())
    }
}

impl Serialize for PrimitiveId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{}@{}", self.name(), self.version(),))
    }
}

impl Serialize for ValueReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl Serialize for ScalarType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(match self {
            Self::Bool => "Bool",
            Self::String => "String",
            Self::Int => "Int",
            Self::UInt => "UInt",
            Self::Float => "Float",
        })
    }
}

impl Serialize for ValueType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Scalar(scalar) => scalar.serialize(serializer),

            Self::Array { element, length } => {
                let mut map = serializer.serialize_map(Some(2))?;

                map.serialize_entry("array", element)?;
                map.serialize_entry("length", length)?;

                map.end()
            }
        }
    }
}

/// A borrowed floating-point payload encoded as raw JSON.
///
/// This representation is specific to the JSON codec.
struct FloatPayload<'a>(&'a FloatLiteral);

impl Serialize for FloatPayload<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let raw: &RawValue = serde_json::from_str(self.0.as_str()).map_err(S::Error::custom)?;

        raw.serialize(serializer)
    }
}

/// A borrowed value without its surrounding type record.
///
/// Only used inside records that preserve the abstract type.
struct ValuePayload<'a>(&'a Value);

impl Serialize for ValuePayload<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.0 {
            Value::Scalar(value) => serialize_scalar(value, serializer),

            Value::Array(value) => serialize_array(value, serializer),
        }
    }
}

fn serialize_scalar<S>(value: &ScalarValue, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        ScalarValue::Bool(value) => serializer.serialize_bool(*value),

        ScalarValue::String(value) => serializer.serialize_str(value),

        ScalarValue::Numeric(NumericValue::Int(value)) => serializer.serialize_i64(*value),

        ScalarValue::Numeric(NumericValue::UInt(value)) => serializer.serialize_u64(*value),

        ScalarValue::Numeric(NumericValue::Float(value)) => {
            FloatPayload(value).serialize(serializer)
        }
    }
}

fn serialize_array<S>(value: &ArrayValue, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        ArrayValue::Bool(values) => values.serialize(serializer),

        ArrayValue::String(values) => values.serialize(serializer),

        ArrayValue::Int(values) => values.serialize(serializer),

        ArrayValue::UInt(values) => values.serialize(serializer),

        ArrayValue::Float(values) => serializer.collect_seq(values.iter().map(FloatPayload)),
    }
}

/// Serializes a value using the Contract TypedValue grammar.
impl Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(2))?;

        map.serialize_entry("type", &self.value_type())?;
        map.serialize_entry("value", &ValuePayload(self))?;

        map.end()
    }
}

fn serialize_literal<S>(value: &Value, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let mut map = serializer.serialize_map(Some(2))?;

    map.serialize_entry("literal", &ValuePayload(value))?;
    map.serialize_entry("type", &value.value_type())?;

    map.end()
}

fn serialize_reference<S>(
    field: &'static str,
    reference: &ValueReference,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let mut map = serializer.serialize_map(Some(1))?;

    map.serialize_entry(field, reference)?;

    map.end()
}

impl Serialize for Argument {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Literal(value) => serialize_literal(value, serializer),

            Self::Ref(reference) => serialize_reference("ref", reference, serializer),

            Self::InOut(reference) => serialize_reference("inout", reference, serializer),
        }
    }
}

impl Serialize for ReadArgument {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Literal(value) => serialize_literal(value, serializer),

            Self::Ref(reference) => serialize_reference("ref", reference, serializer),
        }
    }
}

impl Serialize for PermissionRequirements {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_map(Some(0))?.end()
    }
}

impl Serialize for ResourceRequirements {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let count = usize::from(self.parallelism.is_some());

        let mut map = serializer.serialize_map(Some(count))?;

        if let Some(parallelism) = self.parallelism {
            map.serialize_entry("parallelism", &parallelism)?;
        }

        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_str, to_string};

    #[test]
    fn serializes_validated_identities() {
        let id = Identifier::new("source").unwrap();

        assert_eq!(to_string(&id).unwrap(), r#""source""#,);

        assert_eq!(
            from_str::<Identifier>(&to_string(&id).unwrap()).unwrap(),
            id,
        );

        let primitive = PrimitiveId::parse("text.replace@1").unwrap();

        assert_eq!(to_string(&primitive).unwrap(), r#""text.replace@1""#,);

        assert_eq!(
            from_str::<PrimitiveId>(&to_string(&primitive).unwrap()).unwrap(),
            primitive,
        );

        assert_eq!(to_string(&ContractVersion::V0).unwrap(), "0",);

        let reference = ValueReference::parse("steps.compute.result").unwrap();

        assert_eq!(to_string(&reference).unwrap(), r#""steps.compute.result""#,);

        assert_eq!(
            from_str::<ValueReference>(&to_string(&reference).unwrap()).unwrap(),
            reference,
        );
    }

    #[test]
    fn round_trips_abstract_types() {
        for scalar in [
            ScalarType::Bool,
            ScalarType::String,
            ScalarType::Int,
            ScalarType::UInt,
            ScalarType::Float,
        ] {
            for value_type in [
                ValueType::Scalar(scalar),
                ValueType::Array {
                    element: scalar,
                    length: 0,
                },
                ValueType::Array {
                    element: scalar,
                    length: 3,
                },
            ] {
                let json = to_string(&value_type).unwrap();

                assert_eq!(from_str::<ValueType>(&json).unwrap(), value_type,);
            }
        }
    }

    #[test]
    fn round_trips_typed_scalar_and_array_values() {
        for json in [
            r#"{"type":"Bool","value":true}"#,
            r#"{"type":"String","value":"hello"}"#,
            r#"{"type":"Int","value":-9223372036854775808}"#,
            r#"{"type":"UInt","value":18446744073709551615}"#,
            r#"{"type":{"array":"Bool","length":2},"value":[true,false]}"#,
            r#"{"type":{"array":"String","length":2},"value":["a","b"]}"#,
            r#"{"type":{"array":"Int","length":2},"value":[1,-2]}"#,
            r#"{"type":{"array":"UInt","length":2},"value":[0,18446744073709551615]}"#,
            r#"{"type":{"array":"Float","length":0},"value":[]}"#,
        ] {
            let raw: &RawValue = from_str(json).unwrap();

            let value = Value::from_json_typed(raw).unwrap();

            let encoded = to_string(&value).unwrap();

            assert_eq!(encoded, json);

            let raw: &RawValue = from_str(&encoded).unwrap();

            assert_eq!(Value::from_json_typed(raw).unwrap(), value,);
        }
    }

    #[test]
    fn preserves_float_lexemes_in_serialized_values() {
        for lexeme in [
            "1.00000000000000000000000000001",
            "1.500",
            "-0.0",
            "1E+10",
            "1e9999",
            "1e-9999",
        ] {
            let literal = FloatLiteral::parse(lexeme).unwrap();

            let value = Value::Scalar(ScalarValue::Numeric(NumericValue::Float(literal)));

            let encoded = to_string(&value).unwrap();

            assert_eq!(encoded, format!(r#"{{"type":"Float","value":{lexeme}}}"#),);

            let raw: &RawValue = from_str(&encoded).unwrap();

            assert_eq!(Value::from_json_typed(raw).unwrap(), value,);
        }

        let json = r#"{"type":{"array":"Float","length":3},"value":[1.500,-0.0,1e9999]}"#;

        let raw: &RawValue = from_str(json).unwrap();

        let value = Value::from_json_typed(raw).unwrap();

        assert_eq!(to_string(&value).unwrap(), json);
    }

    #[test]
    fn round_trips_all_argument_access_modes() {
        for json in [
            r#"{"literal":42}"#,
            r#"{"literal":42,"type":"UInt"}"#,
            r#"{"literal":1.500}"#,
            r#"{"literal":[],"type":{"array":"UInt","length":0}}"#,
            r#"{"ref":"inputs.source"}"#,
            r#"{"inout":"steps.compute.result"}"#,
        ] {
            let value = from_str::<Argument>(json).unwrap();

            let encoded = to_string(&value).unwrap();

            assert_eq!(from_str::<Argument>(&encoded).unwrap(), value,);
        }

        for json in [r#"{"literal":1.500}"#, r#"{"ref":"inputs.source"}"#] {
            let value = from_str::<ReadArgument>(json).unwrap();

            let encoded = to_string(&value).unwrap();

            assert_eq!(from_str::<ReadArgument>(&encoded).unwrap(), value,);
        }

        let inferred = from_str::<Argument>(r#"{"literal":42}"#).unwrap();

        assert_eq!(
            to_string(&inferred).unwrap(),
            r#"{"literal":42,"type":"Int"}"#,
        );
    }

    #[test]
    fn serializes_policy_requirements_without_null() {
        assert_eq!(to_string(&PermissionRequirements {}).unwrap(), "{}",);

        for (parallelism, expected) in [
            (None, "{}"),
            (Some(false), r#"{"parallelism":false}"#),
            (Some(true), r#"{"parallelism":true}"#),
        ] {
            let resources = ResourceRequirements { parallelism };

            let encoded = to_string(&resources).unwrap();

            assert_eq!(encoded, expected);

            assert_eq!(
                from_str::<ResourceRequirements>(&encoded).unwrap(),
                resources,
            );
        }
    }
}
