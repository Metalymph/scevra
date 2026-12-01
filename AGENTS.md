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

The execution model follows a synchronous, deterministic pipeline:

- Task specifications are parsed into a structured specification tree.
- The compiler transforms specifications into SIR (Scevra Intermediate Representation).
- The verifier validates structural and semantic correctness.
- The runtime executes SIR using typed primitives with explicit resource bounds.
- Results are serialized back to JSON for transport and verification.

All execution respects host-controlled resource limits and preserves deterministic semantics.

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

Constraints:
- Create only `AGENTS.md`.
- Preserve the supplied content exactly.
- Do not modify existing files.
- Do not add dependencies.
- Do not commit or push.
