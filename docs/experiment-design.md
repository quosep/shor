# Shor order-finding resource experiment

## Scope

The initial fixture is N=15, a=2, with multiplicative order r=4. The experiment measures the quantum order-finding circuit and its observable counting-register probability distribution. Classical continued-fractions post-processing and factor extraction are not part of this initial implementation.

## Circuit representations

### Full four-bit modular arithmetic

The four-bit work register stores x in 0..15. Multiplication by 2 modulo 15 is implemented by cyclically rotating the four-bit word. This is a permutation over the complete 16-state basis, including fixed encodings 0 and 15. Controlled powers are compiled as controlled-SWAP networks.

### Orbit-encoded work register

A two-qubit work register encodes only the orbit 1 -> 2 -> 4 -> 8 -> 1. The cycle 00 -> 01 -> 11 -> 10 -> 00 is implemented by X on the high work bit followed by SWAP. Controlled repetitions implement the required powers. This is exact on the declared invariant four-state orbit but is not a general-purpose modular multiplier.

The full circuit uses eight qubits. The orbit-encoded circuit uses five (three counting plus two work). This is an encoding-level comparison, not a QShrink-discovered qubit deletion. Reports must keep this distinction explicit.

Both circuit builders append a two-gate local work-register epilogue after inverse QFT. It is deliberately included as a removable, output-irrelevant tail so the QShrink deletion pass has a concrete optimization target; the epilogue is not part of the canonical algorithm.

## Inverse QFT

The counting register uses little-endian QCI qubit numbering. The inverse QFT is decomposed into bit-reversal SWAPs, controlled-phase operations, and Hadamards. A controlled phase is synthesized from a controlled Rz on the target and an Rz correction on the control wire. The ideal output-distribution tests cover the bit ordering and phase convention.

## Oracle policy

QShrink accepts a candidate when its FailureOracle returns FAIL. This experiment intentionally maps the desired preservation property to FAIL: the complete counting-register probability vector must match the expected order-four distribution within absolute tolerance 1e-8.

- Full four-bit counting register: outcomes 0, 4, 8, and 12 each have probability 1/4.
- Three-bit orbit-encoded counting register: outcomes 0, 2, 4, and 6 each have probability 1/4.
- Every other outcome has probability zero.

The oracle aggregates exact state-vector probabilities over the work register and compares every counting-register bin. It does not compare raw amplitudes or require a fixed global phase. Simulation errors return INCONCLUSIVE. The final returned circuit is evaluated independently again after QShrink finishes.

## Reduction arms

- Full circuit: ordinary operation deletion and unused-qubit removal.
- Orbit-encoded circuit: output-directed causal-cone proposal for the counting register, then ordinary QShrink operators.
- QProof rewrite arm is disabled because the current formalized context does not cover the controlled-SWAP and parameterized controlled-phase operations in these circuits.

Each arm records original/final resource counts, oracle decisions, termination status, and the final observable-preservation check.

## Interpretation

A completed result is 1-minimal relative to enabled atomic operators and the exact probability-distribution oracle. It is not globally minimal. Preserving the counting-register distribution does not imply preservation of all unobserved work-register details or equivalence for arbitrary downstream consumers.

Logical controlled-SWAP counts are not native hardware gate counts. Gate depth is a conservative dependency estimate, not a device schedule. No physical runtime or fault-tolerance estimate is implied.
