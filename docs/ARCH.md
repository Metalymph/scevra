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
- Ordered operations and their arguments.
- Explicit checks within the operation sequence.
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

JSON is the official serialized interchange representation.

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

Opaque external execution is planned through an explicitly authorized exec primitive and remains outside the initial pure runtime.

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
- Ordered checks and their dependencies.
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

Each runtime execution instance owns its mutable execution state:

- Typed value slots.
- Resource budget accounting.
- Output buffers.
- Execution progress and failure context.

Immutable SIR and primitive contracts may be shared.

Instructions execute sequentially within each instance.

Native hosts may execute multiple isolated instances concurrently using bounded standard library worker threads and queues.

Concurrent execution must preserve semantic determinism, enforce task-local and global resource budgets, and coordinate or reject conflicting observable effects.

Instance isolation alone does not guarantee semantic determinism when external effects are involved.

Single-task execution must not require unnecessary worker threads.

## 18. Parallel Compilation

The compiler is synchronous and independent of asynchronous runtimes.

The initial compiler uses a sequential compilation path.

Future compiler versions may compile independent contract sections concurrently.

- Independence must be explicitly declared and verified or statically established.
- Parallel compilation must use bounded worker concurrency.
- Prefer scoped standard library threads.
- Prefer borrowing and immutable shared data over unnecessary shared ownership.
- Merge compilation results and semantic diagnostics in deterministic order.
- Enforce host-configured compilation resource budgets.
- Preserve an efficient sequential path for small contracts.

Sequential and parallel compilation must produce equivalent SIR and semantic diagnostics under equivalent inputs and policies.

Parallel compilation must be justified by reproducible benchmarks.

Parallel compilation, concurrent runtime execution and task pagination are distinct mechanisms.

## 19. System Operation Delegation

The deterministic runtime core must remain independent of operating system services.

Host-specific operations must be delegated through explicit, capability-controlled interfaces.

- The host defines available capabilities and their restrictions.
- Task specifications cannot grant themselves additional privileges.
- Primitive contracts declare required capabilities and observable effects.
- Delegated operations remain subject to effective resource budgets.
- Unauthorized or unsupported operations produce structured failures.
- Relevant external state and environmental dependencies must be explicit.
- Delegation failures must preserve relevant diagnostic context.

Pure primitive execution must not require system operation delegation.

Native, embedded and remote hosts may expose different supported capability sets.

The initial runtime must not require filesystem access, networking, process spawning or system clocks.

Scoped filesystem operations are introduced in Milestone D.

Additional system operations require explicit architectural approval.

Opaque external execution is planned through an explicitly authorized exec primitive and remains outside the initial pure runtime.

## 20. Resource Setup

Both the compiler and runtime must expose explicit, host-configurable resource policies.

Resource configuration distinguishes:

- Host resource setup.
- Contract-declared resource requirements.
- Effective compilation and execution budgets.

Contract requirements must never expand host-authorized resources.

Supported resource dimensions may include:

- Compilation and execution work.
- Accounted memory consumption.
- Primitive invocation counts.
- Input and output sizes.
- Diagnostic generation.
- Worker concurrency.

Resource limits must be validated before expensive processing whenever possible and enforced dynamically when necessary.

Native concurrent execution must account for both task-local and global resource consumption.

Logical memory accounting must not be presented as a guarantee of process-level resident memory.

Unsupported or unenforceable resource constraints must produce structured failures.

Embedded configurations may expose a restricted set of enforceable resource limits.

Resource exhaustion must produce bounded, structured diagnostics consistent with Failure Exhaustive Context.

Resource accounting must remain lightweight, predictable and independent of mandatory operating system services.

## 21. Embedded SIR Runtime

Embedded execution is a first-class architectural requirement.

The minimal deterministic runtime must support no_std + alloc.

The following components must remain compatible with the embedded execution configuration:

- Typed SIR representation.
- Independent SIR verification.
- Sequential execution engine.
- Pure native primitives.
- Resource accounting.
- Structured execution results and diagnostics.

The embedded runtime accepts typed SIR without requiring JSON decoding.

All executable SIR must undergo independent validation regardless of its origin or representation.

The runtime core must not require:

- The compiler.
- Filesystem access.
- Networking.
- System clocks.
- Threads.
- Asynchronous runtimes.

Host-specific operations must be delegated through explicit capability-controlled interfaces.

Embedded hosts may provide restricted primitive catalogs and resource policies.

Compilation, serialization, transport and concurrent orchestration remain outside the minimal embedded runtime.

Native and embedded execution must preserve equivalent semantic behavior under equivalent inputs, capabilities and effective resource policies.

Embedded compatibility must be verified using actual no_std compilation targets.

Allocation-free execution is not an initial requirement and must not be claimed without implementation and verification.

## 22. Minimal Dependency Policy

Scevra uses stable Rust and edition 2024.

Dependencies must justify their computational, architectural and maintenance costs.

