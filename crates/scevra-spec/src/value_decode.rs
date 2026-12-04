//! Strict JSON decoding for abstract contract values.

use std::fmt;

use serde::Deserializer;
use serde::de::{self, SeqAccess, Visitor};
use serde_json::value::RawValue;

use crate::numeric::{FloatLiteral, NumericValue};
use crate::types::{ScalarType, ValueType};
use crate::value::{ArrayValue, ScalarValue, Value};

type DecodeError = serde_json::Error;

fn invalid(message: impl fmt::Display) -> DecodeError {
    de::Error::custom(message)
}

impl Value {
    /// Decodes a JSON value using an optional declared type.
    ///
    /// Untyped scalars and nonempty homogeneous arrays infer
    /// their abstract type from the JSON representation.
    ///
    /// Empty arrays require an explicit element type.
    /// Declared array lengths must match actual element counts.
    ///
    /// Floating-point lexemes are preserved without conversion.
    /// Target-dependent numeric validation is deferred.
    ///
    /// Global decoding budgets must be enforced by the caller.
    ///
    /// # Errors
    ///
    /// Returns an error for unsupported values, incompatible
    /// types, invalid numbers or array invariant violations.
    pub fn from_json_value(
        raw: &RawValue,
        declared: Option<ValueType>,
    ) -> Result<Self, serde_json::Error> {
        if raw.get().starts_with('[') {
            let array_type = match declared {
                None => None,
                Some(ValueType::Array { element, length }) => Some((element, length)),
                Some(ValueType::Scalar(_)) => {
                    return Err(invalid("expected a scalar value"));
                }
            };

            let mut decoder = serde_json::Deserializer::from_str(raw.get());

            let array = decoder.deserialize_seq(ArrayVisitor {
                declared: array_type,
            })?;

            decoder.end()?;

            Ok(Self::Array(array))
        } else {
            let scalar_type = match declared {
                None => None,
                Some(ValueType::Scalar(scalar)) => Some(scalar),
                Some(ValueType::Array { .. }) => {
                    return Err(invalid("expected an array value"));
                }
            };

            decode_scalar(raw, scalar_type).map(Self::Scalar)
        }
    }
}

fn decode_scalar(raw: &RawValue, declared: Option<ScalarType>) -> Result<ScalarValue, DecodeError> {
    let value = match raw.get().as_bytes().first().copied() {
        Some(b't' | b'f') => ScalarValue::Bool(serde_json::from_str(raw.get())?),

        Some(b'"') => ScalarValue::String(serde_json::from_str(raw.get())?),

        Some(b'-' | b'0'..=b'9') => {
            ScalarValue::Numeric(NumericValue::from_json_number(raw, declared).map_err(invalid)?)
        }

        _ => return Err(invalid("unsupported scalar value")),
    };

    if declared.is_some_and(|expected| expected != value.scalar_type()) {
        return Err(invalid("incompatible scalar type"));
    }

    Ok(value)
}

/// Temporary homogeneous storage used during decoding.
///
/// No allocation is based solely on a declared array length.
enum ArrayBuilder {
    Bool(Vec<bool>),
    String(Vec<String>),
    Int(Vec<i64>),
    UInt(Vec<u64>),
    Float(Vec<FloatLiteral>),
}

impl ArrayBuilder {
    fn new(element: ScalarType) -> Self {
        match element {
            ScalarType::Bool => Self::Bool(Vec::new()),
            ScalarType::String => Self::String(Vec::new()),
            ScalarType::Int => Self::Int(Vec::new()),
            ScalarType::UInt => Self::UInt(Vec::new()),
            ScalarType::Float => Self::Float(Vec::new()),
        }
    }

    fn push(&mut self, value: ScalarValue) -> Result<(), DecodeError> {
        match (self, value) {
            (Self::Bool(values), ScalarValue::Bool(value)) => push_value(values, value),

            (Self::String(values), ScalarValue::String(value)) => push_value(values, value),

            (Self::Int(values), ScalarValue::Numeric(NumericValue::Int(value))) => {
                push_value(values, value)
            }

            (Self::UInt(values), ScalarValue::Numeric(NumericValue::UInt(value))) => {
                push_value(values, value)
            }

            (Self::Float(values), ScalarValue::Numeric(NumericValue::Float(value))) => {
                push_value(values, value)
            }

            _ => Err(invalid("heterogeneous array elements")),
        }
    }

