//! Public diagnostic classification and propagation tests.

use std::collections::BTreeSet;
use std::io::{self, Write};

use scevra_spec::{
    Contract, DecodeLimits, Identifier, ReferenceProblem, ReferenceSite, SpecErrorCode,
    StructuralError, ValueReference,
};

const EMPTY: &str =
    r#"{"format":"scevra","version":0,"id":"empty","inputs":{},"steps":[],"outputs":{}}"#;

const LIMITS: DecodeLimits = DecodeLimits {
    max_input_bytes: 4096,
    max_nesting_depth: 16,
};

#[test]
fn diagnostic_identifiers_are_stable_and_unique() {
    let cases = [
        (SpecErrorCode::InputTooLarge, "spec.decode.input_too_large"),
        (
            SpecErrorCode::NestingTooDeep,
            "spec.decode.nesting_too_deep",
        ),
        (SpecErrorCode::InvalidJson, "spec.decode.invalid_json"),
        (
            SpecErrorCode::DuplicateStep,
            "spec.structure.duplicate_step",
        ),
        (SpecErrorCode::UnknownInput, "spec.structure.unknown_input"),
        (SpecErrorCode::UnknownStep, "spec.structure.unknown_step"),
        (
            SpecErrorCode::ForwardReference,
            "spec.structure.forward_reference",
        ),
        (SpecErrorCode::CheckResult, "spec.structure.check_result"),
        (SpecErrorCode::Serialization, "spec.encode.serialization"),
        (SpecErrorCode::OutputIo, "spec.encode.io"),
    ];

    let mut unique = BTreeSet::new();

    for (code, expected) in cases {
        assert_eq!(code.as_str(), expected);
        assert_eq!(code.to_string(), expected);
        assert!(unique.insert(code.as_str()));
    }
}

#[test]
fn decoding_errors_expose_machine_readable_codes() {
    let limits = DecodeLimits {
        max_input_bytes: 1,
        ..LIMITS
    };

    let error = Contract::from_json(EMPTY, limits).unwrap_err();

    assert_eq!(error.code(), SpecErrorCode::InputTooLarge,);

    let limits = DecodeLimits {
        max_nesting_depth: 1,
        ..LIMITS
    };

    let error = Contract::from_json(EMPTY, limits).unwrap_err();

    assert_eq!(error.code(), SpecErrorCode::NestingTooDeep,);

    for json in ["{}", "null", "{"] {
        let error = Contract::from_json(json, LIMITS).unwrap_err();

        assert_eq!(error.code(), SpecErrorCode::InvalidJson,);
    }
}

#[test]
fn structural_codes_survive_error_wrapping() {
    for (problem, expected) in [
        (ReferenceProblem::UnknownInput, SpecErrorCode::UnknownInput),
        (ReferenceProblem::UnknownStep, SpecErrorCode::UnknownStep),
        (
            ReferenceProblem::ForwardReference,
            SpecErrorCode::ForwardReference,
        ),
        (ReferenceProblem::CheckResult, SpecErrorCode::CheckResult),
    ] {
        let error = StructuralError::InvalidReference {
            site: ReferenceSite::Output(Identifier::new("result").unwrap()),
            reference: ValueReference::parse("inputs.source").unwrap(),
            problem,
        };

        assert_eq!(problem.code(), expected);
        assert_eq!(error.code(), expected);
    }

    let duplicate = StructuralError::DuplicateStep {
        id: Identifier::new("duplicate").unwrap(),
        first_index: 0,
        duplicate_index: 1,
    };

    assert_eq!(duplicate.code(), SpecErrorCode::DuplicateStep,);

    let json = EMPTY.replace(
        r#""outputs":{}"#,
        r#""outputs":{"result":{"ref":"inputs.missing"}}"#,
    );

    let error = Contract::from_json(&json, LIMITS).unwrap_err();

    assert_eq!(error.code(), SpecErrorCode::UnknownInput,);

    let mut contract = Contract::from_json(EMPTY, LIMITS).unwrap();

    contract.outputs.insert(
        Identifier::new("result").unwrap(),
        ValueReference::parse("inputs.missing").unwrap(),
    );

    assert_eq!(
        contract.validate_structure().unwrap_err().code(),
        SpecErrorCode::UnknownInput,
    );

    assert_eq!(
        contract.to_json().unwrap_err().code(),
        SpecErrorCode::UnknownInput,
    );
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("intentional failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn writer_failures_have_distinct_diagnostic_codes() {
    let contract = Contract::from_json(EMPTY, LIMITS).unwrap();

    let error = contract.write_json(FailingWriter).unwrap_err();

    assert_eq!(error.code(), SpecErrorCode::OutputIo);

    assert!(std::error::Error::source(&error).is_some());
}
