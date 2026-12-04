# Public Specification API

`scevra-spec` provides the strongly typed representation,
JSON codec and structural validation of Scevra Contract v0.

The crate is independent of the primitive catalog,
semantic compiler and execution runtime.

## Processing boundaries

The specification layer is responsible for:

- Validated identifiers and versioned primitive identities.
- Abstract scalar and homogeneous array types.
- Lossless numeric literal representation.
- Literal, shared and exclusive argument access modes.
- Ordered primitive calls and read-only checks.
- Strict JSON decoding.
- Structural validation.
- Deterministic JSON serialization.
- Stable diagnostic classifications.

Semantic compilation is responsible for primitive resolution,
signature compatibility, concrete numeric representations,
predicate purity and access compatibility.

Structural validity does not establish that a contract
can be compiled or executed.

## Decode and inspect

The caller must provide input size and nesting limits.
The contract cannot override these limits.

```rust
use scevra_spec::{
    Contract, DecodeLimits, Identifier,
    NumericValue, ScalarValue, Value,
};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let json = r#"{
    "format": "scevra",
    "version": 0,
    "id": "example",
    "inputs": {
        "number": {
            "type": "Int",
            "value": 42
        }
    },
    "steps": [],
    "outputs": {
        "result": {
            "ref": "inputs.number"
        }
    }
}"#;

let limits = DecodeLimits {
    max_input_bytes: 4096,
    max_nesting_depth: 16,
};

let contract = Contract::from_json(json, limits)?;

assert_eq!(contract.id.as_str(), "example");

let number = Identifier::new("number")?;

assert_eq!(
    contract.inputs.get(&number),
    Some(&Value::Scalar(ScalarValue::Numeric(
        NumericValue::Int(42),
    ))),
);

assert!(contract.validate_structure().is_ok());
# Ok(())
# }
```

The decoder rejects unsupported formats, unknown fields,
duplicate keys, explicit null, incompatible value types
and invalid structural references.

Floating-point literals retain their original JSON numeric
lexemes until target-dependent semantic compilation.

## Programmatic construction

Contracts can be constructed directly using the typed
Rust representation.

Public contract fields permit programmatic modification.
Such modifications require renewed structural validation.

```rust
use std::collections::BTreeMap;

use scevra_spec::{
    Contract, ContractVersion, Identifier,
    NumericValue, ScalarValue, Value, ValueReference,
};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let source = Identifier::new("source")?;
let result = Identifier::new("result")?;

let contract = Contract {
    version: ContractVersion::V0,
    id: Identifier::new("programmatic")?,
    permissions: None,
    resources: None,
    inputs: BTreeMap::from([
        (
            source,
            Value::Scalar(ScalarValue::Numeric(
                NumericValue::Int(42),
            )),
        ),
    ]),
    steps: Vec::new(),
    outputs: BTreeMap::from([
        (
            result,
            ValueReference::parse("inputs.source")?,
        ),
    ]),
};

contract.validate_structure()?;

assert_eq!(contract.inputs.len(), 1);
assert_eq!(contract.outputs.len(), 1);
# Ok(())
# }
```

Successful validation applies to the current contract
state, not to subsequent modifications.

## Serialization and round-trip

Public contract serialization methods perform structural
validation before encoding.

```rust
use scevra_spec::{Contract, DecodeLimits};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let limits = DecodeLimits {
    max_input_bytes: 4096,
    max_nesting_depth: 16,
};

let json = r#"{
    "format": "scevra",
    "version": 0,
    "id": "roundtrip",
    "inputs": {
        "number": {
            "type": "Float",
            "value": 1.500
        }
    },
    "steps": [],
    "outputs": {}
}"#;

let contract = Contract::from_json(json, limits)?;

let compact = contract.to_json()?;
let formatted = contract.to_json_pretty()?;

assert!(compact.contains("1.500"));

assert_eq!(
    Contract::from_json(&compact, limits)?,
    contract,
);

assert_eq!(
    Contract::from_json(&formatted, limits)?,
    contract,
);

let mut output = Vec::new();

contract.write_json(&mut output)?;

assert_eq!(output.as_slice(), compact.as_bytes());
# Ok(())
# }
```

Map ordering is deterministic. Step order and floating-point
lexemes are preserved.

Serialization may normalize whitespace, field ordering
and inferred literal types.

Byte-level canonical JSON is not defined in v0.

JSON is the supported lossless wire codec. Equivalent
behavior is not guaranteed for arbitrary Serde codecs.

## Diagnostics

Public contract operations expose typed errors and stable
machine-readable diagnostic codes.

Applications should classify failures using these codes
instead of parsing human-readable error messages.

```rust
use scevra_spec::{
    Contract, DecodeLimits, SpecErrorCode,
};

let json = r#"{
    "format": "scevra",
    "version": 0,
    "id": "invalid-reference",
    "inputs": {},
    "steps": [],
    "outputs": {
        "result": {
            "ref": "inputs.missing"
        }
    }
}"#;

let limits = DecodeLimits {
    max_input_bytes: 4096,
    max_nesting_depth: 16,
};

let error = Contract::from_json(json, limits)
    .unwrap_err();

assert_eq!(
    error.code(),
    SpecErrorCode::UnknownInput,
);

assert_eq!(
    error.code().as_str(),
    "spec.structure.unknown_input",
);
```

Diagnostic codes may be extended in future versions.
Human-readable messages are not stable protocol identifiers.

Nested JSON diagnostics do not currently guarantee absolute
source positions within the original document.

## Resource and permission boundaries

Decode limits constrain input bytes and JSON nesting depth.
They do not represent a complete memory or execution budget.

The caller remains responsible for bounding input acquisition,
output size, buffering and publication.

Direct writer serialization does not flush the writer or
provide atomic publication. Writer failures may leave
partial JSON output.

Contract permission declarations never grant privileges.
Effective permissions and execution budgets remain under
host authority.

The initial contract implementation accepts only empty
permission declarations or their omission.

Resource declarations can prohibit intra-task parallelism
or permit it subject to host policy and dependency analysis.

## Stability and determinism

Under equivalent typed contract state:

- Map serialization order is deterministic.
- Logical step ordering is preserved.
- Structural validation reports the first violation
  in deterministic validation order.
- Floating-point lexemes remain lossless.
- Diagnostic classifications are machine-readable.

These properties concern the specification layer.
Execution determinism depends on the semantic compiler,
primitive implementations, numeric profile and effective
host policies.
