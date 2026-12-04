//! Identity and version types for Scevra contracts.
//!
//! # Identifier
//!
//! An identifier follows the grammar: `[a-z][a-z0-9_-]*`
//! - Must start with a lowercase letter `[a-z]`
//! - Followed by zero or more characters from `[a-z0-9_-]`
//! - Validation is performed at the byte level using ASCII range checks
//!
//! # ContractVersion
//!
//! A version enum containing only `V0` for contract version 0.
//!
//! # PrimitiveId
//!
//! A composite primitive identifier of the form `Identifier ("." Identifier)* "@" PositiveInteger`.

use std::convert::TryFrom;
use std::hash::Hash;
use std::string::String;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

/// Error returned when creating an invalid identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentifierError {
    /// Identifier is empty.
    Empty,
    /// Identifier does not start with a lowercase letter.
    InvalidStart,
    /// Identifier contains invalid characters.
    InvalidCharacter,
}

impl IdentifierError {
    /// Returns a descriptive error message.
    pub fn message(&self) -> &'static str {
        match self {
            IdentifierError::Empty => "identifier is empty",
            IdentifierError::InvalidStart => "identifier must start with a lowercase letter",
            IdentifierError::InvalidCharacter => "identifier contains invalid characters",
        }
    }
}

/// A validated Scevra identifier.
///
/// # Validation Grammar
/// Identifiers must match: `[a-z][a-z0-9_-]*`
/// - First character must be a lowercase ASCII letter: `[a-z]`
/// - Subsequent characters (zero or more) must be a lowercase letter, digit, underscore, or hyphen
/// - All validation is performed at the byte level using ASCII range checks
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identifier {
    /// Private field storing the identifier value.
    value: String,
}

impl Identifier {
    /// Creates a new `Identifier` from a string value.
    ///
    /// # Errors
    /// Returns `IdentifierError::Empty` for an empty string,
    /// `IdentifierError::InvalidStart` when the first character is not a
    /// lowercase ASCII letter, and `IdentifierError::InvalidCharacter` when any
    /// character lies outside `[a-z0-9_-]`.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_identifier(&value)?;
        Ok(Self { value })
    }

    /// Returns a reference to the identifier string.
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

/// Validates an identifier without allocating.
fn validate_identifier(value: &str) -> Result<(), IdentifierError> {
    let bytes = value.as_bytes();

    let first = bytes.first().ok_or(IdentifierError::Empty)?;

    if !is_ascii_lowercase(*first) {
        return Err(IdentifierError::InvalidStart);
    }

    if !bytes[1..].iter().copied().all(is_valid_identifier_byte) {
        return Err(IdentifierError::InvalidCharacter);
    }

    Ok(())
}

/// Returns `true` if `byte` is a lowercase ASCII letter `[a-z]`.
fn is_ascii_lowercase(byte: u8) -> bool {
    byte.is_ascii_lowercase()
}

/// Returns `true` if `byte` is valid for identifier characters `[a-z0-9_-]`.
fn is_valid_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
}

impl From<Identifier> for String {
    fn from(id: Identifier) -> Self {
        id.value
    }
}

impl From<&Identifier> for String {
    fn from(id: &Identifier) -> Self {
        id.value.clone()
    }
}

impl AsRef<str> for Identifier {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

/// Contract version enum containing only `V0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractVersion {
    /// Version zero of the Scevra Contract specification.
    V0,
}

impl ContractVersion {
    /// Converts this version to a `u32`.
    pub fn as_u32(self) -> u32 {
        match self {
            ContractVersion::V0 => 0,
        }
    }
}

impl TryFrom<u32> for ContractVersion {
    type Error = UnsupportedVersion;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        match version {
            0 => Ok(ContractVersion::V0),
            _ => Err(UnsupportedVersion { version }),
        }
    }
}

/// Error returned when an unsupported contract version is provided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedVersion {
    /// The version that was rejected.
    pub version: u32,
}

impl std::fmt::Display for UnsupportedVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unsupported version: {}", self.version)
    }
}

impl std::error::Error for UnsupportedVersion {}

