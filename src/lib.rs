use std::collections::BTreeMap;
use std::time::Duration;

use quosep_qci::{Circuit, Control, Gate, GateOperation, Operation};
use quosep_qopt::egraph::{
    qci::{optimize_qci_circuit, CircuitCostModel},
    SaturationLimits,
};
use quosep_qshrink::{
    shrink, shrink_with_causal_cone, FailureOracle, OracleMetadata, OracleOutcome,
    ReductionOperators, ShrinkConfig, ShrinkRequest, ShrinkResult, TraceMode,
};
use quosep_qsim::run_statevector;

const FULL_COUNTING_QUBITS: u32 = 4;
const FULL_WORK_QUBITS: u32 = 4;
const COMPACT_COUNTING_QUBITS: u32 = 3;
const COMPACT_WORK_QUBITS: u32 = 2;
const PROBABILITY_TOLERANCE: f64 = 1.0e-8;

#[derive(Debug, Clone, PartialEq)]
pub struct CircuitMetrics {
    pub declared_qubits: u32,
    pub active_qubits: usize,
    pub operations: usize,
    pub gates: usize,
    pub controlled_gates: usize,
    pub two_qubit_gates: usize,
    pub gate_depth: usize,
    pub gate_distribution: BTreeMap<String, usize>,
}

#[derive(Debug, Clone)]
pub struct ExperimentResult {
    pub name: String,
    pub before: CircuitMetrics,
    pub after: CircuitMetrics,
    pub shrink: ShrinkResult,
    pub preserved_probability: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QOptRewriteSummary {
    pub rule_id: String,
    pub source_operation_indices: Vec<usize>,
    pub replacement_operation_count: usize,
}

#[derive(Debug, Clone)]
pub struct QOptExperimentResult {
    pub circuit: Circuit,
    pub before: CircuitMetrics,
    pub after: CircuitMetrics,
    pub accepted_rewrites: usize,
    pub equivalent_circuits: usize,
    pub applied_rewrites: Vec<QOptRewriteSummary>,
}

/// Run the generic QOpt equality-saturation adapter on a validated QCI circuit.
/// Only rewrites whose local and arbitrary-unitary-context proofs are Verified
/// are admitted by QOpt.
pub fn optimize_with_qopt(circuit: &Circuit) -> Result<QOptExperimentResult, String> {
    let before = measure_metrics(circuit);
    let optimized = optimize_qci_circuit(
        circuit,
        SaturationLimits::default(),
        CircuitCostModel::GateCount,
    )
    .map_err(|error| error.to_string())?;
    let after = measure_metrics(&optimized.circuit);
    let applied_rewrites = optimized
        .applied_rewrites
        .iter()
        .map(|rewrite| QOptRewriteSummary {
            rule_id: rewrite.rule_id.clone(),
            source_operation_indices: rewrite.source_operation_indices.clone(),
            replacement_operation_count: rewrite.replacement_operation_count,
        })
        .collect();

    Ok(QOptExperimentResult {
        circuit: optimized.circuit,
        before,
        after,
        accepted_rewrites: optimized.accepted_rewrites,
        equivalent_circuits: optimized.equivalent_circuits,
        applied_rewrites,
    })
}

fn push_gate(circuit: &mut Circuit, gate: Gate, targets: Vec<u32>) {
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(gate, targets)));
}

fn push_controlled_gate(circuit: &mut Circuit, gate: Gate, targets: Vec<u32>, control: u32) {
    let mut operation = GateOperation::new(gate, targets);
    operation.controls.push(Control {
        qubit: control,
        value: true,
    });
    circuit.operations.push(Operation::Gate(operation));
}

fn push_rotation(circuit: &mut Circuit, qubit: u32, angle: f64) {
    let mut operation = GateOperation::new(Gate::Rz, vec![qubit]);
    operation
        .params
        .push(quosep_qci::Parameter::angle_radians(angle));
    circuit.operations.push(Operation::Gate(operation));
}

/// Adds controlled phase exp(i * angle) on |11>, using QCI's controlled Rz.
fn push_controlled_phase(circuit: &mut Circuit, control: u32, target: u32, angle: f64) {
    let mut controlled = GateOperation::new(Gate::Rz, vec![target]);
    controlled
        .params
        .push(quosep_qci::Parameter::angle_radians(angle));
    controlled.controls.push(Control {
        qubit: control,
        value: true,
    });
    circuit.operations.push(Operation::Gate(controlled));
    push_rotation(circuit, control, angle / 2.0);
}

