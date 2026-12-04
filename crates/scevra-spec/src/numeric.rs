//! Numeric values with preserved floating-point lexemes.

use std::fmt;

/// Error returned when parsing a floating-point literal fails.
///
/// Parsing validates only ASCII syntax. Numeric range validation belongs to
/// target resolution and is deliberately not performed here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatLiteralError {
    /// The input was empty.
    EmptyInput,
    /// The input does not match the accepted ASCII floating-point grammar.
    InvalidSyntax,
    /// The input matches the integer grammar but has neither a decimal point
    /// nor an exponent.
    MissingDecimalOrExponent,
}

impl fmt::Display for FloatLiteralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str("empty floating-point literal"),
            Self::InvalidSyntax => f.write_str("invalid floating-point literal syntax"),
            Self::MissingDecimalOrExponent => {
                f.write_str("floating-point literal requires a decimal point or exponent")
            }
        }
    }
}

impl std::error::Error for FloatLiteralError {}

/// A floating-point literal represented as its exact original lexeme.
///
/// The lexeme is stored as a private string and is never converted to `f32`
/// or `f64`. This keeps parsing and serialization deterministic while leaving
/// numeric range validation to target resolution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FloatLiteral {
    value: String,
}

impl FloatLiteral {
    /// Parses and validates a floating-point literal.
    ///
    /// The accepted ASCII grammar is:
    ///
    /// ```text
    /// -?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?
    /// ```
    ///
    /// The lexeme must also contain a decimal point or an exponent. The exact
    /// input is stored unchanged, so the resulting [`FloatLiteral::as_str`]
    /// returns the original lexeme byte for byte.
    ///
    /// # Examples
    ///
    /// ```
    /// # use scevra_spec::numeric::FloatLiteral;
    /// let literal = FloatLiteral::parse("-3.14e+2").unwrap();
    /// assert_eq!(literal.as_str(), "-3.14e+2");
    ///
    /// assert!(FloatLiteral::parse("1").is_err());
    /// assert!(FloatLiteral::parse("+1.0").is_err());
    /// ```
    pub fn parse(value: &str) -> Result<Self, FloatLiteralError> {
        if value.is_empty() {
            return Err(FloatLiteralError::EmptyInput);
        }

        let bytes = value.as_bytes();
        let len = bytes.len();
        let mut index = 0;

        // Optional leading minus sign.
        if bytes[index] == b'-' {
            index += 1;
        }

        // Integer part: `0` or a non-zero digit followed by any digits.
        if index >= len || !bytes[index].is_ascii_digit() {
            return Err(FloatLiteralError::InvalidSyntax);
        }
        if bytes[index] == b'0' {
            index += 1;
        } else {
            while index < len && bytes[index].is_ascii_digit() {
                index += 1;
            }
        }

        // Optional fractional part. A decimal point requires at least one digit.
        let mut has_decimal = false;
        if index < len && bytes[index] == b'.' {
            has_decimal = true;
            index += 1;
            let fraction_start = index;
            while index < len && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if index == fraction_start {
                return Err(FloatLiteralError::InvalidSyntax);
            }
        }

        // Optional exponent. An exponent marker requires at least one digit.
        let mut has_exponent = false;
        if index < len && (bytes[index] == b'e' || bytes[index] == b'E') {
            has_exponent = true;
            index += 1;
            if index < len && (bytes[index] == b'+' || bytes[index] == b'-') {
                index += 1;
            }
            let exponent_start = index;
            while index < len && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if index == exponent_start {
                return Err(FloatLiteralError::InvalidSyntax);
            }
        }

        // Any remaining byte means the input contains invalid syntax.
        if index != len {
            return Err(FloatLiteralError::InvalidSyntax);
        }

        if !has_decimal && !has_exponent {
            return Err(FloatLiteralError::MissingDecimalOrExponent);
        }

        Ok(Self {
            value: value.to_owned(),
        })
    }

    /// Returns the exact original floating-point lexeme.
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

/// A numeric value with a type-specific representation.
///
/// Floating-point values preserve their original lexeme; integer values are
/// stored directly.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NumericValue {
    /// A signed 64-bit integer.
    Int(i64),
    /// An unsigned 64-bit integer.
    UInt(u64),
    /// A floating-point value with preserved lexeme.
    Float(FloatLiteral),
}

