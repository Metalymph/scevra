# Scevra Roadmap

## Direction

Scevra aims to become a lightweight, deterministic and verifiable execution infrastructure for formally specified tasks.

The project prioritizes correctness, computational efficiency and architectural simplicity over feature count.

Milestones are completed when their acceptance criteria are satisfied, not according to fixed deadlines.

The public release objective is 2027.

## Milestone 0 — Project Bootstrap

Status: In progress.

Deliverables:

- [x] Rust workspace.
- [x] Stable Rust toolchain configuration.
- [x] Development command orchestration.
- [x] AGPL-3.0-only licensing.
- [x] Project README and branding direction.
- [x] Architecture document.
- [ ] Project roadmap.
- [ ] Engineering guidelines.
- [ ] Agent instructions.
- [ ] Benchmark methodology.
- [ ] Continuous integration.
- [ ] Public Git repository.

Acceptance criteria:

- The workspace builds successfully.
- All development checks pass.
- Architectural boundaries and engineering principles are documented.
- Continuous integration validates the workspace.
- The public repository accurately represents the current development status.

## Milestone A — Specification & Foundation

Status: Planned.

Deliverables:

- Formal JSON specification v0.
- Strongly typed Specification Tree.
- Strict JSON deserialization.
- Initial value types: String, Bool and U64.
- Literal values and explicit value references.
- Structural validation.
- Valid and invalid specification fixtures.
- Specification inspection example.
- Explicit contract structure designed to support dependency analysis and future independent compilation sections.

Acceptance criteria:

- Valid specifications deserialize successfully.
- Invalid structures and unknown fields are rejected.
- Unsupported features are explicitly rejected.
- Serialization and deserialization are tested.
- No compiler or runtime implementation is required.
- The specification representation must not prevent deterministic dependency analysis or future task partitioning.

SIR (Scevra Intermediate Representation) is the typed, versioned intermediate representation used by the compiler, separate from JSON serialization.

## Milestone B — Deterministic Compiler & SIR

Status: Planned.

Deliverables:

- Host-configurable compiler Resource Setup.
- Initial enforceable compilation resource limits.
- Typed SIR representation compatible with no_std + alloc.
- Separation of typed SIR from JSON serialization.
- Versioned primitive contract representation.
- Semantic specification verification.
- Input and reference resolution.
- Primitive signature validation.
- Direct Specification Tree to SIR lowering.
- Independent SIR verification.
- JSON SIR serialization.

Acceptance criteria:

- Equivalent specifications produce equivalent SIR.
- Invalid references and type mismatches are rejected.
- Unknown primitive identifiers are rejected.
- Malformed SIR is independently rejected.
- Compilation does not execute task operations.
- The compiler remains synchronous and independent of asynchronous runtimes.
- Small contracts compile without creating worker threads.
- Supported compiler resource limits are explicitly enforced.
- The typed SIR representation supports no_std + alloc compilation.
- SIR validation does not require the compiler.

## Milestone C — Minimal Runtime & Primitives

Status: Planned.

Deliverables:

- Embedded-compatible no_std + alloc execution engine.
- Host-configurable runtime Resource Setup.
- Restricted primitive catalogs.
- Independent native primitive crate.
- Synchronous execution engine.
- Typed value slots.
- CALL, ASSERT and EMIT instructions.
- Structured execution results and failures.
- Initial pure primitive catalog:
  - text.replace@1
  - text.contains@1
  - text.equals@1
  - text.concat@1
  - int.add@1
  - int.eq@1
- Initial resource enforcement mechanisms.
- End-to-end execution tests.
- Initial performance measurements.
- Initial embedded compilation target checks.

Acceptance criteria:

- Every primitive has an explicit, documented contract.
- Primitive edge cases are independently tested.
- Integer overflow and invalid arguments produce structured failures.
- Invalid IR cannot bypass runtime validation.
- Equivalent inputs and execution conditions produce equivalent semantic results.
- At least one representative T0 task executes end to end.
- No GPU, neural inference or asynchronous runtime is required.
- The minimal runtime compiles for a selected no_std target.
- The SIR runtime does not require the compiler, JSON decoder, filesystem, networking, threads or asynchronous runtime.
- Pure primitives support the embedded execution configuration.
- Runtime resource limits are explicitly configurable and enforceable.
- Native and embedded configurations preserve equivalent semantic behavior.

