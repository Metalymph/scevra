# Scevra

**Deterministic Task Compiler**

*Small by design. Precise by definition.*

## Overview

Scevra is an experimental, lightweight task compiler and runtime designed to transform explicit task specifications into deterministic, resource-bounded and verifiable computations.

It aims to provide an efficient execution infrastructure for tasks that can be formally specified, composed and validated without neural inference.

## Design Principles

- **Explicit:** Every operation, dependency and constraint must be clearly defined.
- **Deterministic:** Equivalent inputs and execution conditions must produce equivalent results.
- **Lightweight:** Minimize memory usage, computational overhead and dependencies.
- **CPU-first:** No GPU, model weights or neural inference required.
- **Resource-bounded:** Execution must respect explicit resource constraints.
- **Verifiable:** Task specifications, intermediate representations and execution results must support validation.
- **Composable:** Build complex computations from small, well-defined primitives.
- **Embeddable:** Keep the compiler and runtime independent of transport and user interfaces.

## Architecture

The planned execution pipeline is:

```text
Task Specification (JSON)
          |
          v
Specification Tree
          |
          v
Compiler & Verifier
          |
          v
SIR (Scevra Intermediate Representation) (JSON)
          |
          v
Runtime & Primitives
          |
          v
Task Result (JSON)
```

Scevra is implemented in Rust.

The planned execution pipeline is:

    task.json
        -> Scevra Compiler
        -> task.sir.json
        -> Scevra Execution Engine
        -> task.sout.json

SEE Lite is the default execution mode.

SEE Prepared is an optional reusable execution mode.

The shared execution core targets native, WebAssembly
and embedded environments using Rust no_std + alloc.

JSON remains the official interchange format, while
embedded applications may use typed Rust APIs directly.

See [SPEC.md](docs/SPEC.md) for the formal specification.

## Planned Execution Profiles

- **Embedded:** no_std + alloc SIR runtime for constrained environments.
- **Native:** direct local execution with minimal overhead.
- **Concurrent:** bounded multicore execution through isolated runtime instances.
- **Remote:** optional transport and execution service.
- **WebAssembly:** portable SIR execution in browser and WASI environments.

The compiler and runtime will expose host-configurable resource policies.

All profiles aim to preserve equivalent semantic behavior.

## Planned Core API

Typed Rust and Serde-compatible structures, Contract and SIR graphs,
execution result graphs and resource-bounded introspection.

Environmental capabilities are denied by default.
External programs require explicit host authorization.

## Planned Ecosystem

- MCP integration.
- GitHub CLI extension and GitHub Actions.
- Homebrew, APT, Pacman/AUR and WinGet.
- Cargo and crates.io.
- WebAssembly packages and browser SDK.
- Rust library embedding.

## Project Status

Scevra is currently in its initial development phase.

The compiler, runtime, primitive catalog, resource analysis and task pagination are planned features.

No production-readiness or performance guarantees are currently claimed.

## Development

Requirements:

- Stable Rust
- Just

Run the development checks:

```sh
just ci
```

## License

Scevra is licensed under the GNU Affero General Public License v3.0 only (AGPL-3.0-only).

See [LICENSE](LICENSE) for details.

---
