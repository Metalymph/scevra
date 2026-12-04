//! Strict decoding of contract arguments and typed inputs.

use std::fmt;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::argument::{Argument, ReadArgument};
use crate::reference::ValueReference;
use crate::types::ValueType;
use crate::value::Value;
use crate::wire::read_fields;

impl<'de> Deserialize<'de> for ValueReference {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;

        Self::parse(&value).map_err(D::Error::custom)
    }
}

struct ArgumentVisitor;

impl<'de> Visitor<'de> for ArgumentVisitor {
    type Value = Argument;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a literal, ref or inout argument object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [literal, declared, reference, inout] =
            read_fields(map, &["literal", "type", "ref", "inout"])?;

        match (literal, declared, reference, inout) {
            (Some(raw), declared, None, None) => {
                let declared = declared
                    .map(|raw| serde_json::from_str::<ValueType>(raw.get()))
                    .transpose()
                    .map_err(A::Error::custom)?;

                Value::from_json_value(raw, declared)
                    .map(Argument::Literal)
                    .map_err(A::Error::custom)
            }

            (None, None, Some(raw), None) => serde_json::from_str::<ValueReference>(raw.get())
                .map(Argument::Ref)
                .map_err(A::Error::custom),

            (None, None, None, Some(raw)) => serde_json::from_str::<ValueReference>(raw.get())
                .map(Argument::InOut)
                .map_err(A::Error::custom),

            _ => Err(A::Error::custom(
                "expected exactly one argument access mode",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for Argument {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(ArgumentVisitor)
    }
}

impl<'de> Deserialize<'de> for ReadArgument {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match Argument::deserialize(deserializer)? {
            Argument::Literal(value) => Ok(Self::Literal(value)),

            Argument::Ref(reference) => Ok(Self::Ref(reference)),

            Argument::InOut(_) => Err(D::Error::custom("check arguments cannot use inout")),
        }
    }
}

struct TypedValueVisitor;

impl<'de> Visitor<'de> for TypedValueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object containing type and value")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [declared, value] = read_fields(map, &["type", "value"])?;

        let declared = declared.ok_or_else(|| A::Error::missing_field("type"))?;

        let value = value.ok_or_else(|| A::Error::missing_field("value"))?;

        let declared =
            serde_json::from_str::<ValueType>(declared.get()).map_err(A::Error::custom)?;

        Value::from_json_value(value, Some(declared)).map_err(A::Error::custom)
    }
}