    fn finish(self) -> ArrayValue {
        match self {
            Self::Bool(values) => ArrayValue::Bool(values.into_boxed_slice()),

            Self::String(values) => ArrayValue::String(values.into_boxed_slice()),

            Self::Int(values) => ArrayValue::Int(values.into_boxed_slice()),

            Self::UInt(values) => ArrayValue::UInt(values.into_boxed_slice()),

            Self::Float(values) => ArrayValue::Float(values.into_boxed_slice()),
        }
    }
}

fn push_value<T>(values: &mut Vec<T>, value: T) -> Result<(), DecodeError> {
    values.try_reserve(1).map_err(invalid)?;
    values.push(value);

    Ok(())
}

struct ArrayVisitor {
    declared: Option<(ScalarType, u64)>,
}

impl<'de> Visitor<'de> for ArrayVisitor {
    type Value = ArrayValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a homogeneous array of scalar values")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let declared_length = self.declared.map(|(_, length)| length);

        if let Some(length) = declared_length {
            usize::try_from(length).map_err(de::Error::custom)?;
        }

        let mut element_type = self.declared.map(|(element, _)| element);

        let mut builder = element_type.map(ArrayBuilder::new);
        let mut count = 0u64;

        while let Some(raw) = seq.next_element::<&'de RawValue>()? {
            if declared_length.is_some_and(|length| count >= length) {
                return Err(de::Error::custom("array exceeds declared length"));
            }

            let value = decode_scalar(raw, element_type).map_err(de::Error::custom)?;

            let scalar_type = value.scalar_type();

            let storage = builder.get_or_insert_with(|| ArrayBuilder::new(scalar_type));

            storage.push(value).map_err(de::Error::custom)?;

            element_type = Some(scalar_type);

