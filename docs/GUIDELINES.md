# Scevra Engineering Guidelines

## 1. Engineering Priorities

Engineering decisions must prioritize, in order:

1. Correctness.
2. Safety.
3. Semantic determinism.
4. Verifiability.
5. Simplicity.
6. Computational efficiency.
7. Extensibility.

Features must justify their architectural and computational costs.

## 2. Rust

- Use stable Rust and edition 2024.
- Prefer idiomatic, explicit and readable Rust.
- Use strong typing to represent invariants.
- Prefer compile-time guarantees over unnecessary runtime checks.
- Avoid unnecessary abstractions and indirection.
- Avoid unsafe Rust unless explicitly justified, reviewed and documented.
- Do not require nightly Rust.

## 3. Dependencies

- Prefer the Rust standard library, core and alloc.
- Introduce dependencies only for concrete requirements.
- Prefer actively maintained, stable libraries.
- Review dependency licenses and compatibility with AGPL-3.0-only.
- Avoid overlapping dependencies.
- Keep Cargo.lock under version control.
- Do not introduce dependencies for hypothetical future requirements.
- Use Serde and Serde JSON where typed JSON serialization is required.
- Enable only necessary dependency features.
- Keep serialization dependencies independent of the minimal execution core.
- Prefer standard library threads and synchronization for native concurrency.
- Do not require Tokio in the compiler, runtime core or local CLI.
- Evaluate asynchronous runtimes only for demonstrated requirements.
- Avoid additional concurrency frameworks, including Rayon, unless explicitly justified and approved.
- Prefer std::env::args_os for initial CLI argument parsing.
- Avoid unnecessary error-handling, utility and benchmarking frameworks.
- Do not create custom HTTP or TLS implementations to avoid dependencies.
- Keep remote transport dependencies isolated from the core.
- Avoid unnecessary crate boundaries, abstraction layers and dynamic dispatch.
- Prefer static dispatch where practical without introducing excessive specialization or complexity.
- Evaluate direct and transitive dependency costs.
- New dependencies require explicit approval.
- Measure performance before adding optimization-specific dependencies.

## 4. Architecture

- Follow the component boundaries defined in ARCH.md.
- Keep the compiler and runtime independent of transport and user interfaces.
- Keep the runtime synchronous.
- Introduce asynchronous dependencies only in components that require them.
- Prefer direct transformations over unnecessary intermediate representations.
- Avoid speculative extension mechanisms.
- Keep primitives independently testable.
- Introduce features according to ROADMAP.md.

## 5. Determinism

- Equivalent inputs and execution conditions must produce equivalent semantic results.
- Avoid implicit dependencies on clocks, randomness, environment variables or machine-specific state.
- Declare observable effects and environmental dependencies.
- Ensure stable ordering wherever ordering affects semantic results or serialized representations.
- Use explicit primitive versions.
- Do not silently approximate unsupported behavior.

## 6. Resource Efficiency

- Minimize allocations and unnecessary memory copies.
- Avoid unbounded collections and computational work.
- Prefer predictable algorithms and data structures.
- Avoid mandatory background processes.
- Do not require a GPU or neural inference.
- Introduce caching, SIMD and parallelism only when justified by reproducible measurements.
- Measure performance using optimized builds.
- Never sacrifice correctness or safety for unverified performance improvements.

## 7. Error Handling

- Use explicit and typed errors.
- Report unsupported operations and invalid inputs clearly.
- Avoid panics for recoverable failures or malformed external input.
- Do not silently discard errors.
- Keep diagnostics structured and suitable for machine consumption.
- Never claim successful execution when required verification has failed.

## 8. Security and Capabilities

- Treat external specifications and serialized SIR as untrusted input.
- Validate executable SIR independently of compilation.
- Enforce host-controlled capabilities.
- Do not allow tasks to grant themselves additional privileges.
- Reject unauthorized resource access.
- Reject unsupported or unenforceable constraints.
- Make resource consumption and observable effects explicit.
- Do not introduce unrestricted or implicitly authorized shell execution.

## 9. Testing

- Every implemented primitive must have an explicit contract and corresponding tests.
- Test normal behavior, boundary conditions and invalid inputs.
- Include negative tests for validation and verification components.
- Test deterministic behavior where applicable.
- Prefer small, independent and reproducible tests.
- Add regression tests for confirmed defects.
- Do not weaken tests to make incorrect implementations pass.
- Do not introduce tests that depend on arbitrary timing thresholds into the standard correctness suite.

## 10. Documentation

- Write project documentation and source code comments in English.
- Document public APIs, public types and their invariants using Rust documentation comments.
- Document error conditions, observable effects and relevant resource characteristics.
- Keep examples consistent with implemented behavior.
- Clearly distinguish planned features, performance targets and measured results.
- Update documentation when public contracts change.

## 11. Development Workflow

Use Just as the development command orchestrator.

Run the following command before considering an implementation task complete:

    just ci

Changes must pass formatting, compilation, Clippy and tests.

Keep changes focused, incremental and independently verifiable.

Do not mix unrelated refactoring with feature implementation.

