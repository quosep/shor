use quosep_shor_shrink::{
    build_full_shor_order_finding, build_orbit_encoded_shor_order_finding, measure_metrics,
    shrink_full_circuit, shrink_orbit_encoded_circuit, CircuitMetrics,
};

fn print_metrics(label: &str, metrics: &CircuitMetrics) {
    println!(
        "{label}: qubits={} active_qubits={} operations={} gates={} controlled={} two_qubit={} depth={}",
        metrics.declared_qubits, metrics.active_qubits, metrics.operations, metrics.gates,
        metrics.controlled_gates, metrics.two_qubit_gates, metrics.gate_depth
    );
    println!("  gate_distribution={:?}", metrics.gate_distribution);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let full = build_full_shor_order_finding();
    let compact = build_orbit_encoded_shor_order_finding();

    println!("Shor order finding: N=15, a=2, expected order r=4");
    print_metrics("full-4x4/before", &measure_metrics(&full));
    print_metrics("orbit-3x2/before", &measure_metrics(&compact));

    let full_result = shrink_full_circuit(&full)?;
    print_metrics("full-4x4/after", &full_result.after);
    println!(
        "  status={:?} termination={:?} oracle_calls={} preserved_probability={:.12} proof_context={:?} proof_catalog={:?} proof_source_revision={:?}",
        full_result.shrink.status,
        full_result.shrink.termination_reason,
        full_result.shrink.oracle_calls,
        full_result.preserved_probability,
        full_result.shrink.proof_context_status,
        full_result.shrink.proof_catalog_revision,
        full_result.shrink.proof_catalog_source_revision
    );
    for entry in full_result
        .shrink
        .trace
        .iter()
        .filter(|entry| entry.accepted)
    {
        println!("  accepted_reduction={:?}", entry.reduction);
    }

    let compact_result = shrink_orbit_encoded_circuit(&compact)?;
    print_metrics("orbit-3x2/after", &compact_result.after);
    println!(
        "  status={:?} termination={:?} oracle_calls={} preserved_probability={:.12} proof_context={:?} proof_catalog={:?} proof_source_revision={:?}",
        compact_result.shrink.status,
        compact_result.shrink.termination_reason,
        compact_result.shrink.oracle_calls,
        compact_result.preserved_probability,
        compact_result.shrink.proof_context_status,
        compact_result.shrink.proof_catalog_revision,
        compact_result.shrink.proof_catalog_source_revision
    );
    for entry in compact_result
        .shrink
        .trace
        .iter()
        .filter(|entry| entry.accepted)
    {
        println!("  accepted_reduction={:?}", entry.reduction);
    }
    Ok(())
}