/// Appends an inverse QFT for a little-endian counting register.
fn append_inverse_qft(circuit: &mut Circuit, counting_qubits: u32) {
    // Undo the final bit-reversal of the forward QFT first.
    for low in 0..(counting_qubits / 2) {
        let high = counting_qubits - 1 - low;
        push_gate(circuit, Gate::Swap, vec![low, high]);
    }
    // Qubit 0 is the least-significant bit. The inverse visits targets low to high.
    for target in 0..counting_qubits {
        for control in 0..target {
            let distance = target - control;
            let angle = -std::f64::consts::PI / 2_f64.powi(distance as i32);
            push_controlled_phase(circuit, control, target, angle);
        }
        push_gate(circuit, Gate::H, vec![target]);
    }
}

fn append_unobserved_work_tail(circuit: &mut Circuit, work_qubit: u32) {
    // Deliberate identity epilogue after inverse QFT. The X/X pair and the
    // controlled Rz(+theta)/Rz(-theta) pair are formal reduction targets,
    // not part of the canonical Shor algorithm.
    push_gate(circuit, Gate::X, vec![work_qubit]);
    push_gate(circuit, Gate::X, vec![work_qubit]);

    let mut rotation = GateOperation::new(Gate::Rz, vec![work_qubit]);
    rotation.controls.push(Control {
        qubit: 0,
        value: true,
    });
    rotation
        .params
        .push(quosep_qci::Parameter::angle_radians(0.375));
    circuit.operations.push(Operation::Gate(rotation));

    let mut inverse = GateOperation::new(Gate::Rz, vec![work_qubit]);
    inverse.controls.push(Control {
        qubit: 0,
        value: true,
    });
    inverse
        .params
        .push(quosep_qci::Parameter::angle_radians(-0.375));
    circuit.operations.push(Operation::Gate(inverse));
}

/// Full four-bit multiplication by 2 modulo 15: rotate the work word left.
/// This permutation is correct on all 16 computational basis states.
pub fn build_full_shor_order_finding() -> Circuit {
    let counting = FULL_COUNTING_QUBITS;
    let work_start = counting;
    let mut circuit = Circuit::new(counting + FULL_WORK_QUBITS);
    for qubit in 0..counting {
        push_gate(&mut circuit, Gate::H, vec![qubit]);
    }
    push_gate(&mut circuit, Gate::X, vec![work_start]);

    // Controlled U^(2^j), with U|x> = |2x mod 15>.
    for exponent_bit in 0..counting {
        let shift = (1_u32 << exponent_bit) % FULL_WORK_QUBITS;
        for _ in 0..shift {
            for pair in (0..(FULL_WORK_QUBITS - 1)).rev() {
                push_controlled_gate(
                    &mut circuit,
                    Gate::Swap,
                    vec![work_start + pair, work_start + pair + 1],
                    exponent_bit,
                );
            }
        }
    }
    append_inverse_qft(&mut circuit, counting);
    append_unobserved_work_tail(&mut circuit, work_start + 1);
    circuit
}

/// Two work qubits encode only the known orbit 1 -> 2 -> 4 -> 8 -> 1.
/// The cycle 00 -> 01 -> 11 -> 10 -> 00 is X(high), then SWAP.
/// This is not a general modular multiplier for arbitrary residues.
pub fn build_orbit_encoded_shor_order_finding() -> Circuit {
    let counting = COMPACT_COUNTING_QUBITS;
    let work_low = counting;
    let work_high = counting + 1;
    let mut circuit = Circuit::new(counting + COMPACT_WORK_QUBITS);
    for qubit in 0..counting {
        push_gate(&mut circuit, Gate::H, vec![qubit]);
    }

    // |00> represents residue 1 in the four-state orbit basis.
    for exponent_bit in 0..counting {
        // U^(2^2) = U^4 = I, so the most-significant control needs no U gates.
        if exponent_bit >= 2 {
            continue;
        }
        let repetitions = 1_u32 << exponent_bit;
        for _ in 0..repetitions {
            push_controlled_gate(&mut circuit, Gate::X, vec![work_high], exponent_bit);
            push_controlled_gate(
                &mut circuit,
                Gate::Swap,
                vec![work_low, work_high],
                exponent_bit,
            );
        }
    }
    append_inverse_qft(&mut circuit, counting);
    append_unobserved_work_tail(&mut circuit, work_low);
    circuit
}

