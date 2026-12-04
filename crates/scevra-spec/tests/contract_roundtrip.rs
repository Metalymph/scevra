//! Public contract serialization and round-trip tests.

use std::io::{self, Write};

use scevra_spec::{
    Contract, ContractEncodeError, DecodeLimits, Identifier, StructuralError, ValueReference,
};

const REFERENCE: &str = include_str!("fixtures/reference-contract.json");

const LIMITS: DecodeLimits = DecodeLimits {
    max_input_bytes: 1024 * 1024,
    max_nesting_depth: 16,
};

const EMPTY: &str =
    r#"{"format":"scevra","version":0,"id":"empty","inputs":{},"steps":[],"outputs":{}}"#;

fn decode(json: &str) -> Contract {
    Contract::from_json(json, LIMITS).unwrap()
}

#[test]
fn round_trips_normative_reference_contract() {
    let contract = decode(REFERENCE);

    let compact = contract.to_json().unwrap();
    let pretty = contract.to_json_pretty().unwrap();

    assert_eq!(decode(&compact), contract);
    assert_eq!(decode(&pretty), contract);

    assert_eq!(decode(&compact).to_json().unwrap(), compact,);

    assert_eq!(decode(&pretty).to_json().unwrap(), compact,);

    assert!(pretty.contains('\n'));
    assert!(!compact.contains('\n'));
}

#[test]
fn produces_deterministic_map_ordering() {
    let first = r#"{
        "format":"scevra",
        "version":0,
        "id":"ordering",
        "inputs":{
            "z":{"type":"Int","value":2},
            "a":{"type":"Int","value":1}
        },
        "steps":[
            {
                "id":"z-first",
                "primitive":"example.call@1",
                "args":{
                    "right":{"ref":"inputs.z"},
                    "left":{"ref":"inputs.a"}
                }
            },
            {
                "id":"a-second",
                "primitive":"example.call@1",
                "args":{}
            }
        ],
        "outputs":{
            "z":{"ref":"inputs.z"},
            "a":{"ref":"inputs.a"}
        }
    }"#;

    let second = r#"{
        "outputs":{
            "a":{"ref":"inputs.a"},
            "z":{"ref":"inputs.z"}
        },
        "steps":[
            {
                "args":{
                    "left":{"ref":"inputs.a"},
                    "right":{"ref":"inputs.z"}
                },
                "primitive":"example.call@1",
                "id":"z-first"
            },
            {
                "args":{},
                "id":"a-second",
                "primitive":"example.call@1"
            }
        ],
        "inputs":{
            "a":{"value":1,"type":"Int"},
            "z":{"value":2,"type":"Int"}
        },
        "id":"ordering",
        "version":0,
        "format":"scevra"
    }"#;

    let first = decode(first);
    let second = decode(second);

    let encoded = first.to_json().unwrap();

    assert_eq!(first, second);
    assert_eq!(encoded, second.to_json().unwrap());

    assert_eq!(
        encoded,
        concat!(
            r#"{"format":"scevra","version":0,"id":"ordering","#,
            r#""inputs":{"a":{"type":"Int","value":1},"z":{"type":"Int","value":2}},"#,
            r#""steps":[{"id":"z-first","primitive":"example.call@1","args":{"left":{"ref":"inputs.a"},"right":{"ref":"inputs.z"}}},"#,
            r#"{"id":"a-second","primitive":"example.call@1","args":{}}],"#,
            r#""outputs":{"a":{"ref":"inputs.a"},"z":{"ref":"inputs.z"}}}"#,
        ),
    );

    assert_eq!(decode(&encoded), first);

    assert_eq!(first.steps[0].id().as_str(), "z-first");
    assert_eq!(first.steps[1].id().as_str(), "a-second");
}

#[test]
fn preserves_optional_policy_declarations() {
    assert_eq!(decode(EMPTY).to_json().unwrap(), EMPTY,);

    for resources in ["{}", r#"{"parallelism":false}"#, r#"{"parallelism":true}"#] {
        let json = EMPTY.replace(
            r#""inputs":{}"#,
            &format!(r#""permissions":{{}},"resources":{resources},"inputs":{{}}"#),
        );

        let contract = decode(&json);
        let encoded = contract.to_json().unwrap();

        assert_eq!(encoded, json);
        assert_eq!(decode(&encoded), contract);
    }
}

#[test]
fn preserves_numeric_types_and_float_lexemes() {
    let json = r#"{
        "format":"scevra",
        "version":0,
        "id":"numeric",
        "inputs":{
            "precision":{
                "type":"Float",
                "value":1.00000000000000000000001
            },
            "numbers":{
                "type":{"array":"Float","length":4},
                "value":[1.500,-0.0,1e9999,1E+10]
            },
            "maximum":{
                "type":"UInt",
                "value":18446744073709551615
            }
        },
        "steps":[{
            "id":"compute",
            "primitive":"example.call@1",
            "args":{
                "index":{"literal":1,"type":"UInt"},
                "value":{"literal":1e-9999},
                "empty":{
                    "literal":[],
                    "type":{"array":"UInt","length":0}
                }
            }
        }],
        "outputs":{
            "result":{"ref":"steps.compute.result"}
        }
    }"#;

    let contract = decode(json);

    for encoded in [
        contract.to_json().unwrap(),
        contract.to_json_pretty().unwrap(),
    ] {
        for lexeme in [
            "1.00000000000000000000001",
            "1.500",
            "-0.0",
            "1e9999",
            "1E+10",
            "1e-9999",
            "18446744073709551615",
        ] {
            assert!(encoded.contains(lexeme));

            assert!(!encoded.contains(&format!("\"{lexeme}\"")));
        }

        assert_eq!(decode(&encoded), contract);
    }
}

#[test]
fn writes_compact_json_directly_to_writer() {
    let contract = decode(REFERENCE);

    let mut output = Vec::new();

    contract.write_json(&mut output).unwrap();

    assert_eq!(output, contract.to_json().unwrap().into_bytes(),);
}

#[test]
fn rejects_invalid_structure_before_writing() {
    let mut contract = decode(EMPTY);

    contract.outputs.insert(
        Identifier::new("result").unwrap(),
        ValueReference::parse("inputs.missing").unwrap(),
    );

    assert!(matches!(
        contract.to_json(),
        Err(ContractEncodeError::Structural(
            StructuralError::InvalidReference { .. }
        )),
    ));

    assert!(matches!(
        contract.to_json_pretty(),
        Err(ContractEncodeError::Structural(_)),
    ));

    let mut output = Vec::new();

    assert!(matches!(
        contract.write_json(&mut output),
        Err(ContractEncodeError::Structural(_)),
    ));

    assert!(output.is_empty());
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("intentional writer failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn propagates_writer_failures() {
    let contract = decode(EMPTY);

    let error = contract.write_json(FailingWriter).unwrap_err();

    match &error {
        ContractEncodeError::Json(error) => {
            assert!(error.is_io());
        }

        result => panic!("unexpected error: {result:?}"),
    }

    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn does_not_require_semantic_resolution() {
    let json = r#"{
        "format":"scevra",
        "version":0,
        "id":"unresolved",
        "inputs":{},
        "steps":[{
            "id":"compute",
            "primitive":"unknown.primitive@99",
            "args":{}
        }],
        "outputs":{
            "result":{"ref":"steps.compute.unknown"}
        }
    }"#;

    let contract = decode(json);

    assert_eq!(decode(&contract.to_json().unwrap()), contract,);
}
