//! Strict, resource-bounded contract decoding.

use std::fmt;

use serde::de::{DeserializeOwned, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::contract::Contract;
use crate::reference::ValueReference;
use crate::validation::StructuralError;
use crate::value::Value;
use crate::wire::{UniqueMap, decode_required, read_fields};

/// Host-controlled limits applied before contract decoding.
///
/// These limits constrain the input representation, not the
/// total memory consumption of the compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeLimits {
    /// Maximum accepted UTF-8 input size in bytes.
    pub max_input_bytes: usize,

    /// Maximum nested JSON object or array depth.
    ///
    /// The root object has depth one.
    pub max_nesting_depth: usize,
}

/// Failure encountered while decoding a contract document.
#[derive(Debug)]
pub enum ContractDecodeError {
    /// The input exceeds the host-provided byte limit.
    InputTooLarge {
        /// Maximum permitted input size.
        limit: usize,
        /// Actual input size in bytes.
        actual: usize,
    },

    /// The input exceeds the host-provided nesting limit.
    NestingTooDeep {
        /// Maximum permitted nesting depth.
        limit: usize,
        /// Zero-based byte offset of the offending delimiter.
        offset: usize,
    },

    /// Invalid JSON or an incompatible contract representation.
    Json(serde_json::Error),

    /// A structural contract invariant was violated.
    Structural(StructuralError),
}

impl fmt::Display for ContractDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge { limit, actual } => {
                write!(f, "contract input size {actual} exceeds limit {limit}")
            }

            Self::NestingTooDeep { limit, offset } => {
                write!(f, "JSON nesting exceeds limit {limit} at byte {offset}")
            }

            Self::Structural(error) => {
                write!(f, "invalid contract structure: {error}")
            }

            Self::Json(error) => {
                write!(f, "invalid contract: {error}")
            }
        }
    }
}

impl std::error::Error for ContractDecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Structural(error) => Some(error),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for ContractDecodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Checks input limits without allocating or parsing values.
///
/// JSON syntax validation remains the responsibility of Serde.
fn check_limits(input: &str, limits: DecodeLimits) -> Result<(), ContractDecodeError> {
    if input.len() > limits.max_input_bytes {
        return Err(ContractDecodeError::InputTooLarge {
            limit: limits.max_input_bytes,
            actual: input.len(),
        });
    }

    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (offset, byte) in input.bytes().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else {
                match byte {
                    b'\\' => escaped = true,
                    b'"' => in_string = false,
                    _ => {}
                }
            }

            continue;
        }

        match byte {
            b'"' => in_string = true,

            b'{' | b'[' => {
                if depth >= limits.max_nesting_depth {
                    return Err(ContractDecodeError::NestingTooDeep {
                        limit: limits.max_nesting_depth,
                        offset,
                    });
                }

                depth += 1;
            }

            b'}' | b']' => {
                depth = depth.saturating_sub(1);
            }

            _ => {}
        }
    }

    Ok(())
}

fn optional<T, E>(raw: Option<&RawValue>) -> Result<Option<T>, E>
where
    T: DeserializeOwned,
    E: serde::de::Error,
{
    raw.map(|raw| serde_json::from_str(raw.get()))
        .transpose()
        .map_err(E::custom)
}

/// Wire representation of a typed input value.
struct TypedInput(Value);

impl<'de> Deserialize<'de> for TypedInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = <&'de RawValue>::deserialize(deserializer)?;

        Value::from_json_typed(raw)
            .map(Self)
            .map_err(D::Error::custom)
    }
}

/// Wire representation of a contract output reference.
struct OutputReference(ValueReference);

struct OutputVisitor;

impl<'de> Visitor<'de> for OutputVisitor {
    type Value = OutputReference;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an output reference object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [reference] = read_fields(map, &["ref"])?;

        let reference = decode_required::<ValueReference, A::Error>(reference, "ref")?;

        Ok(OutputReference(reference))
    }
}

impl<'de> Deserialize<'de> for OutputReference {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(OutputVisitor)
    }
}

