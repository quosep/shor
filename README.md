# Quosep Shor Order-Finding Optimization Experiments

A reproducible experiment harness that applies generic, proof-gated QOpt rewrites and QShrink reductions to small Shor order-finding circuits. The experiment contains no Shor-specific QOpt or QProof rewrite rules.

## Implemented instances

The first target is N=15 and a=2, whose multiplicative order is r=4. Two explicit QCI circuits are generated:

- **Full representation:** four counting qubits and four work qubits. Multiplication by 2 modulo 15 is implemented as a cyclic rotation of the four-bit work word. This is a permutation over all 16 basis states, including 0 and 15.
- **Orbit-encoded representation:** three counting qubits and two work qubits. The work register encodes only the four-state orbit 1 -> 2 -> 4 -> 8 -> 1. Its controlled cycle is implemented with QCI controlled-X and controlled-SWAP gates. This is exact for the known orbit, but is not a general modular multiplier for arbitrary residues.

The representations use 8 and 5 logical qubits. This is an encoding-level comparison, not a qubit reduction discovered by QOpt or QShrink.

Each baseline contains a clearly marked adjacent X/X identity pair on one work qubit after inverse QFT. It is a seeded optimization target, not part of the canonical Shor algorithm.

## Optimization pipeline

The executable runs four paths for both representations:

1. **QShrink only** — the existing deletion, optional proof-rewrite, and (for the orbit encoding) causal-cone operators.
2. **QOpt only** — the generic QCI equality-saturation adapter using the pinned QProof catalog and gate-count cost.
3. **QOpt -> QShrink** — QOpt's extracted circuit is passed to the same QShrink configuration.
4. **Statevector validation** — QSim compares each QOpt result with the corresponding baseline statevector up to global phase.

QProof's arbitrary-context identity theorems are independent of Shor. QOpt and QShrink bridge them to QCI only for validated unitary-only circuits (gate operations, no measurement/reset/barrier/classical bits/feature declarations). The QOpt pass finds one applicable rule in each Shor circuit: `pauli.x.involution`, replacing the adjacent X/X pair with one I gate. It does not currently rewrite the parameterized Rz rotations or find adjacent repeated controlled-SWAP pairs in these instances.

QShrink also consumes the same generic QProof catalog. In the full representation it can use the X/X proof rewrite and then ask the failure oracle to remove the resulting I. In the orbit representation, the counting-register causal-cone pass removes the work-register tail. Therefore, QOpt does not add a further final gate reduction beyond QShrink in this particular experiment; the value of the QOpt path here is the independently verified optimization pass and its measured interaction with QShrink.

## Oracle contract

QShrink is failure-preserving. The experiment adapter maps the desired preservation property to its FAIL outcome:

- **FAIL:** the complete statevector matches the baseline up to global phase. This prevents a candidate from reproducing only the counting marginal after deleting the modular exponentiation.
- **PASS:** the candidate statevector differs from the baseline beyond tolerance.
- **INCONCLUSIVE:** simulation or candidate evaluation cannot be completed.

The full representation expects probability 1/4 at outcomes 0, 4, 8, and 12. The orbit-encoded representation expects probability 1/4 at outcomes 0, 2, 4, and 6. All other bins must be zero. QSim's statevector runner is used, and final QShrink results are checked again.

## Resource metrics

The executable reports declared and active qubits, QCI operation and gate counts, controlled-gate count, logical two-qubit operation count, dependency depth, and gate distribution.

<text>QOpt-only counts the X/X -> I replacement as one fewer operation. QShrink-only and QOpt -> QShrink reach the same final structural counts for these two instances.</text>

| Representation | Baseline | QOpt only | QShrink only | QOpt -> QShrink |
|---|---:|---:|---:|---:|
| Full 4+4 | 8 qubits, 34 gates, 17 two-qubit, depth 18 | 8 qubits, 33 gates, 17 two-qubit, depth 18 | 8 qubits, 18 gates, 8 two-qubit, depth 10 | 8 qubits, 18 gates, 8 two-qubit, depth 10 |
| Orbit 3+2 | 5 qubits, 21 gates, 10 two-qubit, depth 12 | 5 qubits, 20 gates, 10 two-qubit, depth 12 | 5 qubits, 15 gates, 8 two-qubit, depth 10 | 5 qubits, 15 gates, 8 two-qubit, depth 10 |

QOpt accepted one `pauli.x.involution` rewrite in each circuit and QSim confirmed statevector preservation with expected peak probability 1.0. The full representation's QOpt candidate used source indices [32, 33]; the orbit-encoded candidate used [19, 20].

Both QShrink paths reached `OneMinimal` with termination `Completed` and preserved probability 1.0. The full representation used 228 oracle calls in the QShrink-only path and 187 after QOpt; the orbit-encoded path used 86 in both. These are measurements for this particular deterministic oracle and circuit, not general performance claims.

Run:

    cargo run --release
    cargo test

## Limitations

- This is a small order-finding experiment for a known N=15, a=2 instance, not a scalable factoring implementation.
- The orbit encoding assumes the orbit is known. Its smaller qubit count must not be presented as a general reduction for arbitrary modular exponentiation.
- QOpt did not reduce the qubit count, and the QOpt -> QShrink pipeline did not improve the final gate counts over QShrink alone in these runs.
- The baseline is separately checked against the expected phase-estimation counting-register distribution. Candidate reduction uses the stronger complete-statevector comparison. Classical continued-fractions post-processing and factor extraction are not yet implemented.
- Controlled-SWAP is counted as one logical QCI operation; no hardware-native decomposition or fault-tolerance cost is inferred.
- Depth is a conservative wire-dependency estimate, not a calibrated hardware schedule.
- Full-state preservation is checked only for the one prepared input state; it does not establish unitary equivalence for every possible input.

QCI, QOpt, QProof, QSim, and QShrink are pinned to immutable Git revisions in Cargo.toml. QOpt and QShrink consume QProof source revision `3ec839aac53214cc8e818aa6cec03d0d3b8f782a`.

## Latest verified run

[Shor experiment CI](https://github.com/quosep/shor-shrink/actions/runs/47615430793) passed formatting, Clippy with warnings denied, all 8 tests, and the release experiment. Both QOpt and QShrink reported a Verified QProof context using the same pinned QProof source revision.
