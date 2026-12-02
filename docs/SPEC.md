# Scevra Formal Specification v0

Status: Accepted for implementation.

This document defines the normative Scevra Contract v0 and the architectural boundaries of its compilation and execution pipeline.

## 1. Design Principles

Scevra Contract is a declarative, strictly typed JSON format.

Every accepted structure must map directly to a typed Rust representation.

Contracts describe computations through registered, typed and versioned primitives.

The following constructs are excluded by design:

- User-defined functions and types.
- Explicit loops and branching.
- Recursion.
- Arbitrary expressions and dynamic evaluation.
- Implicit type conversions.
- Null values.
- Arbitrary object values.

Compiler-generated SIR and native primitive implementations may contain bounded control flow.

## 2. Document Formats

| Format | Extension | Discriminator |
|---|---|---|
| Scevra Contract | .json | scevra |
| Scevra Intermediate Representation | .sir.json | sir |
| Scevra Output | .sout.json | sout |

Every document declares its format, version and identity.

File extensions are naming conventions, not trusted format identifiers.

JSON is the official interchange format.

## 3. Contract Grammar

```text
Contract :=
    format: "scevra"
    version: 0
    id: Identifier
    permissions?: PermissionRequirements
    resources?: ResourceRequirements
    inputs: Map<Identifier, TypedValue>
    steps: List<Step>
    outputs: Map<Identifier, Reference>

Step := Call | Check

Call :=
    id: Identifier
    primitive: PrimitiveId
    args: Map<Identifier, Argument>

Check :=
    id: Identifier
    check:
        primitive: PrimitiveId
        args: Map<Identifier, ReadArgument>

Argument := Literal | Reference | InOut

ReadArgument := Literal | Reference

Literal :=
    literal: Value
    type?: ValueType

TypedValue :=
    type: ValueType
    value: Value

Reference :=
    ref: ReferencePath

InOut :=
    inout: ReferencePath

ScalarType :=
    "Bool" | "String" | "Int" | "UInt" | "Float"

ValueType :=
    ScalarType | ArrayType

ArrayType :=
    array: ScalarType
    length: UnsignedInteger

Value :=
    Boolean | String | Number | List<ScalarValue>

ScalarValue :=
    Boolean | String | Number

PermissionRequirements :=
    {}

ResourceRequirements :=
    parallelism?: Boolean

```

Fields marked with ? may be omitted but cannot contain null.

Every structure is closed. Unknown fields are rejected.

## 4. Identifiers and Ordering

Identifiers follow the grammar:

```text
Identifier  = [a-z][a-z0-9_-]*
Namespace   = Identifier ("." Identifier)*
PrimitiveId = Namespace "@" PositiveInteger
```

Primitive versions are explicit positive integers without leading zeroes, representable as u32.

Primitive names are case-sensitive.

Step identities are unique within a contract.

Map ordering has no semantic significance.

Serialization uses deterministic key ordering.
A byte-level canonical JSON encoding is not defined in v0.

Empty input maps, step lists and output maps are permitted.

The steps array defines logical execution order.

Small by design. Precise by definition.

## 5. Value Type System

Scevra Contract supports:

- Bool.
- String.
- Int.
- UInt.
- Float.
- Homogeneous fixed-length arrays.

Strings contain valid UTF-8.

Null and arbitrary object values are permanently excluded.

JSON objects used by the contract grammar are structural records, not runtime values.

## 6. Target-Aware Numeric Representation

Contract numeric types are abstract.

The compiler resolves them into concrete SIR types using the selected Target Profile.

| Contract | SIR |
|---|---|
| Int | I32 or I64 |
| UInt | U32 or U64 |
| Float | F32 or F64 |

Desktop and server profiles default to 64-bit numeric representations.

Embedded and WebAssembly profiles may select supported numeric widths.

Numeric widths are determined by the target profile, not implicitly by operating system or pointer width.

The SIR records resolved numeric types and profile requirements.

The runtime must not silently reinterpret numeric widths.

## 7. Numeric Literals

Untyped JSON integer literals infer Int.

JSON numbers containing a fractional part or exponent infer Float.