pub fn measure_metrics(circuit: &Circuit) -> CircuitMetrics {
    let mut active = vec![false; circuit.num_qubits as usize];
    let mut last_layer = vec![0usize; circuit.num_qubits as usize];
    let mut distribution = BTreeMap::new();
    let mut gates = 0usize;
    let mut controlled_gates = 0usize;
    let mut two_qubit_gates = 0usize;
    let mut depth = 0usize;

    for operation in &circuit.operations {
        let Operation::Gate(gate) = operation else {
            continue;
        };
        gates += 1;
        *distribution.entry(format!("{:?}", gate.gate)).or_insert(0) += 1;
        if !gate.controls.is_empty() {
            controlled_gates += 1;
        }
        if gate.targets.len() + gate.controls.len() >= 2 {
            two_qubit_gates += 1;
        }

        let operands = gate
            .targets
            .iter()
            .copied()
            .chain(gate.controls.iter().map(|control| control.qubit));
        let mut layer = 0usize;
        for qubit in operands.clone() {
            active[qubit as usize] = true;
            layer = layer.max(last_layer[qubit as usize]);
        }
        layer += 1;
        for qubit in operands {
            last_layer[qubit as usize] = layer;
        }
        depth = depth.max(layer);
    }

    CircuitMetrics {
        declared_qubits: circuit.num_qubits,
        active_qubits: active.into_iter().filter(|used| *used).count(),
        operations: circuit.operations.len(),
        gates,
        controlled_gates,
        two_qubit_gates,
        gate_depth: depth,
        gate_distribution: distribution,
    }
}

/// QShrink preserves FAIL. Here FAIL means the complete output statevector
/// matches the baseline up to global phase. This prevents a candidate from
/// fabricating the same counting-register marginal while deleting modular arithmetic.
pub struct ShorPreservationOracle {
    counting_qubits: u32,
    expected_peaks: Vec<usize>,
    baseline_state: Vec<(f64, f64)>,
    last_preserved_probability: f64,
}

impl ShorPreservationOracle {
    pub fn full(circuit: &Circuit) -> Result<Self, String> {
        Self::new(circuit, FULL_COUNTING_QUBITS, vec![0, 4, 8, 12])
    }

    pub fn orbit_encoded(circuit: &Circuit) -> Result<Self, String> {
        Self::new(circuit, COMPACT_COUNTING_QUBITS, vec![0, 2, 4, 6])
    }

    fn new(
        circuit: &Circuit,
        counting_qubits: u32,
        expected_peaks: Vec<usize>,
    ) -> Result<Self, String> {
        let baseline_state = statevector_pairs(circuit)?;
        let probabilities = counting_distribution_from_pairs(&baseline_state, counting_qubits);
        let expected_probability = 1.0 / expected_peaks.len() as f64;
        for (index, actual) in probabilities.iter().enumerate() {
            let expected = if expected_peaks.contains(&index) {
                expected_probability
            } else {
                0.0
            };
            if (actual - expected).abs() > PROBABILITY_TOLERANCE {
                return Err(format!(
                    "baseline counting distribution is invalid at bin {index}: expected {expected}, got {actual}"
                ));
            }
        }

        Ok(Self {
            counting_qubits,
            expected_peaks,
            baseline_state,
            last_preserved_probability: 1.0,
        })
    }

    pub fn preserved_probability(&self) -> f64 {
        self.last_preserved_probability
    }

    pub fn counting_distribution(
        circuit: &Circuit,
        counting_qubits: u32,
    ) -> Result<Vec<f64>, String> {
        let state = statevector_pairs(circuit)?;
        Ok(counting_distribution_from_pairs(&state, counting_qubits))
    }

    fn preserves_state_up_to_global_phase(&self, candidate: &[(f64, f64)]) -> bool {
        if candidate.len() != self.baseline_state.len() {
            return false;
        }
        let Some(reference_index) = self
            .baseline_state
            .iter()
            .position(|(re, im)| re * re + im * im > PROBABILITY_TOLERANCE * PROBABILITY_TOLERANCE)
        else {
            return false;
        };
        let (base_re, base_im) = self.baseline_state[reference_index];
        let (candidate_re, candidate_im) = candidate[reference_index];
        let denominator = base_re * base_re + base_im * base_im;
        let phase_re = (candidate_re * base_re + candidate_im * base_im) / denominator;
        let phase_im = (candidate_im * base_re - candidate_re * base_im) / denominator;
        let phase_norm = (phase_re * phase_re + phase_im * phase_im).sqrt();
        if phase_norm <= PROBABILITY_TOLERANCE {
            return false;
        }
        let phase_re = phase_re / phase_norm;
        let phase_im = phase_im / phase_norm;

        self.baseline_state
            .iter()
            .zip(candidate)
            .all(|(base, actual)| {
                let expected_re = base.0 * phase_re - base.1 * phase_im;
                let expected_im = base.0 * phase_im + base.1 * phase_re;
                (actual.0 - expected_re).hypot(actual.1 - expected_im) <= PROBABILITY_TOLERANCE
            })
    }
}