- Prefer core, alloc and std before introducing external dependencies.
- Use Serde and Serde JSON where typed JSON serialization is required.
- Enable only necessary dependency features.
- Keep serialization independent of the minimal deterministic execution core.
- Preserve no_std + alloc compatibility for typed SIR, verification, execution and pure primitives.
- Prefer standard library threads and synchronization for native concurrency.
- Prefer std::env::args_os for initial CLI argument parsing.
- Do not require Tokio, Rayon or asynchronous runtimes in the local toolchain.
- Evaluate asynchronous dependencies only for demonstrated requirements.
- Keep remote transport dependencies isolated from the compiler and runtime.
- Use established HTTP and TLS implementations or infrastructure.
- Avoid unnecessary crate boundaries, abstraction layers and dynamic dispatch.
- Evaluate direct and transitive dependency costs and license compatibility.
- Introduce new dependencies only with explicit approval.

Architectural minimalism must not compromise correctness, safety, semantic determinism, verifiability or portability.

Optimization-specific dependencies must be justified by reproducible benchmarks.

Small by design. Precise by definition.

## 23. Scevra Contract Design

- Scevra Contract is the declarative JSON compiler input.
- Every supported structure maps directly to typed Rust deserialization.
- Reject unknown fields and unsupported features.
- No user-defined functions, recursion, arbitrary expressions, explicit loops or branching.
- No implicit type conversions or dynamic evaluation.
- Use check as the single verification construct.
- Check position determines its role before, between or after operations.
- Checks use registered pure boolean predicates.
- Failed checks terminate execution with structured failure context.
- No requires, ensures or skip_if constructs.
- Compose registered, typed and versioned primitives.
- Bounded loops and controlled branching may exist inside primitives or future compiler-generated SIR.
- The initial SIR instruction set remains CALL, ASSERT and EMIT.

## 24. Value Access Model

- Arguments support literal, ref and inout.
- Values are immutable by default.
- ref provides shared immutable borrowing without unnecessary copies.
- Multiple shared references are permitted.
- inout provides exclusive mutable borrowing.
- Infer mutable slots from inout usage.
- Primitive signatures declare permitted access modes.
- Shared and exclusive accesses to the same slot must not overlap.
- References must not escape primitive invocations.
- Steps cannot mutate other step definitions or identities.
- SIR uses typed slot identifiers, never memory pointers.
- Analyze RAW, WAR and WAW dependencies.
- Independently verify access compatibility at runtime.
- Prefer owned values, Rust references and allocation reuse.
- Use Arc only when shared ownership across threads is necessary and supported.
- Mutability alone does not require Arc, locks or atomic reference counting.
- Execution instances must not implicitly share mutable state.
- Report known partial mutations after failure.

## 25. Permission System

Environmental capabilities are denied by default.

Planned permissions:

- allow_fs: filesystem access.
- allow_net: network access.
- allow_io: shorthand for filesystem and network access.
- allow_exec: external process and script execution.
- allow_env: environment variable access.
- allow_clock: system clock access.
- allow_random: external randomness.

Permissions support granular restrictions where applicable.
Contracts declare requirements but cannot grant themselves privileges.
The host authorizes effective permissions.
Compiler and runtime independently validate capability requirements.
Reject unsupported or unenforceable restrictions.
Pure primitives require no environmental permissions.
Remote clients operate under host-controlled permission and resource policies.

## 26. Opaque External Execution

- Introduce a planned versioned exec primitive.
- Require explicit host authorization for external programs and scripts.
- Compilation and execution authorization are independent.
- External code remains opaque to the compiler.
- Structural validation, SIR verification and supported resource enforcement remain mandatory.
- Opaque execution does not inherit deterministic guarantees from pure primitives.
- Capture exit status, bounded stdout and stderr, termination information and relevant failures.
- Exit status zero does not establish semantic correctness.
- Native checks may verify observable outcomes.
- Opaque operations are conservative dependency and parallelization barriers.
- Never claim process isolation or restrictions unless actually enforced.
- Reject execution when required isolation cannot be provided.
- Non-isolated execution requires separate explicit authorization and is disabled by default.
- External execution remains outside the minimal embedded runtime.

## 27. Runtime Portability and Dispatch

Maintain one shared deterministic no_std + alloc runtime core.

Planned execution environments:

- Native: Linux, macOS and Windows.
- WebAssembly: browser and WASI hosts.
- Embedded: constrained environments.

The compiler emits SIR metadata describing target compatibility, required capabilities, resource requirements and opaque operations.

Prefer portable SIR where possible.
Dispatch only to compatible, authorized execution environments.
Independently verify metadata against SIR instructions and primitive contracts.
Reject unsupported target capabilities.
Compile the shared Rust runtime to Wasm.
Direct SIR-to-Wasm code generation is not initially required.
Distinguish browser, WASI and native host capabilities.

## 28. Parallelism Policy

- Derive parallelization opportunities from verified dependencies, value accesses, effects and host policies.
- Contracts may explicitly disable parallelism through resource requirements.
- Contracts cannot force parallelism or exceed host limits.
- Disabling contract parallelism does not disable unrelated execution instances.
- Preserve sequential instruction execution in the initial runtime.
- Distinguish parallel compilation, future intra-task parallelism and inter-task concurrency.

## 29. Core Public API and Graph Introspection

The compiler and runtime expose strongly typed public Rust APIs.