struct ContractVisitor;

impl<'de> Visitor<'de> for ContractVisitor {
    type Value = Contract;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a Scevra Contract v0 object")
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let [
            format,
            version,
            id,
            permissions,
            resources,
            inputs,
            steps,
            outputs,
        ] = read_fields(
            map,
            &[
                "format",
                "version",
                "id",
                "permissions",
                "resources",
                "inputs",
                "steps",
                "outputs",
            ],
        )?;

        let format = decode_required::<String, A::Error>(format, "format")?;

        if format != "scevra" {
            return Err(A::Error::custom("unsupported contract format"));
        }

        let version = decode_required::<_, A::Error>(version, "version")?;

        let id = decode_required::<_, A::Error>(id, "id")?;

        let permissions = optional::<_, A::Error>(permissions)?;

        let resources = optional::<_, A::Error>(resources)?;

        let inputs = decode_required::<UniqueMap<TypedInput>, A::Error>(inputs, "inputs")?;

        let steps = decode_required::<_, A::Error>(steps, "steps")?;

        let outputs = decode_required::<UniqueMap<OutputReference>, A::Error>(outputs, "outputs")?;

        Ok(Contract {
            version,
            id,
            permissions,
            resources,

            inputs: inputs
                .0
                .into_iter()
                .map(|(id, input)| (id, input.0))
                .collect(),

            steps,

            outputs: outputs
                .0
                .into_iter()
                .map(|(id, output)| (id, output.0))
                .collect(),
        })
    }
}