impl Value {
    /// Decodes a contract TypedValue JSON record.
    ///
    /// Both `type` and `value` are required.
    /// The declared type must match the value representation.
    ///
    /// Global decoding budgets must be enforced by the caller.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid records, unsupported types,
    /// duplicate fields or incompatible values.
    pub fn from_json_typed(raw: &RawValue) -> Result<Self, serde_json::Error> {
        let mut decoder = serde_json::Deserializer::from_str(raw.get());

        let value = decoder.deserialize_map(TypedValueVisitor)?;

        decoder.end()?;

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::numeric::{FloatLiteral, NumericValue};
    use crate::types::ScalarType;
    use crate::value::{ArrayValue, ScalarValue};

    use serde_json::from_str;

    fn typed(json: &str) -> Result<Value, serde_json::Error> {
        let raw: &RawValue = from_str(json)?;

        Value::from_json_typed(raw)
    }

    fn integer(value: i64) -> Value {
        Value::Scalar(ScalarValue::Numeric(NumericValue::Int(value)))
    }

    #[test]
    fn decodes_literal_arguments() {
        assert_eq!(
            from_str::<Argument>(r#"{"literal":-42}"#).unwrap(),
            Argument::Literal(integer(-42)),
        );

        assert_eq!(
            from_str::<Argument>(r#"{"type":"UInt","literal":42}"#).unwrap(),
            Argument::Literal(Value::Scalar(ScalarValue::Numeric(NumericValue::UInt(42)),)),
        );

        assert_eq!(
            from_str::<Argument>(r#"{"literal":1.500}"#).unwrap(),
            Argument::Literal(Value::Scalar(ScalarValue::Numeric(NumericValue::Float(
                FloatLiteral::parse("1.500").unwrap(),
            )),)),
        );
    }

    #[test]
    fn decodes_reference_arguments() {
        let reference = ValueReference::parse("inputs.source").unwrap();

        assert_eq!(
            from_str::<Argument>(r#"{"ref":"inputs.source"}"#).unwrap(),
            Argument::Ref(reference.clone()),
        );

        assert_eq!(
            from_str::<Argument>(r#"{"inout":"inputs.source"}"#).unwrap(),
            Argument::InOut(reference),
        );
    }

    #[test]
    fn checks_accept_only_read_arguments() {
        assert_eq!(
            from_str::<ReadArgument>(r#"{"literal":42}"#).unwrap(),
            ReadArgument::Literal(integer(42)),
        );

        assert_eq!(
            from_str::<ReadArgument>(r#"{"ref":"steps.compute.result"}"#).unwrap(),
            ReadArgument::Ref(ValueReference::parse("steps.compute.result").unwrap(),),
        );

        assert!(from_str::<ReadArgument>(r#"{"inout":"inputs.source"}"#).is_err());
    }

    #[test]
    fn rejects_invalid_argument_modes() {
        for json in [
            "{}",
            "null",
            "[]",
            "42",
            r#"{"type":"Int"}"#,
            r#"{"literal":42,"ref":"inputs.source"}"#,
            r#"{"literal":42,"inout":"inputs.source"}"#,
            r#"{"ref":"inputs.a","inout":"inputs.b"}"#,
            r#"{"ref":"inputs.source","type":"Int"}"#,
            r#"{"inout":"inputs.source","type":"Int"}"#,
            r#"{"literal":null}"#,
            r#"{"literal":42,"type":null}"#,
            r#"{"literal":42,"ref":null}"#,
            r#"{"ref":null}"#,
            r#"{"inout":null}"#,
            r#"{"literal":42,"type":"Float"}"#,
            r#"{"ref":"inputs.*"}"#,
        ] {
            assert!(
                from_str::<Argument>(json).is_err(),
                "unexpected valid argument: {json}",
            );

            assert!(
                from_str::<ReadArgument>(json).is_err(),
                "unexpected valid read argument: {json}",
            );
        }
    }

    #[test]
    fn rejects_unknown_and_duplicate_argument_fields() {
        for json in [
            r#"{"literal":1,"extra":false}"#,
            r#"{"literal":1,"literal":2}"#,
            r#"{"literal":1,"\u006citeral":2}"#,
            r#"{"literal":1,"type":"Int","type":"UInt"}"#,
            r#"{"ref":"inputs.a","ref":"inputs.b"}"#,
            r#"{"inout":"inputs.a","\u0069nout":"inputs.b"}"#,
            r#"{"ref":"inputs.a","extra":null}"#,
        ] {
            assert!(
                from_str::<Argument>(json).is_err(),
                "unexpected valid record: {json}",
            );
        }
    }

    #[test]
    fn decodes_typed_values() {
        assert_eq!(
            typed(r#"{"type":"Int","value":-42}"#).unwrap(),
            integer(-42),
        );

        assert_eq!(
            typed(r#"{"value":true,"type":"Bool"}"#)
                .unwrap()
                .value_type(),
            ValueType::Scalar(ScalarType::Bool),
        );

        assert_eq!(
            typed(
                r#"{
                    "type":{"array":"Int","length":3},
                    "value":[10,20,-30]
                }"#
            )
            .unwrap(),
            Value::Array(ArrayValue::Int(vec![10, 20, -30].into_boxed_slice(),)),
        );

        assert_eq!(
            typed(
                r#"{
                    "type":{"array":"UInt","length":0},
                    "value":[]
                }"#
            )
            .unwrap(),
            Value::Array(ArrayValue::UInt(Vec::new().into_boxed_slice(),)),
        );
    }

    #[test]
    fn rejects_invalid_typed_value_records() {
        for json in [
            "{}",
            "null",
            "[]",
            r#"["Int",42]"#,
            r#"{"type":"Int"}"#,
            r#"{"value":42}"#,
            r#"{"type":null,"value":42}"#,
            r#"{"type":"Int","value":null}"#,
            r#"{"type":"Int","value":42.0}"#,
            r#"{"type":"Int","value":42,"extra":true}"#,
            r#"{"type":"Int","type":"UInt","value":42}"#,
            r#"{"type":"Int","value":1,"value":2}"#,
            r#"{"type":"Int","value":1,"\u0076alue":2}"#,
            r#"{"type":{"array":"Int","length":2},"value":[1]}"#,
        ] {
            assert!(typed(json).is_err(), "unexpected typed value: {json}",);
        }
    }

    #[test]
    fn validates_deserialized_reference_paths() {
        assert_eq!(
            from_str::<ValueReference>(r#""inputs.\u0073ource""#).unwrap(),
            ValueReference::parse("inputs.source").unwrap(),
        );

        for json in [
            r#""inputs.*""#,
            r#""inputs.source.extra""#,
            r#""steps.compute""#,
            r#""outputs.result""#,
            "null",
            "42",
            "{}",
            "[]",
        ] {
            assert!(
                from_str::<ValueReference>(json).is_err(),
                "unexpected reference: {json}",
            );
        }
    }
}
