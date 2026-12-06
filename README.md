# Quosep Shor Shrink Experiments

A reproducible experiment harness for applying QShrink to Shor order finding.

## Implemented instance

The first target is N=15 and a=2, whose multiplicative order is r=4. Two explicit QCI circuits are generated:

- Full representation: four counting qubits and four work qubits. Multiplication by 2 modulo 15 is implemented as a cyclic rotation of the four-bit work word. This is a permutation over all 16 basis states, including 0 and 15.
- Orbit-encoded representation: three counting qubits and two work qubits. The work register encodes only the four-state orbit 1 -> 2 -> 4 -> 8 -> 1. Its controlled cycle is implemented with QCI controlled-X and controlled-SWAP gates. This is exact for the known orbit, but is not a general modular multiplier for arbitrary residues.

The representations use 8 and 5 logical qubits. This is an encoding-level comparison, not a reduction discovered by QShrink. QShrink is run separately on each circuit.

Each baseline also contains a clearly marked two-X identity pair on one work qubit after inverse QFT. QShrink can remove the pair as a range while preserving the complete statevector; neither X can be removed individually. This seeded identity pair is a test target, not part of the canonical Shor algorithm.

## Oracle contract

QShrink is failure-preserving. The experiment adapter maps the desired preservation property to its FAIL outcome:

- FAIL: the complete statevector matches the baseline up to global phase. This prevents a candidate from reproducing only the counting marginal after deleting the modular exponentiation.
- PASS: any output-bin probability differs beyond tolerance.
- INCONCLUSIVE: simulation or candidate evaluation cannot be completed.

The full representation expects probability 1/4 at outcomes 0, 4, 8, and 12. The orbit-encoded representation expects probability 1/4 at outcomes 0, 2, 4, and 6. All other bins must be zero. QSim's exact state-vector runner is used, and the final QShrink result is independently checked again.

## Resource metrics

The executable reports declared and active qubits, QCI operation and gate counts, controlled-gate count, logical two-qubit operation count, dependency depth, and gate distribution.

Run:

    cargo run --release
    cargo test

## Reduction strategy

- Full representation: ordinary QShrink operation deletion and unused-qubit removal.
- Orbit-encoded representation: output-directed causal-cone proposal for the counting register, followed by ordinary QShrink operators.
- QProof rewrites are disabled because the current formalized rewrite context does not cover the controlled-SWAP and parameterized phase operations used here.

A completed QShrink result is 1-minimal only relative to the enabled operators and this exact probability-distribution oracle. It is not a globally minimum Shor circuit.

## Limitations

- This is a small order-finding experiment for a known N=15, a=2 instance, not a scalable factoring implementation.
- The orbit encoding assumes the orbit is known. Its smaller qubit count must not be presented as a general reduction for arbitrary modular exponentiation.
- The baseline is separately checked against the expected phase-estimation counting-register distribution. Candidate reduction uses the stronger complete-statevector comparison. Classical continued-fractions post-processing and factor extraction are not yet implemented.
- Controlled-SWAP is counted as one logical QCI operation; no hardware-native decomposition or fault-tolerance cost is inferred.
- Depth is a conservative wire-dependency estimate, not a calibrated hardware schedule.
- The observable contract preserves the counting-register distribution, not every detail of the unobserved work-register state.

QCI, QSim, and QShrink are pinned to immutable Git revisions in Cargo.toml.