impl Contract {
    /// Decodes a complete Scevra Contract v0 JSON document.
    ///
    /// Host-provided input limits are checked before decoding.
    /// Unknown fields, duplicate keys, invalid value types,
    /// unsupported formats and explicit null are rejected.
    ///
    /// Successful decoding establishes structural validity,
    /// including unique step identities and valid reference ordering.
    ///
    /// Primitive existence, output identities, signatures, predicate
    /// purity and access compatibility require semantic compilation.
    ///
    /// Programmatic modifications require renewed validation.
    ///
    /// # Errors
    ///
    /// Returns an error when input limits are exceeded,
    /// the JSON grammar is violated or structural validation fails.
    pub fn from_json(input: &str, limits: DecodeLimits) -> Result<Self, ContractDecodeError> {
        check_limits(input, limits)?;

        let mut decoder = serde_json::Deserializer::from_str(input);

        let contract = decoder.deserialize_map(ContractVisitor)?;

        decoder.end()?;

        contract
            .validate_structure()
            .map_err(ContractDecodeError::Structural)?;

        Ok(contract)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::argument::Argument;
    use crate::contract::Step;
    use crate::identity::{ContractVersion, Identifier};
    use crate::numeric::NumericValue;
    use crate::value::{ArrayValue, ScalarValue};

    const EMPTY: &str =
        r#"{"format":"scevra","version":0,"id":"empty","inputs":{},"steps":[],"outputs":{}}"#;

    const LIMITS: DecodeLimits = DecodeLimits {
        max_input_bytes: 1024 * 1024,
        max_nesting_depth: 16,
    };

    fn decode(json: &str) -> Result<Contract, ContractDecodeError> {
        Contract::from_json(json, LIMITS)
    }

    #[test]
    fn decodes_empty_contract() {
        let contract = decode(EMPTY).unwrap();

        assert_eq!(contract.version, ContractVersion::V0);
        assert_eq!(contract.id.as_str(), "empty");

        assert_eq!(contract.permissions, None);
        assert_eq!(contract.resources, None);

        assert!(contract.inputs.is_empty());
        assert!(contract.steps.is_empty());
        assert!(contract.outputs.is_empty());
    }

    #[test]
    fn decodes_complete_typed_contract() {
        let json = r#"{
            "format":"scevra",
            "version":0,
            "id":"array-mutation",
            "permissions":{},
            "resources":{"parallelism":false},
            "inputs":{
                "numbers":{
                    "type":{"array":"Int","length":3},
                    "value":[10,20,30]
                },
                "precision":{
                    "type":"Float",
                    "value":1.00000000000000000001
                }
            },
            "steps":[
                {
                    "id":"update",
                    "primitive":"array.set@1",
                    "args":{
                        "array":{"inout":"inputs.numbers"},
                        "index":{"literal":1,"type":"UInt"},
                        "value":{"literal":-99}
                    }
                },
                {
                    "id":"read",
                    "primitive":"array.get@1",
                    "args":{
                        "array":{"ref":"inputs.numbers"},
                        "index":{"literal":1,"type":"UInt"}
                    }
                },
                {
                    "id":"verify",
                    "check":{
                        "primitive":"int.eq@1",
                        "args":{
                            "left":{"ref":"steps.read.value"},
                            "right":{"literal":-99}
                        }
                    }
                }
            ],
            "outputs":{
                "result":{"ref":"inputs.numbers"}
            }
        }"#;

        let contract = decode(json).unwrap();

        assert_eq!(contract.id.as_str(), "array-mutation");
        assert!(contract.permissions.is_some());

        assert_eq!(contract.resources.unwrap().parallelism, Some(false),);

        assert_eq!(
            contract.inputs.get(&Identifier::new("numbers").unwrap()),
            Some(&Value::Array(ArrayValue::Int(
                vec![10, 20, 30].into_boxed_slice(),
            ))),
        );

        let precision = contract
            .inputs
            .get(&Identifier::new("precision").unwrap())
            .unwrap();

        match precision {
            Value::Scalar(ScalarValue::Numeric(NumericValue::Float(value))) => {
                assert_eq!(value.as_str(), "1.00000000000000000001",);
            }
            _ => panic!("expected preserved float literal"),
        }

        assert_eq!(contract.steps.len(), 3);
        assert_eq!(contract.steps[0].id().as_str(), "update");
        assert_eq!(contract.steps[1].id().as_str(), "read");
        assert_eq!(contract.steps[2].id().as_str(), "verify");

        let Step::Call(update) = &contract.steps[0] else {
            panic!("expected call");
        };

        assert!(matches!(
            update.args.get(&Identifier::new("array").unwrap()),
            Some(Argument::InOut(_)),
        ));

        assert!(contract.steps[2].is_check());

        assert_eq!(
            contract.outputs.get(&Identifier::new("result").unwrap()),
            Some(&ValueReference::parse("inputs.numbers").unwrap()),
        );
    }

    #[test]
    fn rejects_missing_required_fields() {
        for field in [
            r#""format":"scevra","#,
            r#""version":0,"#,
            r#""id":"empty","#,
            r#""inputs":{},"#,
            r#""steps":[],"#,
            r#","outputs":{}"#,
        ] {
            let json = EMPTY.replace(field, "");

            assert!(
                decode(&json).is_err(),
                "unexpected missing field acceptance: {field}",
            );
        }
    }

