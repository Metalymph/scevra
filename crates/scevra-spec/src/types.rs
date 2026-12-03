//! Abstract type system for Scevra contracts.
//!
//! The abstract type system is intentionally independent from concrete target
//! numeric representations. A [`ScalarType`] identifies the semantic class of a
//! single value, while a [`ValueType`] identifies either a single scalar or a
//! fixed-length homogeneous array of scalars.
//!
//! Arrays are always one-dimensional and their length is declared explicitly as
//! a `u64`, never as a host-dependent `usize`.

/// The semantic class of a single Scevra value.
///
/// These variants describe abstract numeric and textual categories only. They
/// deliberately do not encode target widths or signedness representations
/// beyond the abstract `Int`, `UInt` and `Float` classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScalarType {
    /// A boolean value, either `true` or `false`.
    Bool,
    /// A UTF-8 text value.
    String,
    /// A signed integer value.
    Int,
    /// An unsigned integer value.
    UInt,
    /// A floating-point value.
    Float,
}

/// The type of a Scevra value.
///
/// A value type is either a single [`ScalarType`] or a fixed-length homogeneous
/// array whose element type is a [`ScalarType`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    /// A single scalar value.
    Scalar(ScalarType),
    /// A fixed-length homogeneous array of scalar values.
    Array {
        /// The scalar type shared by every array element.
        element: ScalarType,
        /// The declared number of elements in the array.
        length: u64,
    },
}

impl ValueType {
    /// Returns `true` when this value type is a single scalar.
    pub fn is_scalar(&self) -> bool {
        matches!(self, ValueType::Scalar(_))
    }

    /// Returns `true` when this value type is a fixed-length array.
    pub fn is_array(&self) -> bool {
        matches!(self, ValueType::Array { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scalar variant is reported as a scalar and not as an array.
    #[test]
    fn test_all_scalar_variants() {
        for scalar in [
            ScalarType::Bool,
            ScalarType::String,
            ScalarType::Int,
            ScalarType::UInt,
            ScalarType::Float,
        ] {
            let value = ValueType::Scalar(scalar);
            assert!(value.is_scalar());
            assert!(!value.is_array());
        }
    }

    /// Scalar and array value types are distinguished correctly.
    #[test]
    fn test_scalar_array_distinction() {
        let scalar = ValueType::Scalar(ScalarType::Int);
        let array = ValueType::Array {
            element: ScalarType::Int,
            length: 4,
        };

        assert!(scalar.is_scalar());
        assert!(!scalar.is_array());
        assert!(array.is_array());
        assert!(!array.is_scalar());
        assert_ne!(scalar, array);
    }

    /// Arrays with the same element type and length compare equal.
    #[test]
    fn test_array_element_and_length_equality() {
        let first = ValueType::Array {
            element: ScalarType::UInt,
            length: 8,
        };
        let second = ValueType::Array {
            element: ScalarType::UInt,
            length: 8,
        };

        assert_eq!(first, second);
    }

    /// Zero-length arrays are valid and remain distinct from other arrays.
    #[test]
    fn test_zero_length_arrays() {
        let empty = ValueType::Array {
            element: ScalarType::Bool,
            length: 0,
        };

        assert!(empty.is_array());
        assert_eq!(
            empty,
            ValueType::Array {
                element: ScalarType::Bool,
                length: 0,
            }
        );
        assert_ne!(
            empty,
            ValueType::Array {
                element: ScalarType::Bool,
                length: 1,
            }
        );
    }

    /// Arrays that differ only in length are not equal.
    #[test]
    fn test_different_array_lengths_not_equal() {
        let short = ValueType::Array {
            element: ScalarType::Float,
            length: 3,
        };
        let long = ValueType::Array {
            element: ScalarType::Float,
            length: 4,
        };

        assert_ne!(short, long);
    }

    /// Arrays that differ only in element type are not equal.
    #[test]
    fn test_different_array_element_types_not_equal() {
        let ints = ValueType::Array {
            element: ScalarType::Int,
            length: 3,
        };
        let uints = ValueType::Array {
            element: ScalarType::UInt,
            length: 3,
        };

        assert_ne!(ints, uints);
    }
}