UInt requires explicit typing.

Explicit types must match the JSON value representation.

Negative unsigned values are rejected.

Preserve numeric precision until target resolution.

Integer literals must fit the abstract signed or unsigned
64-bit domain, according to their declared or inferred type.

Floating-point literals retain their original numeric
representation until conversion to the selected target type.

Explicit Float values require a fractional part or exponent.

Integer negative zero represents zero.
Unsigned literals must not contain a negative sign.

Target-dependent range and precision validation belongs
to semantic compilation, not structural validation.

Do not parse integer literals through floating-point intermediates.

Do not narrow floating-point literals through intermediate precision when this would change rounding semantics.

Reject values outside the selected target range.

## 8. Numeric Safety

All supported arithmetic operations have defined checked semantics.

Reject:

- Integer overflow and unsigned underflow.
- Signed arithmetic results outside the representable range.
- Division or remainder by zero.
- Invalid signed minimum-value negation or division.
- Floating-point overflow.
- NaN and infinity.
- Nonzero floating-point results rounded to zero.

Representable subnormal floating-point values are permitted.

Floating-point literal conversion follows the same rounding
and range rules as floating-point arithmetic.

Exact zero results are valid.
A mathematically nonzero result rounded to zero is a failure.

Targets unable to preserve the required floating-point
semantics must reject the corresponding numeric profile.

Use IEEE 754 binary32 or binary64 semantics with round-to-nearest, ties-to-even.

Preserve signed floating-point zero.

Implicit numeric conversions, wrapping arithmetic and fast-math transformations are prohibited.

Support checked basic integer and floating-point arithmetic from the initial functional numeric implementation.

Debug and release builds must preserve equivalent arithmetic semantics.

Determinism is defined relative to equivalent numeric profiles, primitive versions, inputs, policies and relevant environmental state.

## 9. Arrays

Arrays contain homogeneous values of a supported scalar type.

An explicitly typed array uses the following representation:

```json
{
  "type": {
    "array": "Int",
    "length": 3
  },
  "value": [10, 20, -30]
}
```

Array invariants:

- Element type is fixed.
- Length is fixed after construction.
- Declared length must match the actual element count.
- Length and allocation sizes must fit host representation
  and resource limits without overflow.
- Empty arrays require an explicit element type.
- Untyped nonempty array literals require homogeneous inferred element types.
- Heterogeneous arrays are prohibited.
- Nested arrays are unsupported in v0.
- Null and object elements are prohibited.

Array length need not be statically known for every primitive-produced array.

A primitive may construct a new array with a different length.

An existing array cannot be resized through inout.

Prefer specialized contiguous typed storage, such as Box<[i32]>, instead of individually tagged elements.

## 10. Value Access Model

Arguments support three access modes:

- literal: directly supplied value.
- ref: shared immutable borrowing.
- inout: exclusive mutable borrowing.

Values are immutable by default.

The compiler infers mutable slots from inout usage.

Multiple shared references to the same value are permitted.

Shared and exclusive access to the same slot must not overlap.

Multiple exclusive accesses to the same slot must not overlap.

Aliasing restrictions apply both within primitive invocations
and across concurrently executed operations.

Primitive signatures declare permitted access modes.

References cannot escape primitive invocations.

Both input values and previous primitive output slots may be mutated through inout.

Mutation preserves slot identity and value type.

Array mutation additionally preserves array length.

Subsequent references observe the updated value.

## 11. Reference Paths

Supported reference paths:

```text
inputs.<identifier>
steps.<step_id>.<output_id>
```

References cannot target future steps, check results, arbitrary expressions or dynamic paths.

Input references must resolve to declared input identities.

Step references must resolve to earlier primitive calls.
Primitive output identities are resolved during semantic compilation.

Contract output references are resolved against the final
successful execution state.

SIR references use typed slot identifiers, never memory pointers.

## 12. Ownership and Dependency Analysis

Prefer owned values and Rust shared or exclusive references.

Avoid unnecessary copying, locks and atomic reference counting.

Use Arc only where shared ownership is required and supported.

