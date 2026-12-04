//! End-to-end JSON conformance tests for Contract v0.

use scevra_spec::{
    Argument, ArrayValue, Contract, ContractDecodeError, DecodeLimits, Identifier, NumericValue,
    ScalarValue, Step, Value, ValueReference,
};

const REFERENCE: &str = include_str!("fixtures/reference-contract.json");

const LIMITS: DecodeLimits = DecodeLimits {
    max_input_bytes: 1024 * 1024,
    max_nesting_depth: 16,
};

const EMPTY: &str = r#"{
    "format":"scevra",
    "version":0,
    "id":"conformance",
    "inputs":{},
    "steps":[],
    "outputs":{}
}"#;

fn decode(input: &str) -> Result<Contract, ContractDecodeError> {
    Contract::from_json(input, LIMITS)
}

fn id(value: &str) -> Identifier {
    Identifier::new(value).unwrap()
}

fn with_input(value: &str) -> String {
    EMPTY.replace(
        r#""inputs":{}"#,
        &format!(r#""inputs":{{"number":{value}}}"#),
    )
}

fn with_steps(steps: &str) -> String {
    EMPTY.replace(r#""steps":[]"#, &format!(r#""steps":{steps}"#))
}

#[test]
fn accepts_normative_reference_contract() {
    let contract = decode(REFERENCE).unwrap();

    assert_eq!(contract.id.as_str(), "array-mutation");

    assert_eq!(
        contract.inputs.get(&id("numbers")),
        Some(&Value::Array(ArrayValue::Int(
            vec![10, 20, 30].into_boxed_slice(),
        ))),
    );

    assert_eq!(contract.steps.len(), 3);
    assert_eq!(contract.steps[0].id().as_str(), "update");
    assert_eq!(contract.steps[1].id().as_str(), "read");
    assert_eq!(contract.steps[2].id().as_str(), "verify");

    let Step::Call(update) = &contract.steps[0] else {
        panic!("expected update call");
    };

    assert_eq!(
        update.args.get(&id("array")),
        Some(&Argument::InOut(
            ValueReference::parse("inputs.numbers").unwrap(),
        )),
    );

    assert_eq!(
        update.args.get(&id("index")),
        Some(&Argument::Literal(Value::Scalar(ScalarValue::Numeric(
            NumericValue::UInt(1)
        ),))),
    );

    assert!(contract.steps[2].is_check());

    assert_eq!(
        contract.outputs.get(&id("result")),
        Some(&ValueReference::parse("inputs.numbers").unwrap()),
    );
}

#[test]
fn accepts_equivalent_json_field_orderings() {
    let reordered = r#"{
        "outputs":{},
        "steps":[],
        "inputs":{},
        "id":"conformance",
        "version":0,
        "\u0066ormat":"scevra"
    }"#;

    assert_eq!(decode(EMPTY).unwrap(), decode(reordered).unwrap(),);
}

#[test]
fn preserves_omitted_and_explicit_policy_records() {
    let omitted = decode(EMPTY).unwrap();

    assert!(omitted.permissions.is_none());
    assert!(omitted.resources.is_none());

    let explicit = EMPTY.replace(
        r#""inputs":{}"#,
        r#""permissions":{},"resources":{},"inputs":{}"#,
    );

    let explicit = decode(&explicit).unwrap();

    assert!(explicit.permissions.is_some());
    assert!(explicit.resources.is_some());

    assert_eq!(explicit.resources.unwrap().parallelism, None,);

    assert_ne!(omitted, explicit);
}

#[test]
fn preserves_numeric_boundaries_end_to_end() {
    for (record, expected) in [
        (
            r#"{"type":"Int","value":-9223372036854775808}"#,
            NumericValue::Int(i64::MIN),
        ),
        (
            r#"{"type":"UInt","value":18446744073709551615}"#,
            NumericValue::UInt(u64::MAX),
        ),
        (r#"{"type":"Int","value":-0}"#, NumericValue::Int(0)),
    ] {
        let contract = decode(&with_input(record)).unwrap();

        assert_eq!(
            contract.inputs.get(&id("number")),
            Some(&Value::Scalar(ScalarValue::Numeric(expected),)),
        );
    }

    for lexeme in ["1.000000000000000000000000001", "-0.0", "1e9999", "1e-9999"] {
        let record = format!(r#"{{"type":"Float","value":{lexeme}}}"#);

        let contract = decode(&with_input(&record)).unwrap();

        let Some(Value::Scalar(ScalarValue::Numeric(NumericValue::Float(value)))) =
            contract.inputs.get(&id("number"))
        else {
            panic!("expected preserved floating-point lexeme");
        };

        assert_eq!(value.as_str(), lexeme);
    }
}

#[test]
fn rejects_duplicate_keys_across_record_boundaries() {
    let duplicate_root = EMPTY.replace(r#""version":0"#, r#""version":0,"\u0076ersion":0"#);

    assert!(decode(&duplicate_root).is_err());

    for record in [
        r#"{"type":"Int","\u0074ype":"Int","value":1}"#,
        r#"{"type":"Int","value":1,"\u0076alue":2}"#,
        r#"{"type":{"array":"Int","length":1,"\u006cength":1},"value":[1]}"#,
    ] {
        assert!(
            decode(&with_input(record)).is_err(),
            "accepted duplicate field: {record}",
        );
    }

    let duplicate_inputs = EMPTY.replace(
        r#""inputs":{}"#,
        r#""inputs":{
            "number":{"type":"Int","value":1},
            "\u006eumber":{"type":"Int","value":2}
        }"#,
    );

    assert!(decode(&duplicate_inputs).is_err());

    let duplicate_outputs = EMPTY.replace(
        r#""outputs":{}"#,
        r#""outputs":{
            "result":{"ref":"inputs.number"},
            "\u0072esult":{"ref":"inputs.number"}
        }"#,
    );

    assert!(decode(&duplicate_outputs).is_err());

    let duplicate_policy = EMPTY.replace(
        r#""inputs":{}"#,
        r#""resources":{
            "parallelism":false,
            "\u0070arallelism":true
        },"inputs":{}"#,
    );

    assert!(decode(&duplicate_policy).is_err());
}

#[test]
fn rejects_invalid_values_through_contract_api() {
    for record in [
        r#"{"type":"Int","value":9223372036854775808}"#,
        r#"{"type":"UInt","value":18446744073709551616}"#,
        r#"{"type":"UInt","value":-0}"#,
        r#"{"type":"Float","value":42}"#,
        r#"{"type":"Int","value":42.0}"#,
        r#"{"type":"String","value":null}"#,
        r#"{"type":"String","value":"\uD800"}"#,
        r#"{"type":"Bool","value":1}"#,
        r#"{"type":"Int","value":{}}"#,
        r#"{"type":{"array":"Int","length":2},"value":[1]}"#,
        r#"{"type":{"array":"Int","length":2},"value":[1,2.0]}"#,
        r#"{"type":{"array":"Int","length":1},"value":[[1]]}"#,
        r#"{"type":{"array":"Int","length":1},"value":[null]}"#,
        r#"{"type":{"array":"Int","length":18446744073709551615},"value":[]}"#,
    ] {
        assert!(
            decode(&with_input(record)).is_err(),
            "accepted invalid value: {record}",
        );
    }
}

#[test]
fn rejects_invalid_step_variants_end_to_end() {
    for steps in [
        r#"[{"id":"a","primitive":"int.add@1","args":{
            "left":{"literal":1},
            "\u006ceft":{"literal":2}
        }}]"#,
        r#"[{"id":"a","check":{
            "primitive":"int.eq@1",
            "args":{"left":{"inout":"inputs.number"}}
        }}]"#,
        r#"[{"id":"a","primitive":"int.add@1","args":{
            "left":{"literal":1,"type":null}
        }}]"#,
        r#"[{"id":"a","primitive":"int.add@1","args":{
            "left":{"literal":[]}
        }}]"#,
        r#"[{"id":"a","primitive":"int.add@1","args":{},
            "skip_if":true}]"#,
        r#"[{"id":"a","primitive":"int.add@1","args":{},
            "ensures":true}]"#,
    ] {
        assert!(
            decode(&with_steps(steps)).is_err(),
            "accepted invalid step: {steps}",
        );
    }
}

#[test]
fn enforces_byte_and_depth_boundaries() {
    let json = with_input(r#"{"type":"String","value":"caffè 🦀 [{}]"}"#);

    let exact = DecodeLimits {
        max_input_bytes: json.len(),
        max_nesting_depth: 3,
    };

    assert!(Contract::from_json(&json, exact).is_ok());

    let insufficient_bytes = DecodeLimits {
        max_input_bytes: json.chars().count(),
        ..exact
    };

    assert!(matches!(
        Contract::from_json(&json, insufficient_bytes),
        Err(ContractDecodeError::InputTooLarge { .. }),
    ));

    let insufficient_depth = DecodeLimits {
        max_nesting_depth: 2,
        ..exact
    };

    assert!(matches!(
        Contract::from_json(&json, insufficient_depth),
        Err(ContractDecodeError::NestingTooDeep { .. }),
    ));

    for suffix in ["null", "{}", "[]", "true", "42"] {
        let trailing = format!("{EMPTY}{suffix}");

        assert!(decode(&trailing).is_err());
    }
}