/// Error returned when parsing an invalid [`PrimitiveId`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrimitiveIdError {
    /// The name portion is missing, empty, or contains an invalid segment.
    InvalidName,
    /// The `@` separator or the version portion is missing.
    MissingVersion,
    /// The version is not a positive integer without leading zeroes that fits in `u32`.
    InvalidVersion,
}

impl PrimitiveIdError {
    /// Returns a descriptive error message.
    pub fn message(&self) -> &'static str {
        match self {
            PrimitiveIdError::InvalidName => "primitive identifier has an invalid name",
            PrimitiveIdError::MissingVersion => "primitive identifier is missing a version",
            PrimitiveIdError::InvalidVersion => "primitive identifier has an invalid version",
        }
    }
}

impl std::fmt::Display for PrimitiveIdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for PrimitiveIdError {}

/// A versioned primitive identifier of the form `Identifier ("." Identifier)* "@" PositiveInteger`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PrimitiveId {
    /// The dotted name portion, excluding the version.
    name: String,
    /// The positive version number.
    version: u32,
}

impl PrimitiveId {
    /// Parses a primitive identifier from `value`.
    ///
    /// # Errors
    /// Returns `PrimitiveIdError::MissingVersion` when the `@` separator or
    /// version text is absent, `PrimitiveIdError::InvalidName` when any dotted
    /// name segment is not a valid [`Identifier`], and
    /// `PrimitiveIdError::InvalidVersion` when the version is not a positive
    /// ASCII decimal integer without leading zeroes that fits in `u32`.
    pub fn parse(value: &str) -> Result<Self, PrimitiveIdError> {
        let (name, version_text) = value
            .split_once('@')
            .ok_or(PrimitiveIdError::MissingVersion)?;

        if name.is_empty() {
            return Err(PrimitiveIdError::InvalidName);
        }

        for segment in name.split('.') {
            validate_identifier(segment).map_err(|_| PrimitiveIdError::InvalidName)?;
        }

        if version_text.is_empty() {
            return Err(PrimitiveIdError::MissingVersion);
        }

        if !version_text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(PrimitiveIdError::InvalidVersion);
        }

        if version_text.len() > 1 && version_text.starts_with('0') {
            return Err(PrimitiveIdError::InvalidVersion);
        }

        if version_text == "0" {
            return Err(PrimitiveIdError::InvalidVersion);
        }

        let version = version_text
            .parse::<u32>()
            .map_err(|_| PrimitiveIdError::InvalidVersion)?;

        Ok(Self {
            name: name.to_owned(),
            version,
        })
    }

    /// Returns the dotted name portion, excluding the version.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the positive version number.
    pub fn version(&self) -> u32 {
        self.version
    }
}

impl std::fmt::Display for IdentifierError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for IdentifierError {}

