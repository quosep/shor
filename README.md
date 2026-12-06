# quosep-shor-shrink

A reproducible experiment harness for reducing Shor order-finding circuits with QShrink.

## Implemented instance

The first experiment targets N=15 and a=2, whose multiplicative order is r=4. It builds two explicit QCI circuits:

- Full representation: four counting qubits and four work qubits. The work-register modular multiplication by 2 modulo 15 is a cyclic rotation of the four-bit word. This permutation is correct for all 16 work-register basis states, including 0 and 15.
- Orbit-encoded representation: three counting qubits and two work qubits. The work register encodes only the four-element orbit 1 -> 2 -> 4 -> 8 -> 1. The controlled cycle is implemented using QCI controlled-X and controlled-SWAP operations. This is an exact phase-estimation representation of the known orbit, but it is not a general modular multiplier for arbitrary residues.

The two representations use 8 and 5 logical qubits respectively. This 8-to-5 comparison is an algorithm/representation-level encoding optimization, not a transformation discovered by QShrink. The QShrink reductions are measured independently within each representation.

## Oracle contract

QShrink is a failure-preserving reducer. The experiment adapter therefore maps the desired property to its FAIL outcome:

- FAIL: the exact counting-register probability distribution still matches the order-four phase-estimation distribution.
- PASS: at least one output-bin probability differs beyond tolerance.
- INCONCLUSIVE: simulation or candidate evaluation cannot be completed.

The full representation expects probabilities 1/4 at counting outcomes 0, 4, 8, and 12, and zero elsewhere. The orbit-encoded representation expects probabilities 1/4 at outcomes 0, 2, 4, and 6, and zero elsewhere. QSim's exact state-vector runner is used; no finite-shot sampling is involved. The final QShrink circuit is evaluated independently once more before it is reported.

## Resource metrics

The executable reports declared and active qubits, QCI operation count, gate count, controlled-gate count, two-qubit logical operation count, ASAP dependency depth, and gate distribution. The two-qubit metric counts target and control operands, so controlled one-target gates are included.

Run:

    cargo run --release
    cargo test

## Reduction strategy

- Full representation: ordinary QShrink operation deletion and unused-qubit removal.
- Orbit-encoded representation: output-directed causal-cone reduction followed by the same QShrink operators.
- QProof rewrites are disabled. The current QProof-backed rewrite context does not cover the controlled-SWAP and parameterized phase operations in these circuits.

A completed QShrink result is 1-minimal only relative to the enabled operators and this exact distribution oracle. It is not a globally minimum Shor circuit.

## Important limitations

- This is a small order-finding experiment for a known N=15, a=2 instance, not a scalable factoring implementation.
- The orbit-encoded representation assumes the orbit is known. Its lower qubit count must not be presented as a general-purpose reduction of modular exponentiation.
- The oracle verifies the phase-estimation counting-register distribution. It does not yet run classical continued-fractions post-processing or derive factors.
- Controlled-SWAP is counted as one logical QCI operation. No native gate decomposition or hardware fault-tolerance cost is inferred.
- The reported depth is a conservative wire-dependency estimate, not a calibrated hardware schedule.
- The experiment preserves the counting-register distribution, not necessarily every detail of the unobserved work-register state.

QCI, QSim, and QShrink are pinned to immutable Git revisions in Cargo.toml.
