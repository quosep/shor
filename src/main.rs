use quosep_qshrink::{FailureOracle, OracleOutcome};
use quosep_shor_shrink::{
    build_full_shor_order_finding, build_orbit_encoded_shor_order_finding, measure_metrics,
    optimize_with_qopt, shrink_full_circuit, shrink_orbit_encoded_circuit, CircuitMetrics,
    ExperimentResult, QOptExperimentResult, ShorPreservationOracle,
};

fn print_metrics(label: &str, metrics: &CircuitMetrics) {
    println!(
        "{label}: qubits={} active_qubits={} operations={} gates={} controlled={} two_qubit={} depth={}",
        metrics.declared_qubits, metrics.active_qubits, metrics.operations, metrics.gates,
        metrics.controlled_gates, metrics.two_qubit_gates, metrics.gate_depth
    );
    println!("  gate_distribution={:?}", metrics.gate_distribution);
}

fn print_qopt(label: &str, result: &QOptExperimentResult) {
    print_metrics(label, &result.after);
    println!(
        "  qopt_accepted_rewrites={} equivalent_circuits={}",
        result.accepted_rewrites, result.equivalent_circuits
    );
    for rewrite in &result.applied_rewrites {
        println!(
            "  qopt_rewrite={} source_indices={:?} replacement_operations={}",
            rewrite.rule_id, rewrite.source_operation_indices, rewrite.replacement_operation_count
        );
    }
}

fn print_shrink(label: &str, result: &ExperimentResult) {
    print_metrics(label, &result.after);
    println!(
        "  status={:?} termination={:?} oracle_calls={} preserved_probability={:.12} proof_context={:?} proof_catalog={:?} proof_source_revision={:?}",
        result.shrink.status,
        result.shrink.termination_reason,
        result.shrink.oracle_calls,
        result.preserved_probability,
        result.shrink.proof_context_status,
        result.shrink.proof_catalog_revision,
        result.shrink.proof_catalog_source_revision
    );
    for entry in result.shrink.trace.iter().filter(|entry| entry.accepted) {
        println!("  accepted_reduction={:?}", entry.reduction);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let full = build_full_shor_order_finding();
    let compact = build_orbit_encoded_shor_order_finding();

    println!("Shor order finding: N=15, a=2, expected order r=4");
    print_metrics("full-4x4/before", &measure_metrics(&full));
    print_metrics("orbit-3x2/before", &measure_metrics(&compact));

    // Preserve the previously measured QShrink-only path as a control.
    let full_shrink_only = shrink_full_circuit(&full)?;
    print_shrink("full-4x4/qshrink-only", &full_shrink_only);
    let compact_shrink_only = shrink_orbit_encoded_circuit(&compact)?;
    print_shrink("orbit-3x2/qshrink-only", &compact_shrink_only);

    // QOpt is a generic proof-gated optimizer. The QSim oracle independently
    // checks that its extracted circuits preserve each complete statevector.
    let full_qopt = optimize_with_qopt(&full)?;
    print_qopt("full-4x4/after-qopt", &full_qopt);
    let mut full_oracle = ShorPreservationOracle::full(&full)?;
    if full_oracle.evaluate(&full_qopt.circuit) != OracleOutcome::Fail {
        return Err("QOpt output did not preserve the full Shor statevector".into());
    }
    println!(
        "  qopt_qsim_statevector_preserved=true expected_peak_probability={:.12}",
        full_oracle.preserved_probability()
    );
    let full_qopt_shrink = shrink_full_circuit(&full_qopt.circuit)?;
    print_shrink("full-4x4/qopt-then-qshrink", &full_qopt_shrink);

    let compact_qopt = optimize_with_qopt(&compact)?;
    print_qopt("orbit-3x2/after-qopt", &compact_qopt);
    let mut compact_oracle = ShorPreservationOracle::orbit_encoded(&compact)?;
    if compact_oracle.evaluate(&compact_qopt.circuit) != OracleOutcome::Fail {
        return Err("QOpt output did not preserve the orbit-encoded Shor statevector".into());
    }
    println!(
        "  qopt_qsim_statevector_preserved=true expected_peak_probability={:.12}",
        compact_oracle.preserved_probability()
    );
    let compact_qopt_shrink = shrink_orbit_encoded_circuit(&compact_qopt.circuit)?;
    print_shrink("orbit-3x2/qopt-then-qshrink", &compact_qopt_shrink);

    Ok(())
}