Do not implement features outside the active milestone without explicit approval.

## 12. Performance Validation

Performance claims must be supported by reproducible benchmarks.

Record the hardware, operating system, Rust version, build profile, workload and relevant configuration.

Distinguish compilation time, runtime execution time, external tool execution time and total end-to-end latency.

Measure memory consumption and startup overhead where relevant.

Performance targets are engineering objectives, not established guarantees.

## 13. Project Scope

Scevra is a deterministic task compiler and runtime.

It is not a general-purpose programming language, neural inference engine or unrestricted autonomous agent.

Unsupported tasks must fail explicitly.

Architectural complexity must remain proportional to demonstrated requirements.

Small by design. Precise by definition.

---

## 14. Resource Limits

Resource limits are a fundamental execution contract.

- Every task must execute within explicit, host-controlled resource limits.
- Resource budgets must be measurable and enforceable.
- Track operation counts, memory consumption, output size and other relevant resource dimensions.
- Validate resource requirements before execution whenever possible.
- Enforce dynamic limits when static verification is insufficient.
- Reject unsupported or unenforceable resource constraints.
- Report resource exhaustion through structured errors.
- Tasks must never expand their own resource budgets.
- Task partitioning must preserve overall resource budgets.
- Resource enforcement mechanisms must remain lightweight and predictable.

## 15. Primitive Composition Design

Primitive composition is the fundamental mechanism for constructing complex tasks.

- Primitives must be small, focused, independently testable and explicitly versioned.
- Every primitive must expose typed inputs, outputs and failure conditions.
- Primitive contracts must declare observable effects and required capabilities.
- Resource characteristics must be documented where available.
- Prefer pure operations whenever possible.
- Primitive outputs must be suitable for composition through explicit typed references.
- Composition must preserve type safety, determinism and capability restrictions.
- Prefer compositions of existing primitives over redundant specialized primitives.
- Avoid hidden state, implicit dependencies and undocumented side effects.
- Primitive design must remain independent of transport and user interfaces.

## 16. Sub-task Partitioning

Task partitioning is a controlled transformation of a formal task specification into smaller execution phases.

- Partitioning must preserve the semantics of the original task.
- Partitioning decisions must be deterministic and explainable.
- Dependencies between phases must be explicit.
- Intermediate results must be typed and verifiable.
- Ordered checks and observable effects must remain consistent.
- Partitioning must not bypass resource or capability restrictions.
- The initial pagination policy supports a maximum of three execution phases.
- The host must control approval or rejection of pagination proposals.
- Tasks that cannot be safely partitioned must be rejected.
- Partitioning must not introduce implicit natural-language interpretation or neural inference.

## 17. Reproducible Task Operations

Reproducibility is a fundamental property of every supported task operation.

- Primitive behavior must be reproducible under equivalent inputs and execution conditions.
- Primitive versions must be explicit.
- Task compilation and execution must use stable ordering where semantically relevant.
- Relevant environmental dependencies and initial observable state must be explicit.
- Task composition must preserve reproducibility.
- Partitioned execution must preserve the semantic results of the original task.
- Diagnostics must remain reproducible wherever execution conditions permit.
- Execution timing and hardware measurements must be distinguished from semantic results.
- Reproducibility must be validated through automated tests.
- Unsupported reproducibility guarantees must never be silently assumed.

## 18. Failure Exhaustive Context

Failure reporting is a fundamental part of the task execution contract.

- Every recoverable failure must produce a typed, structured and explicit diagnostic.
- Diagnostics must expose stable, machine-readable error codes.
- Identify the failed compilation or execution phase.
- Identify the affected task, operation, instruction and primitive version whenever applicable.
- Explain the failure cause and the violated contract, constraint or resource limit.
- Report expected and actual conditions where available.
- Distinguish specification, compilation, verification, capability, resource and execution failures.
- Report completed, failed and unexecuted operations where relevant.
- Report known observable effects and partial execution state.
- Explicitly distinguish unknown state from confirmed state.
- Report whether retrying or resuming execution is safe when this can be established.
- Preserve relevant underlying error causes.
- Never silently suppress, approximate or replace failures.
- Keep diagnostic generation deterministic, lightweight and resource-bounded.
- Never expose secrets or unauthorized data through diagnostics.
- Diagnostic generation must not compromise resource enforcement or execution safety.

Failure context must be exhaustive with respect to relevant and available information, not unrestricted in size.

Failures must be understandable by both human developers and automated consumers.

## 19. Resource Customization

Compiler and runtime resource policies must be configurable by the host.

- Distinguish host resource setup, contract requirements and effective resource budgets.
- Never allow contracts to expand host-authorized resources.
- Support constrained execution configurations.
- Avoid hardcoded worker counts, allocation budgets and resource thresholds.
- Validate resource requirements before expensive processing whenever possible.
- Enforce resource limits during compilation, execution, delegation and diagnostic generation.
- Account for both task-local and global resource consumption.
- Distinguish logical resource accounting from process-level memory guarantees.
- Explicitly report unsupported or unenforceable resource guarantees.
- Prefer inexpensive and predictable resource accounting mechanisms.

