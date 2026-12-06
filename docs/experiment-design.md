# Shor order-finding resource experiment

## Scope

The initial fixture is N=15, a=2, with multiplicative order r=4. The experiment measures the quantum order-finding circuit and its observable counting-register probability distribution. Classical continued-fractions post-processing and factor extraction are not part of this initial implementation.

## Circuit representations

### Full four-bit modular arithmetic

The four-bit work register stores x in 0..15. Multiplication by 2 modulo 15 is implemented by cyclically rotating the four-bit word. This is a permutation over the complete 16-state basis, including fixed encodings 0 and 15. Controlled powers are compiled as controlled-SWAP networks.

### Orbit-encoded work register

A two-qubit work register encodes only the orbit 1 -> 2 -> 4 -> 8 -> 1. The cycle 00 -> 01 -> 11 -> 10 -> 00 is implemented by X on the high work bit followed by SWAP. Controlled repetitions implement the required powers. This is exact on the declared invariant four-state orbit but is not a general-purpose modular multiplier.

The full circuit uses eight qubits. The orbit-encoded circuit uses five (three counting plus two work). This is an encoding-level comparison, not a QShrink-discovered qubit deletion. Reports must keep this distinction explicit.

Both circuit builders append a two-X identity pair on one work qubit after inverse QFT. The pair is a seeded reduction target, not part of the canonical algorithm. It can be removed as a range while preserving the complete statevector; deleting either X alone changes that state.

## Inverse QFT

The counting register uses little-endian QCI qubit numbering. The inverse QFT is decomposed into bit-reversal SWAPs, controlled-phase operations, and Hadamards. A controlled phase is synthesized from a controlled Rz on the target and an Rz correction on the control wire. The ideal output-distribution tests cover the bit ordering and phase convention.

## Oracle policy

QShrink accepts a candidate when its FailureOracle returns FAIL. This experiment intentionally maps the desired preservation property to FAIL: the complete candidate statevector must match the baseline statevector up to one global phase within absolute tolerance 1e-8. This stronger contract prevents a candidate from deleting modular exponentiation while merely synthesizing the same counting-register marginal.

- Full four-bit counting register: outcomes 0, 4, 8, and 12 each have probability 1/4.
- Three-bit orbit-encoded counting register: outcomes 0, 2, 4, and 6 each have probability 1/4.
- Every other outcome has probability zero.

The baseline is first checked against the expected counting-register distribution. Candidate checks compare every complex statevector amplitude after removing one global phase; this preserves the complete pure state, not merely its counting marginal. Simulation errors return INCONCLUSIVE. The final returned circuit is evaluated independently again after QShrink finishes.

## Reduction arms

- Full circuit: ordinary operation deletion and unused-qubit removal.
- Orbit-encoded circuit: output-directed causal-cone proposal for the counting register, then ordinary QShrink operators.
- QProof rewrite arm is disabled because the current formalized context does not cover the controlled-SWAP and parameterized controlled-phase operations in these circuits.

Each arm records original/final resource counts, oracle decisions, termination status, and the final observable-preservation check.

## Interpretation

A completed result is 1-minimal relative to enabled atomic operators and the exact full-statevector oracle. It is not globally minimal. The full-statevector oracle preserves the prepared pure state up to global phase for this exact input state. It does not prove unitary equivalence on every possible input or equivalence for arbitrary downstream consumers.

Logical controlled-SWAP counts are not native hardware gate counts. Gate depth is a conservative dependency estimate, not a device schedule. No physical runtime or fault-tolerance estimate is implied.

## First measured run

The completed CI experiment (run 27) reported:

| Representation | Before | After | Gate reduction |
|---|---:|---:|---:|
| Full 4+4 | 8 qubits, 34 gates, 17 two-qubit ops, depth 18 | 8 qubits, 20 gates, 8 two-qubit ops, depth 10 | 14 (41.2%) |
| Orbit 3+2 | 5 qubits, 21 gates, 10 two-qubit ops, depth 12 | 5 qubits, 15 gates, 8 two-qubit ops, depth 10 | 6 (28.6%) |

Both QShrink runs completed with status OneMinimal and the final expected-peak probability was 1.0. The full representation's controlled-gate count changed 15 -> 6; the orbit representation changed 9 -> 7.

Qubit count did not decrease within either QShrink run. The difference from eight to five qubits is caused by the manually selected orbit encoding, not by QShrink. The orbit encoding is specialized to the known order-four orbit for N=15, a=2.

The oracle uses full statevector equality up to global phase for the prepared input state. It rejects a candidate that removes all operations, including modular exponentiation, and accepts removal of the complete X/X identity tail. Six unit tests passed; CI completed formatting, Clippy, tests, and the release experiment successfully ([run 27](https://github.com/quosep/shor-shrink/actions/runs/47607387172)).