impl<'de> Deserialize<'de> for Identifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;

        Self::new(value).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for PrimitiveId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;

        Self::parse(&value).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for ContractVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let version = u32::deserialize(deserializer)?;

        Self::try_from(version).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::Hasher;

    /// Test valid identifiers starting with lowercase letter
    #[test]
    fn test_valid_identifiers() {
        assert!(Identifier::new("source").is_ok());
        assert!(Identifier::new("source_text").is_ok());
        assert!(Identifier::new("step-1").is_ok());
        assert!(Identifier::new("a0").is_ok());
        assert!(Identifier::new("a").is_ok());
        assert!(Identifier::new("abc123").is_ok());
        assert!(Identifier::new("a_b-c").is_ok());
        assert!(Identifier::new("z").is_ok());
    }

    /// Test invalid identifiers
    #[test]
    fn test_invalid_identifiers() {
        assert!(Identifier::new("").is_err());
        assert_eq!(Identifier::new("").unwrap_err(), IdentifierError::Empty);

        assert!(Identifier::new("Source").is_err());
        assert!(Identifier::new("SOURCE").is_err());
        assert!(Identifier::new("A").is_err());

        assert!(Identifier::new("1a").is_err());
        assert!(Identifier::new("0a").is_err());

        assert!(Identifier::new(" a").is_err());
        assert!(Identifier::new("a ").is_err());
        assert!(Identifier::new(" a ").is_err());
        assert!(Identifier::new("\ta").is_err());
        assert!(Identifier::new("a\t").is_err());

        assert!(Identifier::new("a.b").is_err());
        assert!(Identifier::new("source.text").is_err());

        assert!(Identifier::new("café").is_err());
        assert!(Identifier::new("日本語").is_err());
        assert!(Identifier::new("α").is_err());

        assert!(Identifier::new("a@b").is_err());
        assert!(Identifier::new("a#b").is_err());
        assert!(Identifier::new("a$b").is_err());
        assert!(Identifier::new("a%b").is_err());
        assert!(Identifier::new("a^b").is_err());
        assert!(Identifier::new("a&b").is_err());
        assert!(Identifier::new("a*b").is_err());
        assert!(Identifier::new("a'b").is_err());
        assert!(Identifier::new("a\"b").is_err());
        assert!(Identifier::new("a<b").is_err());
        assert!(Identifier::new("a>b").is_err());
        assert!(Identifier::new("a|b").is_err());
        assert!(Identifier::new("a\\b").is_err());
        assert!(Identifier::new("a/b").is_err());
        assert!(Identifier::new("a;b").is_err());
        assert!(Identifier::new("a,b").is_err());
        assert!(Identifier::new("a:b").is_err());
    }

    /// Test ContractVersion V0 acceptance
    #[test]
    fn test_contract_version_zero() {
        assert_eq!(ContractVersion::try_from(0).unwrap(), ContractVersion::V0);
        assert_eq!(ContractVersion::V0.as_u32(), 0);

        assert_eq!(
            ContractVersion::try_from(1),
            Err(UnsupportedVersion { version: 1 })
        );
        assert_eq!(
            ContractVersion::try_from(2),
            Err(UnsupportedVersion { version: 2 })
        );
        assert_eq!(
            ContractVersion::try_from(u32::from(0u8)),
            Ok(ContractVersion::V0)
        );
    }

    /// Test ContractVersion as_u32 for all variants
    #[test]
    fn test_contract_version_as_u32() {
        assert_eq!(ContractVersion::V0.as_u32(), 0);
    }

    /// Test Identifier hashing consistency
    #[test]
    fn test_identifier_hash() {
        let id1 = Identifier::new("source").unwrap();
        let id2 = Identifier::new("source").unwrap();

        let mut hasher1 = DefaultHasher::new();
        let mut hasher2 = DefaultHasher::new();
        id1.hash(&mut hasher1);
        id2.hash(&mut hasher2);

        assert_eq!(hasher1.finish(), hasher2.finish());
    }

    /// Test Identifier ordering
    #[test]
    fn test_identifier_ordering() {
        let a = Identifier::new("a").unwrap();
        let b = Identifier::new("b").unwrap();
        let c = Identifier::new("c").unwrap();

        assert!(a < b);
        assert!(b < c);
        assert!(a < c);
        assert_eq!(a, a);
        assert!(!(a < a));
        assert!(!(a > a));
    }

    /// Test Identifier comparison
    #[test]
    fn test_identifier_comparison() {
        let id1 = Identifier::new("step-1").unwrap();
        let id2 = Identifier::new("step-1").unwrap();
        let id3 = Identifier::new("step-2").unwrap();

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    /// Test Identifier as_str
    #[test]
    fn test_identifier_as_str() {
        let id = Identifier::new("my-identifier").unwrap();
        assert_eq!(id.as_str(), "my-identifier");
        assert_eq!(id.as_str(), id.as_str());
    }

    /// Test Identifier from string input
    #[test]
    fn test_identifier_from_string() {
        let id = Identifier::new("valid_id").unwrap();
        assert_eq!(id.value, "valid_id");
    }

    /// Test accepted primitive identifiers
    #[test]
    fn test_primitive_id_accepts_valid_values() {
        let cases = [
            ("text.replace@1", "text.replace", 1),
            ("array.set@1", "array.set", 1),
            ("exec@1", "exec", 1),
            ("int.eq@4294967295", "int.eq", 4_294_967_295),
        ];

        for (input, expected_name, expected_version) in cases {
            let id = PrimitiveId::parse(input).expect("should parse");
            assert_eq!(id.name(), expected_name);
            assert_eq!(id.version(), expected_version);
        }
    }

    /// Test rejected primitive identifiers
    #[test]
    fn test_primitive_id_rejects_invalid_values() {
        for input in [
            "text.replace",
            "text.replace@0",
            "text.replace@01",
            "text.replace@latest",
            "text.replace@4294967296",
            "text.replace@+1",
            "text..replace@1",
            "Text.replace@1",
            "text.replace@1@2",
            "@1",
        ] {
            assert!(
                PrimitiveId::parse(input).is_err(),
                "expected rejection for {input:?}"
            );
        }
    }

    /// Test primitive identifier error classification
    #[test]
    fn test_primitive_id_error_variants() {
        assert_eq!(
            PrimitiveId::parse("text.replace"),
            Err(PrimitiveIdError::MissingVersion)
        );
        assert_eq!(
            PrimitiveId::parse("text.replace@"),
            Err(PrimitiveIdError::MissingVersion)
        );
        assert_eq!(PrimitiveId::parse("@1"), Err(PrimitiveIdError::InvalidName));
        assert_eq!(
            PrimitiveId::parse("text..replace@1"),
            Err(PrimitiveIdError::InvalidName)
        );
        assert_eq!(
            PrimitiveId::parse("text.replace@0"),
            Err(PrimitiveIdError::InvalidVersion)
        );
        assert_eq!(
            PrimitiveId::parse("text.replace@01"),
            Err(PrimitiveIdError::InvalidVersion)
        );
    }
}

