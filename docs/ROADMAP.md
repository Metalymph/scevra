# Scevra Roadmap

## Direction

Scevra aims to become a lightweight, deterministic and verifiable execution infrastructure for formally specified tasks.

The project prioritizes correctness, computational efficiency and architectural simplicity over feature count.

Milestones are completed when their acceptance criteria are satisfied, not according to fixed deadlines.

The public release objective is 2027.

## Milestone 0 — Project Bootstrap

Status: Completed.

Deliverables:

- [x] Rust workspace.
- [x] Stable Rust toolchain configuration.
- [x] Development command orchestration.
- [x] AGPL-3.0-only licensing.
- [x] Project README and branding direction.
- [x] Architecture document.
- [x] Project roadmap.
- [x] Engineering guidelines.
- [x] Agent instructions.
- [x] Benchmark methodology.
- [x] Continuous integration.
- [x] Public Git repository.

Acceptance criteria:

- The workspace builds successfully.
- All development checks pass.
- Architectural boundaries and engineering principles are documented.
- Continuous integration validates the workspace.
- The public repository accurately represents the current development status.

## Milestone A — Specification & Foundation

Status: In progress.

Deliverables:

- Formal Scevra Contract JSON v0.
- Strongly typed Specification Tree.
- Strict JSON deserialization.
- Initial value types: Bool, String, Int, UInt, Float and homogeneous fixed-length arrays.
- Literal values and explicit value references.
- Structural validation.
- Valid and invalid specification fixtures.
- Specification inspection example.
- Explicit contract structure designed to support dependency analysis and future independent compilation sections.
- Unified check construct.
- Typed literal, ref and inout argument representations.
- Public typed and Serde-compatible Specification Tree API.
- Strict rejection of unsupported features.
- Normative Scevra Contract v0 in SPEC.md.
- Lossless numeric literal representation.
- Typed homogeneous arrays and length validation.
- Explicit document format identification.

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
- Mutable slot inference.
- Shared and exclusive access verification.
- RAW, WAR and WAW dependency analysis.
- Capability requirement analysis.
- SIR target compatibility metadata.
- Public Contract Graph and SIR Graph introspection APIs.
- Target-aware numeric type resolution.
- Concrete signed, unsigned and floating-point SIR types.
- Numeric range and precision validation.
- Fixed-length array and exclusive access verification.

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
- Shared and exclusive runtime slot access.
- Allocation reuse where possible.
- Independent access and capability verification.
- Host-controlled permission enforcement.
- Public typed execution result API.
- Resource-bounded Result Graph and execution provenance.
- SEE Lite as the default execution engine.
- Checked signed, unsigned and floating-point arithmetic.
- Typed array access and in-place mutation primitives.
- Typed SOUT success and failure representations.
- JSON-independent no_std + alloc execution core.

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
- Granular environmental permission policies.
- Explicitly authorized opaque exec primitive.
- Bounded external process output and failure reporting.
- Host isolation and permission enforcement for external processes.
- CLI inspection and selective graph queries.
- Optional SEE Prepared execution mode.
- Reusable immutable execution plans.
- CLI --prepared selection.
- Contract, SIR and SOUT file naming conventions.
- Reference Serde JSON codec integration.
- Lite and Prepared semantic-equivalence tests.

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
- Per-client permission and resource policies.
- Remote execution isolation.
- Deny-by-default external process execution.
- Remote introspection API.
- SIR JSON requests and SOUT JSON responses.
- Host-controlled SEE execution mode selection.
- Resource-bounded prepared plan reuse.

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
- Parallelization analysis based on dependencies, access modes and effects.
- Contract-controlled parallelism disabling.
- Conservative scheduling barriers for opaque operations.
- Resource analysis and pagination graph introspection.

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

## Milestone H — Runtime Portability

Status: Planned.

Deliverables:

- Native and WebAssembly runtime dispatch.
- Portable SIR compatibility metadata.
- Browser-compatible WebAssembly runtime.
- WASI-compatible runtime.
- Target-specific host capability adapters.
- Cross-target semantic equivalence tests.
- WebAssembly introspection APIs.
- JSON-free embedded execution through typed Rust APIs.
- Target numeric profile compatibility checks.

Acceptance criteria:

- Runtime implementations share the same deterministic execution core.
- Portable SIR executes across compatible targets.
- Target compatibility metadata is independently verified.
- Unsupported capabilities are explicitly rejected.
- Native, WebAssembly and embedded execution preserve equivalent semantic behavior under equivalent supported conditions.
- WebAssembly dependencies remain outside the minimal runtime core.

## Milestone I — Distribution & Ecosystem

Status: Planned.

Deliverables:

- GitHub Releases.
- Cargo and crates.io distribution.
- Homebrew distribution.
- APT distribution.
- Pacman and AUR distribution.
- WinGet distribution.
- GitHub CLI extension.
- GitHub Actions integration.
- MCP server integration.
- WebAssembly package and browser SDK.
- Rust library embedding documentation.

Acceptance criteria:

- Distribution packages use reproducible release artifacts.
- Integrations preserve compiler and runtime verification.
- MCP and remote interfaces enforce host-controlled permissions.
- Optional integrations do not introduce mandatory dependencies into the core.
- Documentation accurately describes implemented capabilities and limitations.

Milestones H and I may progress independently after their core dependencies are stable.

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

## Milestone J — Checked External Execution & Runtime Adapters

Status: Planned.

Deliverables:

- Scevra External Runtime Contract (SERC).
- Host-authorized runtime adapter registry.
- Checked and unchecked exec modes.
- Versioned JSON subprocess protocol.
- Effect analysis and capability propagation.
- Shared resource accounting and cancellation.
- Typed inputs, outputs and structured diagnostics.
- Runtime adapter conformance test suite.
- Tempra Ergal reference adapter.

Acceptance criteria:

- Checked execution never falls back to unchecked execution.
- Adapters cannot expand host-granted permissions.
- Executed artifacts match analyzed artifacts.
- Runtime failures preserve known and unknown effect states.
- Scevra remains independent of specific scripting languages.

Unchecked exec remains a Milestone D deliverable.

---
