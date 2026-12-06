# Quosep Shor Shrink Experiments

A reproducible research harness for measuring whether QShrink can reduce the
resource footprint of small, explicitly specified Shor order-finding circuits.

This repository is an experiment driver, not a new simulator or optimizer:
- QCI owns the circuit representation.
- QSim provides the reference state-vector execution used by small-instance
  equivalence checks.
- QShrink proposes and validates reductions through a caller-owned
  `FailureOracle`.
- QProof-backed rewrites remain opt-in and are reported separately from
  oracle-preserving deletions.

## Research question

Can QShrink reduce either (a) the number of logical qubits or (b) the number
of QCI operations in a Shor order-finding circuit while preserving its
observable order-finding result?

These are separate metrics. Removing an unused qubit does not necessarily
reduce gate count, and deleting gates does not necessarily reduce qubit count.
Every reported candidate must be checked against the same observable contract.

## First instance

The initial target is the pedagogical order-finding instance (N=15, a=2),
whose multiplicative order is (r=4). This is deliberately a small,
classically checkable circuit instance, not a claim about practical factoring
or a scalable implementation.

The experiment must distinguish:
1. the mathematical order-finding specification;
2. the concrete QCI gate circuit (including reversible modular arithmetic);
3. the measured output distribution;
4. the QShrink reduction trace and its oracle verdicts.

An abstract modular-exponentiation box is not counted as a gate-level
implementation. Resource numbers are only meaningful after modular
multiplication has been decomposed into QCI-supported gates.

## Correctness contract

The baseline circuit is evaluated first. The oracle defines FAIL as
"the candidate preserves the baseline's designated order-finding observable
within the configured numerical tolerance." PASS means the observable changed.
Execution errors, unsupported operations, and numerical ambiguity are
INCONCLUSIVE, never FAIL.

For deterministic state-vector checks, compare the probability marginal of
the designated counting register rather than raw state-vector amplitudes:
global phase and unobserved work-register details are not part of the output
contract. A later sampled-measurement experiment should use a fixed seed set
and an explicitly stated statistical acceptance policy.

The oracle must also reject candidates that no longer satisfy the structural
requirements of the experiment (register mapping, output register, or
required work-state preparation). A successful QShrink result is only
1-minimal relative to enabled operators and this oracle; it is not a globally
minimum Shor circuit.

## Metrics

Every run should record:
- logical qubits before/after;
- total QCI operations and gate operations before/after;
- gate histogram and two-qubit / controlled-gate counts;
- depth and critical path (computed by QReport when integrated);
- oracle calls, accepted/rejected/inconclusive candidates;
- QShrink status, termination reason, enabled operators and proof context;
- baseline/final circuit fingerprints and exact component revisions.

Report absolute and percentage deltas separately. Never infer physical hardware
cost directly from logical qubit or gate counts.

## Reduction phases

1. Establish a gate-level baseline and verify its ideal output distribution.
2. Run ordinary QShrink (operation deletion and unused-qubit removal).
3. Run output-directed causal-cone reduction with an explicitly declared
   counting-register output contract.
4. Run opt-in QProof rewrites as a separate experiment arm.
5. Compare all arms against the same baseline oracle and report only verified
   results.

The QProof rewrite context currently excludes parameterized rotations,
measurement, reset, barriers, CZ/SWAP, and classical bits. A conventional
Shor circuit contains controlled phase rotations and modular arithmetic, so
proof-rewrite coverage is expected to be limited until the relevant formal
semantics are added. Do not silently treat unavailable proof context as
verified.

## Current implementation status

This repository is initialized with the experiment contract and pinned
component dependencies. The gate-level Shor circuit generator, executable
oracle, and measured baseline/reduction results are not yet implemented.
Consequently, there are no resource-reduction numbers to report yet.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

See the platform-level QShrink contract:
https://github.com/quosep/docs/blob/main/specifications/qshrink.md