## 20. Deterministic Multicore Execution

Multicore execution must preserve semantic determinism.

- Keep the compiler synchronous and independent of asynchronous runtimes.
- Compile independent contract sections concurrently when justified.
- Verify declared independence before exploiting parallelism.
- Prefer scoped standard library threads for parallel compilation.
- Prefer isolated mutable state and shared immutable data.
- Prefer borrowing over unnecessary shared ownership.
- Use Arc, atomics, channels and locks only where required.
- Collect and merge parallel compilation results deterministically.
- Keep instruction execution sequential within each initial execution instance.
- Allow multiple isolated execution instances to execute concurrently.
- Enforce bounded worker concurrency, admission control and backpressure.
- Coordinate or reject conflicting observable effects.
- Preserve an efficient sequential path for small workloads.
- Introduce parallel execution optimizations only when justified by reproducible benchmarks.

## 21. Embedded Runtime Compatibility

Embedded SIR execution is a first-class architectural requirement.

- The embedded runtime must support no_std.
- The initial embedded configuration may require alloc.
- Keep the SIR representation, verifier and pure primitives compatible with the embedded runtime.
- Prefer core and alloc APIs within the deterministic execution engine.
- Do not require filesystem access, networking, threads or system clocks in the runtime core.
- Delegate host-specific operations through explicit capability-controlled interfaces.
- Keep compilation, transport and concurrent orchestration outside the minimal embedded runtime.
- Keep typed SIR independent of mandatory JSON decoding.
- Support restricted primitive catalogs and configurable resource policies.
- Validate embedded compatibility using actual no_std compilation targets and appropriate tests.
- Do not claim allocation-free execution unless explicitly implemented and verified.

## 22. Minimal Dependency and Abstraction Design

Dependencies and abstractions must justify their computational and maintenance costs.

- Prefer Rust core, alloc and std before introducing external dependencies.
- Use Serde and Serde JSON where typed JSON serialization is required.
- Enable only necessary dependency features.
- Keep serialization dependencies independent of the minimal execution core.
- Prefer standard library threads and synchronization for native concurrency.
- Do not require Tokio in the compiler, runtime core or local CLI.
- Evaluate asynchronous runtimes only for demonstrated requirements.
- Avoid additional concurrency frameworks, including Rayon, unless explicitly justified and approved.
- Prefer std::env::args_os for initial CLI argument parsing.
- Avoid unnecessary error-handling, utility and benchmarking frameworks.
- Do not create custom HTTP or TLS implementations to avoid dependencies.
- Keep remote transport dependencies isolated from the core.
- Avoid unnecessary crate boundaries, abstraction layers and dynamic dispatch.
- Prefer static dispatch where practical without introducing excessive specialization or complexity.
- Evaluate direct and transitive dependency costs.
- New dependencies require explicit approval.
- Measure performance before adding optimization-specific dependencies.

Architectural minimalism must preserve correctness, safety, semantic determinism, portability and multicore capability.

Small by design. Precise by definition.

## 23. Contract, Permissions and Value Access

- Keep Scevra Contract declarative and strictly typed.
- Use check as the single verification construct.
- Prefer immutable shared borrowing and exclusive mutable borrowing.
- Infer mutable slots from inout usage.
- Do not introduce unnecessary Arc, locks or value copies.
- Deny environmental capabilities by default.
- Never allow contracts to grant themselves privileges.
- Never bypass structural or runtime verification for opaque operations.
- Never claim deterministic guarantees for unverified external processes.
- Keep native, WebAssembly and embedded adapters outside the minimal runtime core.
- Expose typed public APIs and resource-bounded graph introspection.
- Keep graph materialization and provenance configurable.
- Preserve stable identities and deterministic graph ordering.
- Prevent unauthorized data exposure through introspection.

## 24. Numeric Safety and Execution Modes

- Follow the normative specification in SPEC.md.
- Preserve numeric precision before target resolution.
- Reject invalid arithmetic and unrepresentable values.
- Preserve equivalent numeric semantics in debug and release builds.
- Never silently resize arrays through inout.
- Keep SEE Lite as the default execution mode.
- Keep SEE Prepared optional and reusable.
- Preserve semantic equivalence between execution modes.
- Enforce host permissions and budgets per execution.
- Keep JSON codecs outside the minimal embedded core.
- Do not require external asynchronous runtimes in SEE.
- Justify alternative codecs and execution optimizations
  through reproducible benchmarks.

## 25. External Runtime Adapter Safety

- Keep external execution language-independent.
- Treat adapter declarations as claims, not proof.
- Authorize adapters through host policy.
- Never expand inherited permissions or resource budgets.
- Apply restrictions transitively to imports and subprocesses.
- Separate protocol messages from script output.
- Bind analysis results to the exact executed artifact.
- Fail closed when checked execution guarantees cannot be enforced.
- Never silently downgrade checked execution to unchecked execution.
- Distinguish effect verification from semantic correctness.
- Preserve host isolation and resource enforcement in both execution modes.