Analyze read-after-write, write-after-read and write-after-write dependencies.

Array access exclusivity applies to the complete array in v0.

Execution instances do not implicitly share mutable state.

Logical value versions may support provenance without requiring physical copies.

Known partial mutations after failure must be reported.

## 13. Unified Verification

check is the only explicit verification construct.

Its position determines whether it acts before, between or after operations.

Checks invoke registered pure predicates returning Bool.

Checks cannot accept inout arguments or perform environmental effects.

A true result permits execution to continue.

A false result or predicate failure terminates execution with structured failure context.

Subsequent observable effects must not occur before a preceding check succeeds.

No implicit rollback is provided.

requires, ensures, skip_if and explicit branching are not supported.

## 14. Strict Deserialization

Reject:

- Unknown, missing or duplicate fields.
- Duplicate decoded JSON object keys.
- Duplicate step identities.
- Unsupported format discriminators and versions.
- Invalid identifiers and reference paths.
- References to nonexistent or future steps.
- References to check results.
- Incompatible value types.
- Numeric and array length violations.
- Unsupported structures and features.
- Explicit null, including in optional fields.
- Invalid JSON syntax and trailing input.
- Input exceeding configured resource limits.

Deserialize directly into strongly typed structures.

Do not use serde_json::Value as the internal Specification Tree.

Structural validation must not require the compiler, primitive catalog or runtime.

Primitive existence, signatures, output identities and access compatibility are verified during semantic compilation.

## 15. Permission System

Environmental capabilities are denied by default.

Planned permissions:

- allow_fs.
- allow_net.
- allow_io, equivalent to allow_fs and allow_net.
- allow_exec.
- allow_env.
- allow_clock.
- allow_random.

Contracts declare requirements but cannot grant themselves privileges.

The host controls effective permissions.

Unsupported or unenforceable restrictions are rejected.

The initial pure contract implementation accepts an empty permissions object or omission.

Nonempty unsupported permission declarations are rejected.

## 16. Resource Requirements

Host resource limits are mandatory and cannot be bypassed.

The initial contract resource structure supports an optional parallelism boolean.

false prohibits intra-task parallel execution.

true permits but does not require parallel execution.

Omission delegates the decision to host policy.

The compiler must verify dependencies and effects before parallelization.

Parallelism restrictions do not prohibit independent execution instances.

Unsupported resource fields are rejected.

## 17. Opaque External Execution

The planned exec primitive delegates external processes to an authorized host.

External operations are opaque and do not inherit deterministic guarantees.

Compilation and runtime authorization remain independent.

External execution never bypasses structural validation, SIR verification or enforceable resource limits.

Unsupported isolation requirements cause explicit rejection.

Native checks may verify observable outcomes.

## 18. Scevra Intermediate Representation

SIR is the sole public compiled execution representation.

The compiler resolves symbolic references, concrete numeric types, primitive identities, access modes and mutable slots.

SIR includes target compatibility, capability requirements and resource metadata.

The initial instruction set consists of CALL, ASSERT and EMIT.

Future compiler-generated control flow must remain bounded and independently verifiable.

The runtime independently verifies SIR before execution.

## 19. Scevra Execution Engine

The Scevra Execution Engine (SEE) provides two execution modes.

### SEE Lite

- Default execution mode.
- Minimal execution preparation.
- Direct typed-slot and primitive dispatch.
- Low startup overhead.
- Suitable for constrained and embedded environments.

### SEE Prepared

- Explicit opt-in execution mode.
- Enabled through --prepared or equivalent host configuration.
- Prepared instruction tape.
- Pre-resolved primitive dispatch.
- Reusable immutable execution plans.
- Isolated value arenas and bounded scratch memory.

Prepared plans must not retain or transfer unauthorized host privileges.

Every execution independently enforces effective host permissions
and resource budgets.

Prepared execution is optional at build time.
Lite-only embedded builds may exclude preparation and plan caching.

Both modes share the same verifier, primitive semantics, typed values, resource enforcement and permission system.

Neither mode requires a general-purpose operand stack, secondary public bytecode, JIT or garbage collector.