impl NumericValue {
    /// Creates a signed integer value.
    pub fn int(value: i64) -> Self {
        Self::Int(value)
    }

    /// Creates an unsigned integer value.
    pub fn uint(value: u64) -> Self {
        Self::UInt(value)
    }

    /// Creates a floating-point value with preserved lexeme.
    pub fn float(value: FloatLiteral) -> Self {
        Self::Float(value)
    }
}

/// Error returned when decoding a JSON numeric literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericDecodeError {
    /// The JSON value is not a number.
    ExpectedNumber,

    /// The declared type is incompatible with the literal.
    TypeMismatch,

    /// An unsigned literal contains a negative sign.
    NegativeUnsigned,

    /// The literal exceeds the abstract integer domain.
    IntegerOutOfRange,

    /// The floating-point lexeme has invalid syntax.
    InvalidFloat(FloatLiteralError),
}

impl fmt::Display for NumericDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExpectedNumber => f.write_str("expected a JSON number"),
            Self::TypeMismatch => f.write_str("incompatible numeric literal type"),
            Self::NegativeUnsigned => f.write_str("unsigned literal cannot be negative"),
            Self::IntegerOutOfRange => f.write_str("integer literal outside abstract range"),
            Self::InvalidFloat(error) => {
                write!(f, "invalid floating-point literal: {error}")
            }
        }
    }
}

impl std::error::Error for NumericDecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidFloat(error) => Some(error),
            _ => None,
        }
    }
}

