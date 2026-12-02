# Scevra Benchmark Methodology

## 1. Purpose

Performance and resource efficiency are fundamental engineering requirements of Scevra.

Benchmarks must establish measurable, reproducible evidence of computational efficiency without compromising correctness, safety or semantic determinism.

Performance targets are not measured results or contractual guarantees.

## 2. Reference Hardware

The primary reference development machine is:

- Apple MacBook Pro.
- Apple M3 Pro processor.
- 18 GB unified memory.
- macOS.
- Native ARM64 execution.

Additional hardware and operating systems may be introduced as the project evolves.

Scevra must not depend on Apple-specific hardware features.

## 3. Initial Performance Targets

For small, representative tasks with bounded inputs:

| Metric | Initial target |
|---|---|
| Peak resident memory | At most 32 MiB |
| Cold startup latency | At most 50 ms |
| Simple primitive execution | Sub-millisecond where practical |
| Small end-to-end tasks | Millisecond-scale execution |
| GPU requirement | None |
| Model weights | None |
| Neural inference | None |
| Mandatory background processes | None |

These are preliminary engineering objectives.

External tool execution and large input or output allocations must be reported separately where applicable.

## 4. Measurement Dimensions

Benchmarks should measure relevant dimensions independently:

- Cold process startup latency.
- Specification parsing time.
- Semantic verification time.
- SIR compilation time.
- SIR verification time.
- Primitive execution time.
- Runtime dispatch overhead.
- End-to-end task latency.
- Peak resident memory.
- CPU execution time.
- Throughput.
- Input and output sizes.
- Diagnostic generation overhead.
- Binary size.

Energy consumption and thermal behavior may be evaluated when reliable measurement methods are available.

## 5. Benchmark Categories

### Primitive Benchmarks

Measure individual native primitives without compiler or runtime overhead.

### Compilation Benchmarks

Measure specification parsing, verification, analysis and SIR generation.

### Runtime Benchmarks

Measure execution of previously compiled and validated SIR.

### End-to-end Benchmarks

Measure the complete pipeline from task specification to verified result.

### Composition Benchmarks

Measure sequences of typed, dependent primitive operations.

### Resource Limit Benchmarks

Measure resource enforcement overhead and behavior under controlled resource exhaustion.

### Partitioning Benchmarks

Measure future task analysis, pagination, intermediate result handling and partitioned execution.

### Failure Benchmarks

Measure structured failure reporting, diagnostic completeness and diagnostic resource consumption.

## 6. Initial Workloads

The initial workload catalog will include:

- Literal text replacement.
- Text equality and containment.
- Text concatenation.
- Checked integer addition.
- Integer equality.
- Composed text and integer operations.
- Invalid specifications.
- Invalid executable SIR.
- Primitive failure conditions.
- Resource exhaustion scenarios.

Workloads must define exact inputs, expected outputs and relevant resource constraints.

Representative filesystem tasks will be introduced when scoped filesystem capabilities become available.

## 7. Reproducibility

Every published benchmark must record:

- Hardware and processor architecture.
- Operating system and version.
- Rust compiler version.
- Scevra version and Git commit.
- Build profile and relevant compiler options.
- Primitive versions.
- Exact workload definition.
- Input and output sizes.
- Resource policies.
- Number of measured iterations.
- Warm-up procedure where applicable.
- Measurement tools and commands.
- Relevant environmental conditions.

Benchmark inputs and scripts should be publicly available.

## 8. Measurement Rules

- Use optimized release builds.
- Distinguish cold startup from warmed execution.
- Exclude compilation of Scevra itself from runtime measurements.
- Measure multiple iterations.
- Report median and relevant percentile values when sufficient samples are available.
- Report peak memory independently from average memory.
- Distinguish wall-clock time from CPU time.
- Avoid unrelated background workloads during controlled measurements.
- Report measurement limitations and uncertainty.
- Separate controlled benchmarks from interactive development observations.

Do not introduce arbitrary latency thresholds into the standard correctness test suite.

## 9. Comparison With Agentic Systems

Comparisons with neural and agentic systems must be transparent and workload-specific.

Distinguish:

- Natural-language task interpretation.
- Formal task specification authoring.
- Task compilation.
- Task execution.
- Result verification.
- External tool execution.
- Model loading and inference.
- Persistent process overhead.

Do not compare primitive execution alone against an entire agentic workflow without explicitly identifying the difference in scope.

Only compare equivalent outcomes and clearly document differences in supported capabilities.

Scevra does not claim to replace unrestricted natural-language reasoning.

## 10. Resource Limits

Benchmarks must evaluate both normal execution and controlled resource exhaustion.

Resource enforcement must remain effective during composition, partitioning and failure reporting.

Benchmarking must not bypass host-defined capabilities or resource policies.

## 11. Correctness Before Performance

A benchmark result is valid only when the expected semantic result has been verified.

Incorrect or incomplete execution must not be reported as a successful performance result.

Optimization must preserve primitive contracts, semantic determinism and observable effects.

## 12. Publication

Published results must clearly distinguish:

- Engineering targets.
- Experimental observations.
- Reproducible benchmark measurements.
- Confirmed performance regressions.
- Known limitations.

Benchmark claims must be supported by accessible workload definitions and measurement procedures.

Unmeasured results must never be presented as established facts.

Small by design. Precise by definition.

## Deterministic Task Execution Baselines

Compare equivalent task outcomes across:

- Local neural execution.
- Remote neural execution.
- Conventional deterministic scripts.
- Scevra Contract compilation and SIR execution.

Measure:

- Task completion rate.
- First-pass success rate.
- Constraint compliance rate.
- Operation omission rate.
- Unintended modification rate.
- False success rate.
- Retry and iteration count.
- Human intervention count.
- Peak resident memory.
- CPU time.
- End-to-end latency.
- Token consumption, where applicable.
- Energy consumption, where measurable.

Separate task specification authoring, compilation,
execution and verification costs.

Use identical initial inputs, acceptance criteria and
observable output requirements.

Verify actual results independently of executor reports.

Record hardware, software versions, execution policies,
timeouts and resource limits.

### Document Transformation Workload

Include reproducible Markdown transformation tasks covering:

- Single-file and multi-file modifications.
- Section insertion and replacement.
- Preservation of unrelated content.
- Duplicate prevention.
- Idempotent execution.
- Explicit invariant verification.

Informal observations are not validated benchmark results.
Publish comparisons only after controlled, reproducible tests.

## SEE Execution Modes and Serialization

Compare SEE Lite and SEE Prepared using equivalent
SIR, primitive versions, inputs and target profiles.

Measure:

- Cold startup latency.
- SIR verification latency.
- Execution preparation time.
- Single execution latency.
- Repeated execution throughput.
- Peak resident memory.
- Scratch memory consumption.
- Binary size.
- Prepared plan memory consumption.
- Semantic equivalence.

Measure JSON processing independently:

- Contract parsing latency.
- SIR deserialization latency.
- SOUT serialization latency.
- Codec allocation overhead.
- Numeric round-trip accuracy.
- Codec semantic equivalence.

Compare JSON-enabled and JSON-free embedded builds.

Record numeric profiles, compiler versions, target
architectures, enabled features and resource policies.

Alternative codecs must preserve identical validation
and numeric semantics.

Do not claim performance improvements without
reproducible measurements.
