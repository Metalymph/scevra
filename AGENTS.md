# Scevra Agent Instructions

## Project

Scevra is a lightweight, deterministic task compiler and runtime written in Rust.

License: AGPL-3.0-only.

No neural inference, model weights, GPU requirements or mandatory background processes.

## Authoritative Documentation

- `docs/ARCH.md`: architecture and component boundaries.
- `docs/ROADMAP.md`: milestones and acceptance criteria.
- `docs/GUIDELINES.md`: mandatory engineering guidelines.

Read the relevant sections before implementing changes.

- `docs/SPEC.md`: normative Scevra Contract v0 specification.

## Core Engineering Pillars

1. **Resource Limits:** explicit, measurable and host-controlled computational budgets.
2. **Primitive Composition Design:** small, typed, versioned and composable operations.
3. **Sub-task Partitioning:** deterministic partitioning that preserves semantics, dependencies, capabilities, effects and overall budgets.
4. **Reproducible Task Operations:** equivalent inputs and conditions produce equivalent semantic results.
5. **Failure Exhaustive Context:** typed, structured, bounded and actionable failure diagnostics.

All implementation decisions must preserve these principles.

## Implementation Rules

- Use stable Rust and edition 2024.
- Prefer the standard library and minimal dependencies.
- Keep implementations explicit, simple and strongly typed.
- Document all public APIs and invariants in English.
- Preserve deterministic behavior and stable ordering.
- Treat external specifications and serialized IR as untrusted.
- Keep compiler, runtime and transport independent.
- Keep the runtime synchronous.
- Avoid recoverable panics, hidden state and implicit effects.
- Do not introduce unsafe Rust without explicit approval.
- Do not introduce dependencies without explicit approval.
- Do not implement features outside the assigned task.
- Do not introduce speculative abstractions or premature optimizations.

## Execution Architecture

- Synchronous, resource-configurable compiler.
- Optional bounded parallel compilation using standard library threads.
- Deterministic, sequential execution per runtime instance.
- Bounded multicore execution through isolated instances.
- Embedded runtime compatibility with no_std + alloc.
- Host-configurable compiler and runtime Resource Setup.
- Explicit host-controlled system operation delegation.
- Independent SIR verification before execution.
- No mandatory Tokio, Rayon or asynchronous runtime.
- Prefer core, alloc and std before external dependencies.
- Use Serde and Serde JSON where required.
- Prefer standard library CLI argument parsing.
- Preserve separation between typed SIR, serialization, execution and transport.
- Scevra Contract is declarative and strictly typed.
- No user-defined functions, explicit loops or explicit branching in contracts.
- Use check as the unified verification construct.
- Support literal, ref and inout access modes.
- Infer mutable slots and verify exclusive access.
- Deny environmental capabilities by default.
- External execution requires explicit host authorization.
- Preserve portable SIR and shared native, Wasm and embedded runtime semantics.
- Expose typed and documented public core APIs.
- Keep graph introspection selective and resource-bounded.

- Preserve target-aware numeric types and checked arithmetic.
- Preserve homogeneous fixed-length array semantics.
- Use SEE Lite as the default execution mode.
- Keep SEE Prepared optional.
- Preserve semantic equivalence between execution modes.
- Keep the SEE core independent of Serde and JSON codecs.
- Preserve no_std + alloc compatibility.
- Do not introduce external asynchronous runtimes into SEE.
- Use Contract, SIR and SOUT document conventions.

## Task Execution Rules

- Follow the explicit task requirements.
- Modify only files necessary for the assigned task.
- Preserve unrelated behavior.
- Do not make unrequested architectural decisions.
- Report ambiguous requirements or blockers instead of guessing.
- Do not weaken tests or validation to make checks pass.
- Do not commit, push or publish unless explicitly requested.
- Stop when the assigned task is complete.

## Verification

For implementation tasks, run:

    just ci

Add focused tests for new behavior and failure conditions.

Never report successful verification unless the required checks were executed successfully.

## Completion Report

Report concisely:

- Modified files.
- Implemented behavior.
- Verification commands and results.
- Remaining failures, blockers or deviations.

Small by design. Precise by definition.

---