impl NumericValue {
    /// Decodes a JSON number without losing its original precision.
    ///
    /// An omitted type infers Int for integer syntax and Float
    /// for syntax containing a fractional part or exponent.
    ///
    /// UInt requires explicit typing.
    ///
    /// Floating-point range validation is deferred until
    /// target profile resolution.
    pub fn from_json_number(
        raw: &serde_json::value::RawValue,
        declared: Option<crate::types::ScalarType>,
    ) -> Result<Self, NumericDecodeError> {
        use crate::types::ScalarType;

        let value = raw.get();

        if !matches!(value.as_bytes().first().copied(), Some(b'-' | b'0'..=b'9')) {
            return Err(NumericDecodeError::ExpectedNumber);
        }

        let is_float = value.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E'));

        match (declared, is_float) {
            (None | Some(ScalarType::Float), true) => FloatLiteral::parse(value)
                .map(Self::Float)
                .map_err(NumericDecodeError::InvalidFloat),

            (None | Some(ScalarType::Int), false) => value
                .parse::<i64>()
                .map(Self::Int)
                .map_err(|_| NumericDecodeError::IntegerOutOfRange),

            (Some(ScalarType::UInt), false) => {
                if value.starts_with('-') {
                    return Err(NumericDecodeError::NegativeUnsigned);
                }

                value
                    .parse::<u64>()
                    .map(Self::UInt)
                    .map_err(|_| NumericDecodeError::IntegerOutOfRange)
            }

            _ => Err(NumericDecodeError::TypeMismatch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FloatLiteral, FloatLiteralError, NumericValue};

    #[test]
    fn accepts_valid_float_literals() {
        let valid = [
            "0.0", "0.5", "1.5", "10.5", "-0.5", "-1.5", "1e10", "1E10", "1e-10", "1E-10", "1e+10",
            "1E+10", "-1e10", "-1E10", "1e5", "1E5", "0e5", "0E5", "-0e5", "0.0e0", "123.456",
            "123e456", "1.0e-5",
        ];

        for input in valid {
            assert!(
                FloatLiteral::parse(input).is_ok(),
                "expected valid literal: {input}"
            );
        }
    }

    #[test]
    fn rejects_invalid_float_literals() {
        let invalid = [
            // Integer only: no decimal point and no exponent.
            "0", "1", "123", "-123", // Missing leading digit.
            ".5", "-.5", // Explicit plus sign is not part of the grammar.
            "+1.5", "+1e10", // Decimal point without fractional digits.
            "5.", "10.", "-5.", // Exponent without digits.
            "1e", "1E", "1e+", "1E-", "1.5e", // Leading zeros.
            "00.5", "01.5", "-00e5", // Trailing or embedded garbage.
            "1.5.5", "1e5.5", "1.5e5e5", "1.5 ", " 1.5", "1,5", // Signs or markers alone.
            "-", ".", "e5",
        ];

        for input in invalid {
            assert!(
                FloatLiteral::parse(input).is_err(),
                "expected invalid literal: {input}"
            );
        }
    }

    #[test]
    fn distinguishes_error_categories() {
        assert_eq!(FloatLiteral::parse(""), Err(FloatLiteralError::EmptyInput));
        assert_eq!(
            FloatLiteral::parse("1"),
            Err(FloatLiteralError::MissingDecimalOrExponent)
        );
        assert_eq!(
            FloatLiteral::parse("+1.0"),
            Err(FloatLiteralError::InvalidSyntax)
        );
        assert_eq!(
            FloatLiteral::parse("1."),
            Err(FloatLiteralError::InvalidSyntax)
        );
    }

    #[test]
    fn preserves_exact_lexeme() {
        let cases = [
            "1.5",
            "-1.5",
            "1E10",
            "1e-10",
            "0.0",
            "123.456e+789",
            "-0.0E-0",
        ];

        for input in cases {
            let literal = FloatLiteral::parse(input).unwrap();
            assert_eq!(literal.as_str(), input);
        }
    }

    #[test]
    fn numeric_value_preserves_float_lexeme() {
        let literal = FloatLiteral::parse("1.500").unwrap();
        let value = NumericValue::float(literal);

        match value {
            NumericValue::Float(literal) => assert_eq!(literal.as_str(), "1.500"),
            _ => panic!("expected a float numeric value"),
        }
    }
}

#[cfg(test)]
mod decoding_tests {
    use super::*;
    use crate::types::ScalarType;
    use serde_json::value::RawValue;

    fn decode(
        json: &str,
        declared: Option<ScalarType>,
    ) -> Result<NumericValue, NumericDecodeError> {
        let raw: &RawValue = serde_json::from_str(json).unwrap();

        NumericValue::from_json_number(raw, declared)
    }

    #[test]
    fn infers_signed_integer_literals() {
        for (json, expected) in [
            ("0", 0),
            ("-0", 0),
            ("42", 42),
            ("-42", -42),
            ("9223372036854775807", i64::MAX),
            ("-9223372036854775808", i64::MIN),
        ] {
            assert_eq!(decode(json, None).unwrap(), NumericValue::Int(expected),);
        }
    }

    #[test]
    fn enforces_abstract_integer_ranges() {
        assert_eq!(
            decode("18446744073709551615", Some(ScalarType::UInt),).unwrap(),
            NumericValue::UInt(u64::MAX),
        );

        for (json, declared) in [
            ("9223372036854775808", None),
            ("-9223372036854775809", None),
            ("18446744073709551616", Some(ScalarType::UInt)),
        ] {
            assert_eq!(
                decode(json, declared),
                Err(NumericDecodeError::IntegerOutOfRange),
            );
        }

        for json in ["-1", "-0"] {
            assert_eq!(
                decode(json, Some(ScalarType::UInt)),
                Err(NumericDecodeError::NegativeUnsigned),
            );
        }
    }

    #[test]
    fn preserves_float_lexemes_without_target_conversion() {
        for json in [
            "1.00000000000000000000001",
            "-0.0",
            "1.50",
            "1E+10",
            "1e9999",
            "1e-9999",
        ] {
            let expected = NumericValue::Float(FloatLiteral::parse(json).unwrap());

            assert_eq!(decode(json, None).unwrap(), expected,);

            assert_eq!(decode(json, Some(ScalarType::Float)).unwrap(), expected,);
        }
    }

    #[test]
    fn rejects_incompatible_numeric_representations() {
        for (json, declared) in [
            ("42", ScalarType::Float),
            ("42.0", ScalarType::Int),
            ("42.0", ScalarType::UInt),
            ("42e0", ScalarType::Int),
            ("42", ScalarType::Bool),
            ("42", ScalarType::String),
        ] {
            assert_eq!(
                decode(json, Some(declared)),
                Err(NumericDecodeError::TypeMismatch),
            );
        }

        for json in ["null", "true", "false", r#""42""#, "[]", "{}"] {
            assert_eq!(decode(json, None), Err(NumericDecodeError::ExpectedNumber),);
        }
    }
}