Under equivalent supported conditions, both modes preserve equivalent computation results and observable effect ordering.

## 20. Runtime Portability

The shared SEE core uses Rust no_std + alloc.

Native, WebAssembly and embedded hosts provide target-specific capabilities through adapters.

No external asynchronous runtime, including Tokio, is required by the core.

Unsupported target capabilities must be rejected.

## 21. Scevra Output

SOUT is the structured execution result.

Success and failure are distinct typed variants.

Failure results include structured diagnostics and relevant known partial state.

Optional result graphs expose bounded execution provenance.

Successful outputs are not published as verified before required checks complete.

Output emission should minimize copying through borrowing,
ownership transfer or bounded streaming where supported.

Failure results must distinguish known partial effects
from unknown effect state.

## 22. Serialization Boundaries

Serde and serde_json are the reference JSON codec for the compiler and native host integrations.

Deserialize directly into typed representations.

Preserve numeric literal precision before target resolution.

Codec implementations must enforce identical structural,
numeric and duplicate-key validation semantics.

Avoid unnecessary intermediate JSON trees and complete output copies.

Prefer compact serialization and bounded output.

The shared runtime core remains independent of serialization.

Embedded integrations may provide typed SIR directly and receive typed SOUT without linking Serde or a JSON codec.

JSON decoding is optional for embedded and WebAssembly integrations.

Native and prepared execution must not weaken validation.

Alternative codecs require reproducible performance and semantic-equivalence benchmarks.

## 23. Remote Execution

The execution server receives SIR JSON and returns SOUT JSON.

The server independently verifies SIR and applies host-controlled permissions, resource limits and isolation policies.

The execution server does not require the compiler.

Transport authentication and failures remain distinct from task execution results.

## 24. Reference Contract

The following example illustrates array mutation, shared access and verification. Primitive availability depends on the implemented catalog.

```json
{
  "format": "scevra",
  "version": 0,
  "id": "array-mutation",
  "permissions": {},
  "resources": {
    "parallelism": false
  },
  "inputs": {
    "numbers": {
      "type": {
        "array": "Int",
        "length": 3
      },
      "value": [10, 20, 30]
    }
  },
  "steps": [
    {
      "id": "update",
      "primitive": "array.set@1",
      "args": {
        "array": {"inout": "inputs.numbers"},
        "index": {"literal": 1, "type": "UInt"},
        "value": {"literal": -99}
      }
    },
    {
      "id": "read",
      "primitive": "array.get@1",
      "args": {
        "array": {"ref": "inputs.numbers"},
        "index": {"literal": 1, "type": "UInt"}
      }
    },
    {
      "id": "verify",
      "check": {
        "primitive": "int.eq@1",
        "args": {
          "left": {"ref": "steps.read.value"},
          "right": {"literal": -99}
        }
      }
    }
  ],
  "outputs": {
    "result": {"ref": "inputs.numbers"}
  }
}
```

## 25. Public Introspection API

Expose documented, strongly typed Rust APIs for:

- Contract parsing and structural validation.
- Specification Tree inspection.
- Contract dependency and access graphs.
- Semantic compilation.
- SIR inspection and verification.
- Primitive and capability discovery.
- SEE execution.
- Typed SOUT inspection.
- Result graphs and execution provenance.

Representations support optional Serde serialization where applicable.

Graphs use stable identities and deterministic ordering.

Graph queries, materialization and serialization are selective and resource-bounded.

Introspection must not expose unauthorized information.

CLI, HTTP, MCP and WebAssembly integrations consume these public APIs.

## 26. Implementation Boundaries

Milestone A implements the typed Contract representation, strict deserialization, structural validation, fixtures and public specification APIs.

Milestone B defines concrete SIR structures, semantic verification, target resolution and lowering.

Milestone C implements the minimal SEE runtime, primitive execution and typed results.

Prepared execution, environmental adapters and ecosystem integrations are implemented according to their respective roadmap dependencies.

The exact SIR and SOUT wire schemas are defined in their respective milestones.

Planned capabilities must not be presented as implemented.

Small by design. Precise by definition.