fn statevector_pairs(circuit: &Circuit) -> Result<Vec<(f64, f64)>, String> {
    let state = run_statevector(circuit).map_err(|error| error.to_string())?;
    Ok(state
        .iter()
        .map(|amplitude| (amplitude.re, amplitude.im))
        .collect())
}

fn counting_distribution_from_pairs(state: &[(f64, f64)], counting_qubits: u32) -> Vec<f64> {
    let dimension = 1usize << counting_qubits;
    let mask = dimension - 1;
    let mut probabilities = vec![0.0; dimension];
    for (basis, (re, im)) in state.iter().enumerate() {
        probabilities[basis & mask] += re * re + im * im;
    }
    probabilities
}

impl FailureOracle for ShorPreservationOracle {
    fn evaluate(&mut self, candidate: &Circuit) -> OracleOutcome {
        match statevector_pairs(candidate) {
            Ok(candidate_state) => {
                if candidate_state.len() != self.baseline_state.len() {
                    self.last_preserved_probability = 0.0;
                    return OracleOutcome::Pass;
                }
                let probabilities =
                    counting_distribution_from_pairs(&candidate_state, self.counting_qubits);
                self.last_preserved_probability = self
                    .expected_peaks
                    .iter()
                    .map(|&index| probabilities[index])
                    .sum();
                if self.preserves_state_up_to_global_phase(&candidate_state) {
                    OracleOutcome::Fail
                } else {
                    OracleOutcome::Pass
                }
            }
            Err(reason) => OracleOutcome::Inconclusive { reason },
        }
    }
}

pub fn shrink_full_circuit(circuit: &Circuit) -> Result<ExperimentResult, String> {
    let oracle = ShorPreservationOracle::full(circuit)?;
    run_shrink("full-4x4", circuit, oracle, false)
}

pub fn shrink_orbit_encoded_circuit(circuit: &Circuit) -> Result<ExperimentResult, String> {
    let oracle = ShorPreservationOracle::orbit_encoded(circuit)?;
    run_shrink("orbit-3x2", circuit, oracle, true)
}