#[cfg(test)]
mod serde_tests {
    use super::*;
    use serde_json::from_str;

    #[test]
    fn deserializes_valid_identifiers() {
        let id = from_str::<Identifier>(r#""source_text""#).unwrap();

        assert_eq!(id.as_str(), "source_text");

        let escaped = from_str::<Identifier>(r#""\u0073ource""#).unwrap();

        assert_eq!(escaped.as_str(), "source");
    }

    #[test]
    fn rejects_invalid_json_identifiers() {
        for input in [
            r#""""#,
            r#""Source""#,
            r#""1source""#,
            r#""source.text""#,
            r#""source text""#,
            r#""source\u002evalue""#,
            r#""caffè""#,
            "null",
            "42",
            "true",
            "[]",
            "{}",
        ] {
            assert!(
                from_str::<Identifier>(input).is_err(),
                "unexpected valid identifier: {input}"
            );
        }

        assert_eq!(IdentifierError::Empty.to_string(), "identifier is empty");
    }

    #[test]
    fn deserializes_valid_primitive_identities() {
        for (input, name, version) in [
            (r#""text.replace@1""#, "text.replace", 1),
            (r#""exec@1""#, "exec", 1),
            (r#""int.eq@4294967295""#, "int.eq", u32::MAX),
        ] {
            let primitive = from_str::<PrimitiveId>(input).unwrap();

            assert_eq!(primitive.name(), name);
            assert_eq!(primitive.version(), version);
        }
    }

    #[test]
    fn rejects_invalid_json_primitive_identities() {
        for input in [
            r#""text.replace""#,
            r#""text.replace@0""#,
            r#""text.replace@01""#,
            r#""text.replace@4294967296""#,
            r#""text.replace@+1""#,
            r#""text.replace@1@2""#,
            r#""text..replace@1""#,
            r#""Text.replace@1""#,
            "null",
            "1",
            "{}",
            "[]",
        ] {
            assert!(
                from_str::<PrimitiveId>(input).is_err(),
                "unexpected valid primitive identity: {input}"
            );
        }
    }

    #[test]
    fn deserializes_only_supported_contract_versions() {
        assert_eq!(
            from_str::<ContractVersion>("0").unwrap(),
            ContractVersion::V0,
        );

        for input in [
            "1",
            "4294967295",
            "4294967296",
            "-1",
            "0.0",
            "0e0",
            r#""0""#,
            "null",
            "false",
            "{}",
            "[]",
        ] {
            assert!(
                from_str::<ContractVersion>(input).is_err(),
                "unexpected valid contract version: {input}"
            );
        }
    }
}
