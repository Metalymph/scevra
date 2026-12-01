# Scevra Architecture

## 1. Purpose

Scevra is a deterministic task compiler and runtime for explicitly specified, resource-bounded computations.

Its purpose is to execute formally representable tasks without neural inference, model weights, probabilistic token generation or external AI services.

Scevra is not a general-purpose AI agent, programming language or unrestricted shell automation system.

## 2. Architectural Principles

- Explicit specifications.
- Deterministic execution.
- Minimal computational overhead.
- CPU-native execution.
- Strongly typed internal representations.
- Explicit resource and capability constraints.
- Verifiable inputs, intermediate representations and outputs.
- Composable, versioned primitives.
- Minimal and intentional dependencies.
- Separation of compilation, execution and transport.

These principles are architectural requirements rather than optional optimizations.

## 3. Compilation Pipeline

```text
Task Specification (JSON)
          |
          v
Specification Tree (ST)
          |
          v
Semantic Verification
          |
          v
SIR Lowering
          |
          v
SIR Verification
          |
          v
Serialized SIR (JSON)
```

The compiler transforms declarative task specifications into a typed executable intermediate representation.

The initial compiler must not introduce unnecessary intermediate representations, optimization passes or general-purpose programming constructs.

## 4. Execution Pipeline

```text
SIR (JSON)
          |
          v
IR Validation
          |
          v
Capability & Resource Validation
          |
          v
Execution Engine
          |
          v
Native Primitive Dispatch
          |
          v
Postcondition Verification
          |
          v
Task Result (JSON)
```

The runtime must independently validate executable IR and must not assume that its input originated from a trusted compiler.

## 5. Component Boundaries

The following components represent the planned architecture. They must be introduced incrementally.

| Component | Responsibility |
|---|---|
| scevra-spec | Task specification types and structural validation |
| scevra-ir | Typed executable representation and IR verification |
| scevra-compiler | Semantic verification, analysis and lowering |
| scevra-primitives | Native operations and primitive contracts |
| scevra-runtime | Execution, resource enforcement and primitive dispatch |
| scevra-cli | Command-line compilation and execution |
| scevra-server | Optional remote compilation and execution |

The compiler and runtime must remain usable as Rust libraries independently of the CLI and server.

## 6. Task Specifications

JSON is the canonical external representation for task specifications.

Specifications describe:

- Version and task identity.
- Typed inputs.
- Resource requirements and limits.
- Preconditions.
- Ordered operations and their arguments.
- Postconditions.
- Declared outputs.

Specifications must explicitly reference supported primitives.

Unsupported operations, unknown fields and invalid references must be rejected rather than silently interpreted.

Features not implemented by a particular specification version must not be silently accepted.

## 7. Primitive Model

Primitives are small, native, versioned operations with explicit contracts.

Each primitive defines its:

- Stable identifier and version.
- Accepted argument types.
- Result types.
- Failure conditions.
- Observable effects.
- Required capabilities.
- Determinism guarantees.
- Resource characteristics, where available.

Primitives must be independently testable and composable.

The initial primitive catalog focuses on pure operations involving text, integers and booleans.

Filesystem operations and other observable effects will be introduced separately.

## 8. Task Intermediate Representation

SIR is a typed, serializable executable representation.

The initial execution model uses typed value slots and a minimal instruction set.

Initial instruction categories:

- CALL: invoke a registered primitive.
- ASSERT: validate a condition.
- EMIT: publish a declared output.

The initial SIR does not require arbitrary control flow, loops, recursion, dynamic code generation or a general-purpose instruction set.

JSON is the canonical serialized representation.

## 9. Runtime

The deterministic execution engine is synchronous and sequential per execution instance.

Multiple isolated execution instances may execute concurrently across CPU cores.

The embedded runtime must support no_std.

No asynchronous runtime is required by the local toolchain.

System operations must be delegated through explicit host interfaces.

It must not require:

- A GPU.
- A neural model.
- An asynchronous runtime.
- A persistent background process.
- An external inference service.

Native primitive dispatch should remain simple and predictable.

Resource limits must be enforced according to host policy and the supported execution model.

Unsupported or unenforceable constraints must be reported explicitly.

## 10. Determinism

Equivalent task specifications, primitive versions, inputs, observable initial state and execution policies must produce equivalent semantic results.

Execution timing and machine-specific measurements are not part of semantic determinism.

