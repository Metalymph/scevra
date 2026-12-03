//! Abstract scalar and homogeneous array values.

use crate::numeric::{FloatLiteral, NumericValue};
use crate::types::{ScalarType, ValueType};

/// A scalar value in the Specification Tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarValue {
    /// A boolean value.
    Bool(bool),
    /// An owned UTF-8 string.
    String(String),
    /// A target-independent numeric value.
    Numeric(NumericValue),
}

impl ScalarValue {
    /// Returns the abstract scalar type.
    pub fn scalar_type(&self) -> ScalarType {
        match self {
            Self::Bool(_) => ScalarType::Bool,
            Self::String(_) => ScalarType::String,
            Self::Numeric(value) => match value {
                NumericValue::Int(_) => ScalarType::Int,
                NumericValue::UInt(_) => ScalarType::UInt,
                NumericValue::Float(_) => ScalarType::Float,
            },
        }
    }
}

/// A homogeneous array with fixed-length storage.
///
/// Numeric elements preserve their abstract representation
/// until target resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArrayValue {
    /// An array of booleans.
    Bool(Box<[bool]>),
    /// An array of UTF-8 strings.
    String(Box<[String]>),
    /// An array of signed integers.
    Int(Box<[i64]>),
    /// An array of unsigned integers.
    UInt(Box<[u64]>),
    /// An array of preserved floating-point lexemes.
    Float(Box<[FloatLiteral]>),
}

impl ArrayValue {
    /// Returns the element type.
    pub fn element_type(&self) -> ScalarType {
        match self {
            Self::Bool(_) => ScalarType::Bool,
            Self::String(_) => ScalarType::String,
            Self::Int(_) => ScalarType::Int,
            Self::UInt(_) => ScalarType::UInt,
            Self::Float(_) => ScalarType::Float,
        }
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        match self {
            Self::Bool(values) => values.len(),
            Self::String(values) => values.len(),
            Self::Int(values) => values.len(),
            Self::UInt(values) => values.len(),
            Self::Float(values) => values.len(),
        }
    }

    /// Returns whether the array contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the abstract type and actual array length.
    pub fn value_type(&self) -> ValueType {
        ValueType::Array {
            element: self.element_type(),
            length: self.len() as u64,
        }
    }
}

/// A supported Scevra Contract value.
///
/// Null, arbitrary objects and nested arrays cannot be
/// represented by this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A scalar value.
    Scalar(ScalarValue),
    /// A homogeneous array.
    Array(ArrayValue),
}

impl Value {
    /// Returns the abstract type of this value.
    pub fn value_type(&self) -> ValueType {
        match self {
            Self::Scalar(value) => ValueType::Scalar(value.scalar_type()),
            Self::Array(value) => value.value_type(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_types() {
        let cases = [
            (ScalarValue::Bool(true), ScalarType::Bool),
            (ScalarValue::String("scevra".into()), ScalarType::String),
            (
                ScalarValue::Numeric(NumericValue::Int(-42)),
                ScalarType::Int,
            ),
            (
                ScalarValue::Numeric(NumericValue::UInt(u64::MAX)),
                ScalarType::UInt,
            ),
            (
                ScalarValue::Numeric(NumericValue::Float(FloatLiteral::parse("-0.0").unwrap())),
                ScalarType::Float,
            ),
        ];

        for (value, expected) in cases {
            assert_eq!(value.scalar_type(), expected);
            assert_eq!(
                Value::Scalar(value).value_type(),
                ValueType::Scalar(expected)
            );
        }
    }

    #[test]
    fn array_types() {
        let cases = [
            (
                ArrayValue::Bool(vec![true].into_boxed_slice()),
                ScalarType::Bool,
            ),
            (
                ArrayValue::String(vec!["hello".into()].into_boxed_slice()),
                ScalarType::String,
            ),
            (
                ArrayValue::Int(vec![-42].into_boxed_slice()),
                ScalarType::Int,
            ),
            (
                ArrayValue::UInt(vec![42].into_boxed_slice()),
                ScalarType::UInt,
            ),
            (
                ArrayValue::Float(vec![FloatLiteral::parse("1.50").unwrap()].into_boxed_slice()),
                ScalarType::Float,
            ),
        ];

        for (value, element) in cases {
            assert_eq!(value.len(), 1);
            assert!(!value.is_empty());
            assert_eq!(value.element_type(), element);
            assert_eq!(
                Value::Array(value).value_type(),
                ValueType::Array { element, length: 1 }
            );
        }
    }

    #[test]
    fn empty_array_preserves_element_type() {
        let array = ArrayValue::Int(Vec::new().into_boxed_slice());

        assert!(array.is_empty());
        assert_eq!(
            array.value_type(),
            ValueType::Array {
                element: ScalarType::Int,
                length: 0,
            }
        );
    }

    #[test]
    fn arrays_preserve_order_and_values() {
        let array = ArrayValue::Int(vec![i64::MIN, 0, i64::MAX].into_boxed_slice());

        match array {
            ArrayValue::Int(values) => {
                assert_eq!(values.as_ref(), &[i64::MIN, 0, i64::MAX]);
            }
            _ => panic!("expected integer array"),
        }
    }

    #[test]
    fn floating_array_preserves_lexemes() {
        let array = ArrayValue::Float(
            vec![
                FloatLiteral::parse("1.50").unwrap(),
                FloatLiteral::parse("-0.0").unwrap(),
                FloatLiteral::parse("1e9999").unwrap(),
            ]
            .into_boxed_slice(),
        );

        match array {
            ArrayValue::Float(values) => {
                assert_eq!(values[0].as_str(), "1.50");
                assert_eq!(values[1].as_str(), "-0.0");
                assert_eq!(values[2].as_str(), "1e9999");
            }
            _ => panic!("expected float array"),
        }
    }

    #[test]
    fn distinct_arrays_are_not_equal() {
        let first = ArrayValue::Int(vec![1, 2].into_boxed_slice());
        let second = ArrayValue::Int(vec![2, 1].into_boxed_slice());
        let unsigned = ArrayValue::UInt(vec![1, 2].into_boxed_slice());

        assert_ne!(first, second);
        assert_ne!(first, unsigned);
    }
}