Supported representations must include:

- Serde-compatible Scevra Contract structures.
- Typed Specification Tree.
- Contract dependency and access graph.
- Typed SIR and SIR graph.
- Typed execution results.
- Result graph and execution provenance.
- Structured failure context.

Public APIs expose parsing, validation, analysis, compilation, verification, execution, primitive discovery and introspection.

Graph nodes and relationships must have stable, explicit identities.

Graphs represent dependencies, value accesses, effects, verification results and relevant execution state.

Represent successive logical value versions without requiring physical copies.

Introspection must support selective queries and bounded serialization.

Graph materialization and provenance collection must be configurable and resource-bounded.

Do not require full graph materialization for ordinary embedded execution.

Keep serialization independent of the minimal runtime core.

CLI, remote, MCP and WebAssembly integrations consume the public core APIs without bypassing verification or permission policies.

Small by design. Precise by definition.

## 30. Formal Specification and Numeric Profiles

SPEC.md defines the normative Scevra Contract v0.

Contract value types include Bool, String, Int, UInt,
Float and homogeneous fixed-length arrays.

Null, arbitrary object values and user-defined types
are excluded by design.

The compiler resolves abstract numeric types according
to the selected target profile.

SIR records concrete numeric representations.

Numeric operations use defined checked semantics.
Overflow, underflow and invalid numeric operations
must produce structured failures.

Preserve literal precision before target resolution.

Arrays retain their element type and length during
exclusive inout mutations.

## 31. Scevra Execution Engine

The Scevra Execution Engine (SEE) provides two modes.

### SEE Lite

- Default execution mode.
- Minimal preparation and direct typed-slot dispatch.
- Optimized for startup, footprint and embedded execution.

### SEE Prepared

- Optional execution mode enabled through --prepared
  or equivalent host configuration.
- Prepared instruction tape and pre-resolved primitives.
- Reusable immutable plans.
- Isolated execution state and bounded scratch memory.

Both modes share the same verification, primitive,
permission and resource enforcement semantics.

Every execution applies its effective host policies.

Equivalent supported executions preserve equivalent
results and observable effect ordering.

Prepared execution may be excluded at build time.

Neither mode requires a general-purpose operand stack,
JIT, garbage collector or external asynchronous runtime.

The shared execution core remains Rust no_std + alloc.

## 32. Document Formats and Serialization Boundaries

The official document formats are:

- task.json: Scevra Contract.
- task.sir.json: compiled SIR.
- task.sout.json: Scevra Output.

Each document contains an explicit format discriminator,
version and identity.

Serde and serde_json are the reference JSON codec.

The SEE core is independent of serialization.

Embedded integrations can consume typed SIR and produce
typed SOUT without linking Serde or a JSON codec.

The remote execution server accepts SIR JSON and returns
SOUT JSON without requiring the compiler.

Alternative JSON codecs require reproducible performance
and semantic-equivalence benchmarks.

## 33. External Runtime Contract

The `exec` primitive is language-independent and supports
two execution modes:

- Unchecked: opaque subprocess execution.
- Checked: subprocess execution mediated by a compatible
  runtime adapter.

The optional `runtime` parameter selects a host-authorized
execution environment, defaulting to the system shell.

The optional `mode` parameter selects checked or unchecked
execution, defaulting to unchecked.

### Scevra External Runtime Contract

The Scevra External Runtime Contract (SERC) defines a
versioned, language-independent JSON protocol between
Scevra and external runtime adapters.

Its responsibilities include:

- Runtime identification and capability discovery.
- Effective permission and resource policy propagation.
- Pre-execution analysis of required effects.
- Binding analysis results to the executed artifact.
- Execution, cancellation and structured results.
- Reporting known and unknown external effect states.

SERC is independent of SIR and SOUT serialization.
External runtimes are not required to understand SIR.

Protocol messages must remain separate from ordinary
script stdout and stderr.

### Authority and Enforcement

Scevra and its host policy retain execution authority.

Runtime adapters may restrict inherited capabilities
but must never expand them.

Permissions and resource limits must propagate
transitively to imports and subprocesses.

Authorization to launch an external runtime does not
implicitly authorize that runtime to launch additional
processes.

Analysis and execution must both respect host-enforced
resource budgets and isolation requirements.

Adapter declarations alone do not constitute proof
of enforcement.

Checked execution must fail closed when its required
guarantees cannot be established or enforced.

Checked execution must never silently fall back to
unchecked execution.

Checked execution does not automatically imply purity,
determinism, termination or semantic correctness.

Ordered Scevra checks remain applicable to both
execution modes.

### Runtime Independence

Tempra Ergal is the planned reference SERC adapter.

Its effect system and runtime enforcement can translate
Scevra policies into language-level restrictions.

Tempra remains an independent external runtime.
Neither its compiler nor its VM is a required Scevra
dependency.

Other shells and execution environments may implement
the same adapter contract without modifying Scevra.

Unchecked execution belongs to Milestone D.
Checked execution and SERC belong to Milestone J.

The final primitive signature, protocol schema and
adapter discovery mechanism will be formalized in
their respective milestones.