Operations depending on external state must declare their effects and relevant environmental dependencies.

Failures must be structured, explicit and reproducible wherever the execution environment permits.

## 11. Capabilities and Effects

A task specification cannot grant itself additional privileges.

Capabilities are provided and constrained by the host.

The compiler and runtime must reject operations requiring unavailable capabilities.

Observable effects must be explicit.

Arbitrary shell execution is outside the initial supported execution model.

## 12. Static Analysis and Task Pagination

Future compiler versions may analyze:

- Operation dependencies.
- Computational cost.
- Resource requirements.
- Effect boundaries.
- Partitionability.

When a valid task exceeds the supported execution budget of a single phase, the compiler may propose a deterministic partition into two or three execution phases.

A pagination proposal must preserve:

- Task semantics.
- Operation dependencies.
- Capability restrictions.
- Overall resource budgets.
- Preconditions and postconditions.
- Observable effect consistency.

Pagination must not be used to bypass execution limits.

The compiler returns a structured proposal. Approval or rejection is handled by the host, CLI or remote client.

Tasks that cannot be safely partitioned within the configured limits must be rejected.

Pagination applies to formal task specifications, not unrestricted natural-language prompts.

## 13. Bounded Heuristic Search

Future versions may introduce bounded symbolic or heuristic search over explicitly supported operations.

Search must remain:

- Deterministic under equivalent inputs and policies.
- Explicitly resource-bounded.
- Independently verifiable.
- Free from neural inference.

This is separate from task pagination and is not required by the initial compiler or runtime.

## 14. CLI and Remote Execution

The planned command-line interfaces support:

```text
scevra compile task.json
scevra run task.json
scevrai task.sir.json
```

An optional server may expose remote compilation and execution.

Transport, authentication, request framing and network concurrency belong to the server layer, not the compiler or runtime core.

Remote execution must preserve the same verification and capability guarantees as local execution.

## 15. Performance Philosophy

Scevra prioritizes low memory consumption, low startup latency and minimal runtime overhead.

The implementation must favor straightforward algorithms and data structures before introducing specialized optimization techniques.

SIMD, caching and parallel execution must be justified by reproducible benchmarks.

The reference development hardware is an Apple M3 Pro with 18 GB of unified memory.

Performance targets are documented separately and must not be presented as measured results.

## 16. Scope and Evolution

The initial implementation focuses on a minimal specification, deterministic compilation, IR verification and pure native primitives.

More advanced capabilities must be introduced incrementally through explicit milestones.

Architectural complexity must be justified by concrete requirements.

Scevra must remain small by design and precise by definition.

---

## 17. Execution Instances

Each compiled task produces an isolated execution instance with its own:

- Value slot registry
- Primitive dispatch table
- Resource budget tracker
- Output buffer

Execution instances are independent and do not share state across instances.

Instance isolation guarantees deterministic behavior and predictable resource accounting.

Instance lifecycle is managed through explicit start and termination signals.

## 18. Parallel Compilation

The compiler phase is single-threaded and deterministic.

Multiple compilation passes may run sequentially within a single compilation unit.

Parallel compilation is not required for the initial implementation.

Compilation results are deterministic regardless of pass ordering.

## 19. System Operation Delegation

The runtime delegates system-level operations through explicit host interfaces:

- File system access via dedicated file primitive
- Process spawning via dedicated process primitive
- Network operations via dedicated network primitive
- Signal handling via dedicated signal primitive

No direct OS access is permitted from the runtime.

All system operations must be explicitly declared in the task specification.

## 20. Resource Setup

Resource budgets are established at execution start:

- CPU time limit from host policy
- Memory limit from host policy
- Primitive call limits from task specification
- Output size limits from task specification

Resource tracking occurs per execution instance.

Resource exhaustion triggers explicit failure with diagnostic information.

## 21. Embedded SIR Runtime

The SIR runtime is embedded directly in the compiled artifact.

No external runtime dependencies are required.

The runtime provides:

- Value slot management
- Primitive dispatch
- Resource tracking
- Output buffering
- Failure reporting

The runtime is synchronous and sequential per instance.

## 22. Minimal Dependency Policy

Scevra uses only stable Rust with edition 2024.

No external crates are required for the core compiler and runtime.

The standard library provides all necessary functionality.

Dependencies are introduced only through explicit milestones.

No no_std workarounds are required for the initial implementation.

---
