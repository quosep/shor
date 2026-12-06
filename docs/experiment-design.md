# Shor order-finding resource experiment

## Scope

Use the small (N=15, a=2) order-finding instance as a correctness and
resource-accounting fixture. The target is the quantum order-finding circuit,
not the classical post-processing that derives factors from a measured phase.

## Why the oracle compares an observable

QShrink preserves a caller-defined predicate, not arbitrary circuit
equivalence. The experiment's predicate is equality of the counting-register
probability distribution (within a documented tolerance) relative to the
baseline. This permits removal of irrelevant work-register behavior while
preserving the chosen observable. It does not establish equality of the full
quantum state or equivalence for every possible downstream consumer.

The comparison must aggregate probabilities over all basis states sharing
the same counting-register value. State-vector global phase is thereby
irrelevant. The register bit ordering must be fixed in one place and covered
by tests.

## Circuit requirements

The baseline must be a concrete QCI circuit. Modular multiplication
(x \mapsto a x \bmod N) must be reversibly decomposed into the supported
QCI gate set. A high-level opaque operation or a host-language calculation
must not be counted as a QCI gate.

For each controlled modular multiplication:
- preserve reversibility over the complete encoded work-register domain;
- define behavior for basis states outside the valid residue range;
- prove/test that the transformation is a permutation;
- decompose into controlled QCI gates and validate every operand/control;
- document ancilla usage and whether each ancilla is returned to its initial
  state.

The inverse QFT must likewise be decomposed into QCI gates. Any approximation
or omitted small-angle rotation must be an explicit experiment parameter.

## Oracle policy

1. Run the baseline with QSim's exact state-vector runner.
2. Aggregate the probability distribution on the counting register.
3. For each candidate, repeat the same execution and aggregation.
4. Return FAIL only if all output probabilities agree within the declared
   absolute/relative tolerance and all required structural invariants hold.
5. Return PASS if the observable differs beyond tolerance.
6. Return INCONCLUSIVE for execution failure, invalid numerical values, or
   ambiguous comparison.

The oracle must not compare only the single most likely bin: that could hide
meaningful distribution changes.

## Experimental arms

- A: ordinary QShrink defaults.
- B: causal-cone pre-reduction using the declared counting-register outputs.
- C: proof rewrites enabled, only if the full-circuit proof context is
  reported Verified. Unavailable means this arm is not applicable, not a pass.

Each arm starts from the identical baseline and uses identical oracle policy
and budgets. Record the exact QCI, QSim, QShrink, and QProof source revisions.

## Interpretation

A completed QShrink result is 1-minimal only relative to its enabled atomic
operators and oracle. It is not globally minimum. A reduction accepted by the
observable oracle may change unobserved work-register state; state clearly
that the result preserves the chosen counting-register distribution, not
necessarily the full unitary or all downstream semantics.

Logical resource counts do not imply physical runtime, fault-tolerance cost,
or quantum hardware feasibility.
