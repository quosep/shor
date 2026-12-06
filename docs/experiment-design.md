# Shor order-finding resource experiment

## Scope

The initial fixture is N=15, a=2, with multiplicative order r=4. The experiment measures the quantum order-finding circuit and its observable counting-register distribution. Classical continued-fractions post-processing and factor extraction are outside the first implementation.

## Circuit representations

### Full four-bit modular arithmetic

The four-bit work register stores an integer x in 0..15. Multiplication by 2 modulo 15 is implemented by a cyclic left rotation of its four bits. This operation is a permutation over the complete 16-state basis, including the fixed encodings 0 and 15. Controlled powers are compiled as controlled-SWAP networks.

### Orbit-encoded work register

A two-qubit work register encodes only the orbit 1 -> 2 -> 4 -> 8 -> 1. The cycle 00 -> 01 -> 11 -> 10 -> 00 is implemented by X on the high work bit followed by SWAP. Controlled repetitions implement the required powers. This is exact on the declared invariant four-state orbit but is not a general-purpose modular multiplier.

The full circuit uses eight qubits. The orbit-encoded circuit uses five (three counting plus two work). This is an encoding-level comparison, not a QShrink-discovered qubit deletion. Resource reports must keep this distinction explicit.

## Inverse QFT

The counting register uses little-endian QCI qubit numbering. The inverse QFT is decomposed into SWAP, controlled-phase, and Hadamard operations. A controlled phase is synthesized from a controlled Rz on the target and an Rz correction on the control wire. The gate sequence and bit order are covered by the ideal-distribution tests.

## Oracle policy

QShrink's native contract accepts a candidate when the caller's FailureOracle returns FAIL. This experiment intentionally maps the desired preservation property to FAIL: the complete counting-register probability vector must match the expected order-four distribution within an absolute tolerance of 1e-8.

- Full four-bit counting register: outcomes 0, 4, 8, and 12 each have probability 1/4.
- Three-bit orbit-encoded counting register: outcomes 0, 2, 4, and 6 each have probability 1/4.
- Every other outcome has probability zero.

The oracle aggregates exact state-vector probabilities over the work register and compares every counting-register bin. It does not compare raw amplitudes or require a fixed global phase. Simulation errors return INCONCLUSIVE. The final returned circuit is independently evaluated again after QShrink finishes.

## Reduction arms

- Full circuit: ordinary operation deletion and unused-qubit removal.
- Orbit-encoded circuit: output-directed causal-cone proposal for the counting register, then ordinary QShrink operators.
- QProof rewrite arm is disabled because the current formalized context does not cover the controlled-SWAP and parameterized controlled-phase operations in this circuit.

Every arm records the original/final resource counts, oracle decisions, termination status, and final observable-preservation check.

## Interpretation

A completed result is 1-minimal relative to enabled atomic operators and the exact probability-distribution oracle. It is not globally minimal. Preserving the counting-register distribution does not imply preservation of all unobserved work-register details or equivalence for arbitrary downstream consumers.

Logical controlled-SWAP counts are not native hardware gate counts. Gate depth is a conservative dependency estimate, not a device schedule. No physical runtime or fault-tolerance estimate is implied.