## Milestone D — CLI & Real-world Tasks

Status: Planned.

Deliverables:

- Command-line compiler.
- Command-line task execution.
- Independent SIR execution through scevrai.
- Structured JSON diagnostics.
- Host-controlled capabilities.
- Scoped filesystem primitives.
- Real-world task examples.
- Release binary distribution.
- Bounded concurrent execution of isolated runtime instances.
- Standard library worker threads and bounded task queues.
- Host-controlled system operation delegation.
- Global resource accounting.
- Minimal standard library CLI argument parsing.

Acceptance criteria:

- Task specifications can be compiled and executed from the terminal.
- Precompiled IR can execute independently.
- Filesystem access respects host-defined scopes.
- Unauthorized operations are rejected.
- Representative formalizable T0 and T1 tasks are supported.
- Performance measurements are reproducible.
- Multiple independent tasks can execute concurrently.
- Concurrent execution preserves semantic determinism.
- Mutable execution state remains isolated between instances.
- Task-local and global resource limits are enforced.
- Single-task execution does not initialize unnecessary worker threads.
- The local toolchain does not require Tokio.
- Conflicting observable effects are coordinated or rejected.

## Milestone E — Remote Execution

Status: Planned.

Deliverables:

- HTTPS transport evaluation.
- Remote dependency and resource overhead assessment.
- Optional execution server.
- Versioned request and response protocol.
- Request framing.
- Authentication.
- Host-controlled capabilities and resource policies.
- Connection and request limits.
- Remote compilation and execution.

Acceptance criteria:

- Remote transport dependencies remain isolated from the compiler and deterministic runtime.
- Async runtime dependencies are introduced only when justified.
- HTTP and TLS use established implementations or infrastructure.
- Remote and local execution preserve equivalent semantic behavior.
- Unauthenticated requests are rejected.
- Request sizes and execution resources are bounded.
- Network handling remains independent of the compiler and runtime.
- Local execution does not require the server.

## Milestone F — Static Cost Analysis & Task Pagination

Status: Planned.

Deliverables:

- Independent contract section analysis.
- Bounded parallel compilation using standard library threads.
- Deterministic merging of parallel compilation results.
- Primitive resource characteristics.
- Dependency graph analysis.
- Static execution cost estimation where possible.
- Deterministic partitioning analysis.
- Structured pagination proposals.
- Host-controlled approval or rejection.
- Phase dependency and intermediate result validation.

Acceptance criteria:

- Sequential and parallel compilation produce equivalent SIR and semantic diagnostics.
- Parallel compilation respects compiler resource policies.
- Parallel compilation is justified by reproducible benchmarks.
- Parallel compilation, concurrent task execution and task partitioning remain distinct mechanisms.
- Eligible tasks can be partitioned into two or three execution phases under the initial policy.
- Partitioning preserves task semantics, dependencies, capabilities and overall resource budgets.
- Observable effects remain consistent with the original specification.
- Equivalent analysis inputs produce equivalent pagination proposals.
- Tasks that cannot be safely partitioned within configured limits are rejected.
- Representative formalizable T2 tasks are evaluated.
- No natural-language interpretation or neural inference is introduced.

## Milestone G — Bounded Heuristic Search

Status: Planned.

Deliverables:

- Explicit symbolic search spaces.
- Deterministic candidate ordering.
- Bounded search policies.
- Candidate validation.
- Structured search exhaustion diagnostics.

Acceptance criteria:

- Search operates only over explicitly supported operations.
- Search respects configured resource budgets.
- Equivalent inputs and policies produce equivalent semantic results.
- Candidate solutions are independently verifiable.
- Search exhaustion produces structured failure.
- No neural model is required.

## Long-term Objectives

- Expand the catalog of native, well-defined primitives.
- Support increasingly useful formalizable tasks.
- Minimize memory usage and execution overhead.
- Maintain zero mandatory background processes.
- Establish reproducible public benchmarks.
- Preserve embeddability and architectural simplicity.
- Encourage open-source adoption and community support.

## Scope Control

Features must not be implemented prematurely.

Each milestone must establish a stable and independently verifiable foundation for subsequent work.

Task complexity tiers are external workflow classifications, not formal complexity guarantees.

Scevra must reject unsupported tasks rather than silently approximate their intended behavior.

Small by design. Precise by definition.

---
