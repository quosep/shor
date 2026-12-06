use std::collections::BTreeMap;

use quosep_qci::{Circuit, Operation};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceCounts {
    pub logical_qubits: u32,
    pub classical_bits: u32,
    pub operations: usize,
    pub gates: usize,
    pub controlled_gates: usize,
    pub two_qubit_gates: usize,
    pub gate_histogram: BTreeMap<&'static str, usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResourceDelta {
    pub qubits: SignedDelta,
    pub operations: SignedDelta,
    pub gates: SignedDelta,
    pub controlled_gates: SignedDelta,
    pub two_qubit_gates: SignedDelta,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignedDelta {
    pub absolute: i64,
    pub percent: Option<f64>,
}

#[derive(Debug, Error)]
pub enum MetricsError {
    #[error("invalid QCI circuit: {0}")]
    InvalidCircuit(#[from] quosep_qci::ValidationError),
}

impl ResourceCounts {
    pub fn from_circuit(circuit: &Circuit) -> Result<Self, MetricsError> {
        circuit.validate()?;
        let mut counts = Self {
            logical_qubits: circuit.num_qubits,
            classical_bits: circuit.num_clbits,
            operations: circuit.operations.len(),
            gates: 0,
            controlled_gates: 0,
            two_qubit_gates: 0,
            gate_histogram: BTreeMap::new(),
        };

        for operation in &circuit.operations {
            if let Operation::Gate(gate) = operation {
                counts.gates += 1;
                if !gate.controls.is_empty() {
                    counts.controlled_gates += 1;
                }
                if gate.gate.arity() == 2 {
                    counts.two_qubit_gates += 1;
                }
                *counts.gate_histogram.entry(gate_name(gate.gate)).or_default() += 1;
            }
        }
        Ok(counts)
    }

    pub fn delta_from(&self, baseline: &Self) -> ResourceDelta {
        ResourceDelta {
            qubits: signed_delta(baseline.logical_qubits, self.logical_qubits),
            operations: signed_delta(baseline.operations, self.operations),
            gates: signed_delta(baseline.gates, self.gates),
            controlled_gates: signed_delta(baseline.controlled_gates, self.controlled_gates),
            two_qubit_gates: signed_delta(baseline.two_qubit_gates, self.two_qubit_gates),
        }
    }
}

fn signed_delta(before: impl Into<u64>, after: impl Into<u64>) -> SignedDelta {
    let before = before.into();
    let after = after.into();
    SignedDelta {
        absolute: after as i64 - before as i64,
        percent: (before != 0).then(|| (after as f64 - before as f64) * 100.0 / before as f64),
    }
}

fn gate_name(gate: quosep_qci::Gate) -> &'static str {
    use quosep_qci::Gate::*;
    match gate {
        I => "I", X => "X", Y => "Y", Z => "Z", H => "H", S => "S",
        Sdg => "Sdg", T => "T", Tdg => "Tdg", Rx => "Rx", Ry => "Ry",
        Rz => "Rz", Cz => "Cz", Swap => "Swap",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quosep_qci::{Gate, GateOperation};

    #[test]
    fn counts_qubits_operations_and_gate_classes() {
        let mut circuit = Circuit::new(3);
        circuit.operations.push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
        let mut cx = GateOperation::new(Gate::X, vec![1]);
        cx.controls.push(quosep_qci::Control { qubit: 0, value: true });
        circuit.operations.push(Operation::Gate(cx));
        circuit.operations.push(Operation::Barrier { qubits: vec![0, 1], op_id: None });

        let counts = ResourceCounts::from_circuit(&circuit).unwrap();
        assert_eq!(counts.logical_qubits, 3);
        assert_eq!(counts.operations, 3);
        assert_eq!(counts.gates, 2);
        assert_eq!(counts.controlled_gates, 1);
        assert_eq!(counts.two_qubit_gates, 0);
        assert_eq!(counts.gate_histogram.get("H"), Some(&1));
        assert_eq!(counts.gate_histogram.get("X"), Some(&1));
    }

    #[test]
    fn reports_absolute_and_percentage_reduction() {
        let before = ResourceCounts {
            logical_qubits: 10, classical_bits: 0, operations: 100, gates: 100,
            controlled_gates: 20, two_qubit_gates: 10, gate_histogram: BTreeMap::new(),
        };
        let after = ResourceCounts {
            logical_qubits: 8, classical_bits: 0, operations: 75, gates: 75,
            controlled_gates: 15, two_qubit_gates: 8, gate_histogram: BTreeMap::new(),
        };
        let delta = after.delta_from(&before);
        assert_eq!(delta.qubits.absolute, -2);
        assert_eq!(delta.qubits.percent, Some(-20.0));
        assert_eq!(delta.operations.absolute, -25);
        assert_eq!(delta.operations.percent, Some(-25.0));
    }
}
