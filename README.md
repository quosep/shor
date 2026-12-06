# Quosep Shor Shrink Experiments

A reproducible experiment harness for applying QShrink to Shor order finding.

## Implemented instance

The first target is N=15 and a=2, whose multiplicative order is r=4. Two explicit QCI circuits are generated:

- Full representation: four counting qubits and four work qubits. Multiplication by 2 modulo 15 is implemented as a cyclic rotation of the four-bit work word. This is a permutation over all 16 basis states, including 0 and 15.
- Orbit-encoded representation: three counting qubits and two work qubits. The work register encodes only the four-state orbit 1 -> 2 -> 4 -> 8 -> 1. Its controlled cycle is implemented with QCI controlled-X and controlled-SWAP gates. This is exact for the known orbit, but is not a general modular multiplier for arbitrary residues.

The representations use 8 and 5 logical qubits. This is an encoding-level comparison, not a reduction discovered by QShrink. QShrink is run separately on each circuit with `proof_rewrites` enabled. The unitary-only circuit context is eligible for QProof's arbitrary-context theorems; the experiment reports the proof-context status and pinned catalog provenance.

Each baseline also contains a clearly marked two-X identity pair on one work qubit after inverse QFT. Neither X can be removed individually without changing the statevector. With proof rewrites enabled, QProof's `pauli.x.involution` theorem cancels the pair to an identity operation, which QShrink then removes under the failure oracle. This seeded identity pair is a test target, not part of the canonical Shor algorithm.

## Oracle contract

QShrink is failure-preserving. The experiment adapter maps the desired preservation property to its FAIL outcome:

- FAIL: the complete statevector matches the baseline up to global phase. This prevents a candidate from reproducing only the counting marginal after deleting the modular exponentiation.
- PASS: the candidate statevector differs from the baseline beyond tolerance.
- INCONCLUSIVE: simulation or candidate evaluation cannot be completed.

The full representation expects probability 1/4 at outcomes 0, 4, 8, and 12. The orbit-encoded representation expects probability 1/4 at outcomes 0, 2, 4, and 6. All other bins must be zero. QSim's exact state-vector runner is used, and the final QShrink result is independently checked again.

## Resource metrics

The executable reports declared and active qubits, QCI operation and gate counts, controlled-gate count, logical two-qubit operation count, dependency depth, and gate distribution.

Run:

    cargo run --release
    cargo test

## Reduction strategy

- Full representation: QShrink operation deletion, unused-qubit removal, and opt-in QProof-backed rewrites.
- Orbit-encoded representation: output-directed causal-cone proposal for the counting register, followed by the same QShrink operators.
- QProof rewrites are enabled. The circuits contain only unitary QCI gate operations, so the arbitrary before/after context theorems apply even with controlled-SWAP and parameterized Rz gates elsewhere in the circuit. The current local rule set can formally cancel the seeded adjacent X/X pair; it does not yet simplify parameterized Rz rotations or discover adjacent controlled-SWAP pairs in these Shor circuits.

A completed QShrink result is 1-minimal only relative to the enabled operators and this exact full-statevector oracle. Proof-backed candidates are still accepted only when the oracle returns FAIL. It is not a globally minimum Shor circuit.

## Limitations

- This is a small order-finding experiment for a known N=15, a=2 instance, not a scalable factoring implementation.
- The orbit encoding assumes the orbit is known. Its smaller qubit count must not be presented as a general reduction for arbitrary modular exponentiation.
- The baseline is separately checked against the expected phase-estimation counting-register distribution. Candidate reduction uses the stronger complete-statevector comparison. Classical continued-fractions post-processing and factor extraction are not yet implemented.
- Controlled-SWAP is counted as one logical QCI operation; no hardware-native decomposition or fault-tolerance cost is inferred.
- Depth is a conservative wire-dependency estimate, not a calibrated hardware schedule.
- Full-state preservation is checked only for the one prepared input state; it does not establish unitary equivalence for every possible input.

QCI, QSim, and QShrink are pinned to immutable Git revisions in Cargo.toml. QShrink's proof rewrite family consumes the shared QProof catalog at source revision `5cd86f3e3318fb7773fdac051e06f915060c7d61`.

## Latest proof-aware measured run

[CI run #36](https://github.com/quosep/shor-shrink/actions/runs/47614790359) completed formatting, Clippy, all six tests, and the release experiment successfully. Both circuits reached QShrink status `OneMinimal` with termination `Completed`, and the final full-statevector checks preserved probability 1.0. Both reported proof context `Verified` and the pinned QProof catalog source revision.

| Representation | Before | After QShrink | Gate reduction |
|---|---:|---:|---:|
| Full 4+4 | 8 qubits, 34 gates, 17 two-qubit ops, depth 18 | 8 qubits, 18 gates, 8 two-qubit ops, depth 10 | 16 gates (47.1%) |
| Orbit 3+2 | 5 qubits, 21 gates, 10 two-qubit ops, depth 12 | 5 qubits, 15 gates, 8 two-qubit ops, depth 10 | 6 gates (28.6%) |

Controlled-gate counts changed from 15 to 6 in the full circuit and from 9 to 7 in the orbit-encoded circuit. QShrink made 228 oracle calls for the full representation and 86 for the orbit-encoded representation.

The full representation accepted a formal `pauli.x.involution` proof rewrite for the adjacent X/X identity pair, then removed the resulting I operation. This is a reduction that the single-operation deletion operator cannot discover by itself. The orbit-encoded run accepted the causal-cone reduction; its seeded work-register X/X tail was already outside the selected counting-register cone, so no separate proof rewrite was needed there.

Important distinction: QShrink reduced gate operations but did not reduce qubit count within either representation. The 8-to-5 qubit reduction comes from the separately designed orbit encoding, which is specific to the known N=15, a=2 orbit. It is not a general-purpose Shor circuit transformation.

The oracle compares the entire final statevector against the baseline up to global phase. Deleting all operations (and thereby discarding modular exponentiation) is rejected. This experiment still checks only one prepared input state; it does not establish unitary equivalence for every possible input.