fn run_shrink(
    name: &str,
    circuit: &Circuit,
    mut oracle: ShorPreservationOracle,
    use_causal_cone: bool,
) -> Result<ExperimentResult, String> {
    let before = measure_metrics(circuit);
    let config = ShrinkConfig {
        operators: ReductionOperators {
            operation_deletion: true,
            unused_qubit_removal: true,
            proof_rewrites: true,
        },
        max_oracle_calls: Some(20_000),
        wall_time_limit: Some(Duration::from_secs(30)),
        inconclusive_retries: 0,
        trace_mode: TraceMode::Full,
        oracle_metadata: Some(OracleMetadata {
            id: "shor-order-four-distribution".into(),
            version: "1".into(),
            configuration_fingerprint: None,
        }),
    };

    let result = if use_causal_cone {
        let outputs = quosep_qshrink::causal::CausalConeOutputs {
            qubits: (0..COMPACT_COUNTING_QUBITS).collect(),
            clbits: Vec::new(),
        };
        shrink_with_causal_cone(
            ShrinkRequest {
                circuit,
                oracle: &mut oracle,
                config,
                cancellation: None,
            },
            &outputs,
        )
    } else {
        shrink(ShrinkRequest {
            circuit,
            oracle: &mut oracle,
            config,
            cancellation: None,
        })
    }
    .map_err(|error| error.to_string())?;

    // QShrink's final result is independently checked once more by the same oracle.
    if oracle.evaluate(&result.circuit) != OracleOutcome::Fail {
        return Err("final circuit failed the independent Shor distribution check".into());
    }
    let after = measure_metrics(&result.circuit);
    let preserved_probability = oracle.preserved_probability();
    Ok(ExperimentResult {
        name: name.into(),
        before,
        after,
        shrink: result,
        preserved_probability,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_expected_peaks(probabilities: &[f64], peaks: &[usize]) {
        for (index, actual) in probabilities.iter().enumerate() {
            let expected = if peaks.contains(&index) { 0.25 } else { 0.0 };
            assert!(
                (actual - expected).abs() < PROBABILITY_TOLERANCE,
                "bin {index}: {actual} != {expected}"
            );
        }
    }

    #[test]
    fn full_four_by_four_circuit_exposes_order_four_peaks() {
        let circuit = build_full_shor_order_finding();
        circuit.validate().unwrap();
        let probabilities =
            ShorPreservationOracle::counting_distribution(&circuit, FULL_COUNTING_QUBITS).unwrap();
        assert_expected_peaks(&probabilities, &[0, 4, 8, 12]);
        let mut oracle = ShorPreservationOracle::full(&circuit).unwrap();
        assert_eq!(oracle.evaluate(&circuit), OracleOutcome::Fail);
        assert!((oracle.preserved_probability() - 1.0).abs() < PROBABILITY_TOLERANCE);
    }

    #[test]
    fn orbit_encoded_circuit_exposes_order_four_peaks() {
        let circuit = build_orbit_encoded_shor_order_finding();
        circuit.validate().unwrap();
        let probabilities =
            ShorPreservationOracle::counting_distribution(&circuit, COMPACT_COUNTING_QUBITS)
                .unwrap();
        assert_expected_peaks(&probabilities, &[0, 2, 4, 6]);
        let mut oracle = ShorPreservationOracle::orbit_encoded(&circuit).unwrap();
        assert_eq!(oracle.evaluate(&circuit), OracleOutcome::Fail);
        assert!((oracle.preserved_probability() - 1.0).abs() < PROBABILITY_TOLERANCE);
    }

    #[test]
    fn oracle_rejects_a_candidate_that_drops_modular_exponentiation() {
        let circuit = build_full_shor_order_finding();
        let mut candidate = circuit.clone();
        candidate.operations.clear();
        let mut oracle = ShorPreservationOracle::full(&circuit).unwrap();
        assert_eq!(oracle.evaluate(&candidate), OracleOutcome::Pass);
    }

    #[test]
    fn oracle_accepts_removal_of_the_complete_identity_tail() {
        let circuit = build_full_shor_order_finding();
        let mut candidate = circuit.clone();
        candidate
            .operations
            .truncate(candidate.operations.len() - 2);
        let mut oracle = ShorPreservationOracle::full(&circuit).unwrap();
        assert_eq!(oracle.evaluate(&candidate), OracleOutcome::Fail);
    }

    #[test]
    fn orbit_encoding_uses_fewer_qubits_than_full_circuit() {
        let full = build_full_shor_order_finding();
        let compact = build_orbit_encoded_shor_order_finding();
        assert_eq!(full.num_qubits, 8);
        assert_eq!(compact.num_qubits, 5);
        assert!(compact.num_qubits < full.num_qubits);
    }

    #[test]
    fn qopt_optimizes_full_shor_in_a_mixed_gate_context_and_preserves_state() {
        let circuit = build_full_shor_order_finding();
        let mut oracle = ShorPreservationOracle::full(&circuit).unwrap();
        let optimized = optimize_with_qopt(&circuit).unwrap();

        assert_eq!(optimized.accepted_rewrites, 1);
        assert_eq!(optimized.after.gates + 1, optimized.before.gates);
        assert_eq!(
            optimized.circuit.operations.len() + 1,
            circuit.operations.len()
        );
        assert!(optimized
            .applied_rewrites
            .iter()
            .any(|rewrite| rewrite.rule_id == "pauli.x.involution"));
        assert_eq!(oracle.evaluate(&optimized.circuit), OracleOutcome::Fail);
        assert!((oracle.preserved_probability() - 1.0).abs() < PROBABILITY_TOLERANCE);
    }

    #[test]
    fn qopt_optimizes_orbit_shor_in_a_mixed_gate_context_and_preserves_state() {
        let circuit = build_orbit_encoded_shor_order_finding();
        let mut oracle = ShorPreservationOracle::orbit_encoded(&circuit).unwrap();
        let optimized = optimize_with_qopt(&circuit).unwrap();

        assert_eq!(optimized.accepted_rewrites, 1);
        assert_eq!(optimized.after.gates + 1, optimized.before.gates);
        assert_eq!(
            optimized.circuit.operations.len() + 1,
            circuit.operations.len()
        );
        assert!(optimized
            .applied_rewrites
            .iter()
            .any(|rewrite| rewrite.rule_id == "pauli.x.involution"));
        assert_eq!(oracle.evaluate(&optimized.circuit), OracleOutcome::Fail);
        assert!((oracle.preserved_probability() - 1.0).abs() < PROBABILITY_TOLERANCE);
    }

    #[test]
    fn metrics_count_controlled_swaps_as_two_qubit_operations() {
        let metrics = measure_metrics(&build_full_shor_order_finding());
        assert!(metrics.controlled_gates > 0);
        assert!(metrics.two_qubit_gates > 0);
        assert_eq!(metrics.active_qubits, 8);
    }
}