            count = count
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("array length overflow"))?;
        }

        if declared_length.is_some_and(|length| length != count) {
            return Err(de::Error::custom(
                "array length does not match declared length",
            ));
        }

        builder
            .map(ArrayBuilder::finish)
            .ok_or_else(|| de::Error::custom("empty array requires an explicit element type"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(json: &str, declared: Option<ValueType>) -> Result<Value, DecodeError> {
        let raw: &RawValue = serde_json::from_str(json)?;

        Value::from_json_value(raw, declared)
    }

    fn array_type(element: ScalarType, length: u64) -> Option<ValueType> {
        Some(ValueType::Array { element, length })
    }

    #[test]
    fn infers_scalar_values() {
        for (json, expected) in [
            ("true", ScalarValue::Bool(true)),
            ("false", ScalarValue::Bool(false)),
            (r#""hello""#, ScalarValue::String("hello".into())),
            (r#""caff\u00e8""#, ScalarValue::String("caffè".into())),
            ("-42", ScalarValue::Numeric(NumericValue::Int(-42))),
            (
                "1.50",
                ScalarValue::Numeric(NumericValue::Float(FloatLiteral::parse("1.50").unwrap())),
            ),
        ] {
            assert_eq!(decode(json, None).unwrap(), Value::Scalar(expected),);
        }
    }

    #[test]
    fn enforces_explicit_scalar_types() {
        for (json, declared) in [
            ("true", ScalarType::Bool),
            (r#""text""#, ScalarType::String),
            ("-42", ScalarType::Int),
            ("42", ScalarType::UInt),
            ("42.0", ScalarType::Float),
        ] {
            assert_eq!(
                decode(json, Some(ValueType::Scalar(declared)),)
                    .unwrap()
                    .value_type(),
                ValueType::Scalar(declared),
            );
        }

        for (json, declared) in [
            ("true", ScalarType::Int),
            ("42", ScalarType::Bool),
            ("42", ScalarType::Float),
            ("-0", ScalarType::UInt),
            ("1.0", ScalarType::Int),
            (r#""42""#, ScalarType::UInt),
        ] {
            assert!(
                decode(json, Some(ValueType::Scalar(declared)),).is_err(),
                "unexpected valid scalar: {json}",
            );
        }
    }

    #[test]
    fn rejects_unsupported_values() {
        for json in [
            "null",
            "{}",
            r#"{"value":42}"#,
            "[null]",
            "[{}]",
            "[[1]]",
            "9223372036854775808",
        ] {
            assert!(
                decode(json, None).is_err(),
                "unexpected valid value: {json}",
            );
        }
    }

    #[test]
    fn infers_homogeneous_arrays() {
        let cases = [
            (
                "[true,false]",
                ArrayValue::Bool(vec![true, false].into_boxed_slice()),
            ),
            (
                r#"["hello","world"]"#,
                ArrayValue::String(vec!["hello".into(), "world".into()].into_boxed_slice()),
            ),
            (
                "[1,-2,3]",
                ArrayValue::Int(vec![1, -2, 3].into_boxed_slice()),
            ),
        ];

        for (json, expected) in cases {
            assert_eq!(decode(json, None).unwrap(), Value::Array(expected),);
        }
    }

    #[test]
    fn decodes_explicit_unsigned_arrays() {
        assert_eq!(
            decode("[0,18446744073709551615]", array_type(ScalarType::UInt, 2),).unwrap(),
            Value::Array(ArrayValue::UInt(vec![0, u64::MAX].into_boxed_slice(),)),
        );

        assert!(decode("[0,18446744073709551615]", None,).is_err());
    }

    #[test]
    fn preserves_float_array_lexemes() {
        let json = "[1.00000000000000000000001,-0.0,1e9999]";

        for declared in [None, array_type(ScalarType::Float, 3)] {
            let value = decode(json, declared).unwrap();

            let expected = ["1.00000000000000000000001", "-0.0", "1e9999"];

            match value {
                Value::Array(ArrayValue::Float(values)) => {
                    assert_eq!(values.len(), expected.len());

                    for (value, expected) in values.iter().zip(expected) {
                        assert_eq!(value.as_str(), expected);
                    }
                }
                _ => panic!("expected floating-point array"),
            }
        }
    }

    #[test]
    fn enforces_array_lengths_and_empty_types() {
        assert!(decode("[]", None).is_err());

        for element in [
            ScalarType::Bool,
            ScalarType::String,
            ScalarType::Int,
            ScalarType::UInt,
            ScalarType::Float,
        ] {
            assert_eq!(
                decode("[]", array_type(element, 0),).unwrap().value_type(),
                ValueType::Array { element, length: 0 },
            );
        }

        for (json, length) in [
            ("[]", 1),
            ("[1]", 0),
            ("[1,2]", 1),
            ("[1,2]", 3),
            ("[1]", u64::MAX),
        ] {
            assert!(decode(json, array_type(ScalarType::Int, length),).is_err(),);
        }
    }

    #[test]
    fn rejects_incompatible_array_elements() {
        for json in [
            "[1,2.0]",
            "[1.0,2]",
            r#"[1,"2"]"#,
            "[true,1]",
            r#"["text",false]"#,
            "[[1],[2]]",
            "[1,null]",
            "[1,{}]",
        ] {
            assert!(
                decode(json, None).is_err(),
                "unexpected homogeneous array: {json}",
            );
        }

        for (json, element) in [
            ("[-1]", ScalarType::UInt),
            ("[-0]", ScalarType::UInt),
            ("[1]", ScalarType::Float),
            ("[1.0]", ScalarType::Int),
            ("[true]", ScalarType::String),
        ] {
            assert!(decode(json, array_type(element, 1),).is_err(),);
        }

        assert!(decode("1", array_type(ScalarType::Int, 1)).is_err());

        assert!(decode("[1]", Some(ValueType::Scalar(ScalarType::Int)),).is_err());
    }
}