    #[test]
    fn rejects_unsupported_formats_and_versions() {
        for json in [
            EMPTY.replace(r#""scevra""#, r#""sir""#),
            EMPTY.replace(r#""scevra""#, r#""sout""#),
            EMPTY.replace(r#""version":0"#, r#""version":1"#),
            EMPTY.replace(r#""version":0"#, r#""version":0.0"#),
            EMPTY.replace(r#""id":"empty""#, r#""id":"Invalid""#),
        ] {
            assert!(decode(&json).is_err());
        }
    }

    #[test]
    fn rejects_unknown_fields_and_explicit_null() {
        for field in [
            r#""extra":true"#,
            r#""permissions":null"#,
            r#""resources":null"#,
            r#""permissions":{"allow_exec":true}"#,
            r#""resources":{"parallelism":null}"#,
        ] {
            let json = format!("{{{field},{}", &EMPTY[1..],);

            assert!(decode(&json).is_err());
        }

        for json in [
            EMPTY.replace(r#""inputs":{}"#, r#""inputs":null"#),
            EMPTY.replace(r#""steps":[]"#, r#""steps":null"#),
            EMPTY.replace(r#""outputs":{}"#, r#""outputs":null"#),
        ] {
            assert!(decode(&json).is_err());
        }
    }

    #[test]
    fn rejects_duplicate_decoded_keys() {
        let cases = [
            format!(r#"{{"format":"scevra",{}"#, &EMPTY[1..],),
            format!(r#"{{"\u0066ormat":"scevra",{}"#, &EMPTY[1..],),
            EMPTY.replace(
                r#""inputs":{}"#,
                r#""inputs":{
                    "number":{"type":"Int","value":1},
                    "\u006eumber":{"type":"Int","value":2}
                }"#,
            ),
            EMPTY.replace(
                r#""outputs":{}"#,
                r#""outputs":{
                    "result":{"ref":"inputs.a"},
                    "\u0072esult":{"ref":"inputs.b"}
                }"#,
            ),
        ];

        for json in cases {
            assert!(decode(&json).is_err());
        }
    }

    #[test]
    fn rejects_invalid_input_and_output_records() {
        for inputs in [
            "[]",
            r#"{"number":42}"#,
            r#"{"number":{"type":"Int","value":42.0}}"#,
            r#"{"number":{"type":"Int","value":null}}"#,
            r#"{"Number":{"type":"Int","value":42}}"#,
        ] {
            let json = EMPTY.replace(r#""inputs":{}"#, &format!(r#""inputs":{inputs}"#));

            assert!(decode(&json).is_err());
        }

        for outputs in [
            "[]",
            r#"{"result":null}"#,
            r#"{"result":"inputs.number"}"#,
            r#"{"result":{"literal":42}}"#,
            r#"{"result":{"inout":"inputs.number"}}"#,
            r#"{"result":{"ref":"inputs.number","type":"Int"}}"#,
            r#"{"result":{"ref":"inputs.*"}}"#,
        ] {
            let json = EMPTY.replace(r#""outputs":{}"#, &format!(r#""outputs":{outputs}"#));

            assert!(decode(&json).is_err());
        }
    }

    #[test]
    fn rejects_invalid_json_and_trailing_input() {
        for json in ["", "null", "[]", "42", "{}", "{"] {
            assert!(decode(json).is_err());
        }

        for suffix in ["{}", "null", "true", "garbage"] {
            assert!(decode(&format!("{EMPTY}{suffix}")).is_err());
        }

        assert!(decode(&format!("{EMPTY}\n\t ")).is_ok());
    }

    #[test]
    fn enforces_input_byte_limits() {
        let exact = DecodeLimits {
            max_input_bytes: EMPTY.len(),
            ..LIMITS
        };

        assert!(Contract::from_json(EMPTY, exact).is_ok());

        let insufficient = DecodeLimits {
            max_input_bytes: EMPTY.len() - 1,
            ..LIMITS
        };

        assert!(matches!(
            Contract::from_json(EMPTY, insufficient),
            Err(ContractDecodeError::InputTooLarge { .. }),
        ));
    }

    #[test]
    fn enforces_nesting_limits_and_ignores_string_delimiters() {
        let depth_two = DecodeLimits {
            max_nesting_depth: 2,
            ..LIMITS
        };

        assert!(Contract::from_json(EMPTY, depth_two).is_ok());

        let depth_one = DecodeLimits {
            max_nesting_depth: 1,
            ..LIMITS
        };

        assert!(matches!(
            Contract::from_json(EMPTY, depth_one),
            Err(ContractDecodeError::NestingTooDeep { .. }),
        ));

        let text = r#"["[{}]", "\"", "\\", {"a":[]}]"#;

        assert!(
            check_limits(
                text,
                DecodeLimits {
                    max_nesting_depth: 3,
                    ..LIMITS
                },
            )
            .is_ok()
        );

        assert!(matches!(
            check_limits(text, depth_two),
            Err(ContractDecodeError::NestingTooDeep { .. }),
        ));
    }
}
