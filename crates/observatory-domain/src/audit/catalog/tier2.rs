use super::{
    AGGREGATE_SCOPES, AggregationPolicy, CODE_SCOPES, EvidenceKind, ExecutionTier,
    FILE_UP_SCOPES, MetricDefinition, MetricMaturity, PresentationLevel, REPOSITORY_ONLY,
};

pub(super) fn definitions() -> Vec<MetricDefinition> {
    let tier = ExecutionTier::Deep;
    let deep = PresentationLevel::Deep;
    vec![
        m("modularity.weighted_methods_per_class", "Weighted methods per class", "Sum of method complexity across each class or type.", "Modularity", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Distribution, false, 0.6),
        m("modularity.inheritance_depth", "Depth of inheritance tree", "Maximum inheritance depth for class hierarchies.", "Modularity", tier, deep, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Planned, AggregationPolicy::Maximum, false, 0.5),
        m("modularity.number_of_children", "Number of children", "Subclass or implementation breadth per type.", "Modularity", tier, deep, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Planned, AggregationPolicy::Distribution, false, 0.4),
        m("modularity.coupling_between_objects", "Coupling between object classes", "Direct type dependencies across object boundaries.", "Modularity", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::GraphDerived, false, 0.8),
        m("modularity.response_for_class", "Response for a class", "Methods potentially executed in response to messages sent to a class.", "Modularity", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Distribution, false, 0.5),
        m("modularity.lcom4", "Lack of cohesion in methods", "Disconnected method and instance-field groups within a type.", "Modularity", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 0.7),
        m("architecture.afferent_coupling", "Afferent coupling", "Incoming dependencies from external modules.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, true, 0.8),
        m("architecture.efferent_coupling", "Efferent coupling", "Outgoing dependencies to external modules.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, true, 0.8),
        m("architecture.instability", "Instability", "Efferent coupling divided by total afferent and efferent coupling.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, true, 0.7),
        m("architecture.abstractness", "Abstractness", "Abstract traits or interfaces relative to concrete types.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::RatioFromTotals, false, 0.5),
        m("architecture.distance_main_sequence", "Distance from main sequence", "Distance from the balance between abstraction and instability.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, false, 0.6),
        m("duplication.type1", "Type-1 exact clones", "Code fragments identical after whitespace and comment normalization.", "Duplication", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Sum, true, 0.7),
        m("duplication.type2", "Type-2 lexical clones", "Structurally identical code with renamed variables or types.", "Duplication", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.7),
        m("duplication.type3", "Type-3 gapped clones", "Structurally similar fragments with inserted, removed, or modified statements.", "Duplication", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.6),
        m("duplication.type4", "Type-4 semantic clones", "Different syntax implementing equivalent computation.", "Duplication", tier, deep, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.3),
        m("duplication.lines_ratio", "Duplicated lines ratio", "Duplicated source lines divided by total source lines.", "Duplication", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Stable, AggregationPolicy::RatioFromTotals, true, 1.0),
        m("concurrency.async_density", "Async and primitive density", "Async functions and synchronization primitives relative to source size.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.5),
        m("concurrency.blocking_async_calls", "Blocking calls in async code", "Synchronous I/O or blocking operations inside asynchronous runtimes.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::Sum, true, 0.9),
        m("concurrency.data_race_hazards", "Data race and lock-order hazards", "Potential races and inconsistent lock acquisition orders.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, true, 1.0),
        m("concurrency.atomicity_violations", "Atomicity violations", "Check-then-act and related non-atomic state transitions.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.9),
        m("memory.unsafe_density", "Unsafe code density", "Unsafe blocks or operations relative to total source lines.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Experimental, AggregationPolicy::RatioFromTotals, true, 1.0),
        m("memory.allocation_hotspots", "Allocation hotspots", "High-frequency allocations in loops and critical paths.", "Concurrency and memory", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::WorstChild, false, 0.7),
        m("testing.mutation_score", "Mutation coverage", "Percentage of injected mutants killed by the test suite.", "Testing and reliability", tier, deep, FILE_UP_SCOPES, EvidenceKind::DynamicTest, MetricMaturity::Experimental, AggregationPolicy::RatioFromTotals, false, 1.0),
        m("testing.property_oracles", "Property-based test oracles", "Invariant and fuzz-test coverage and pass status.", "Testing and reliability", tier, deep, FILE_UP_SCOPES, EvidenceKind::DynamicTest, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 0.8),
        m("testing.flakiness_isolation", "Test flakiness and isolation", "Non-determinism, ordering dependencies, global-state leakage, and teardown quality.", "Testing and reliability", tier, deep, REPOSITORY_ONLY, EvidenceKind::DynamicTest, MetricMaturity::Experimental, AggregationPolicy::Custom, false, 0.8),
        m("performance.algorithmic_complexity", "Algorithmic complexity estimation", "Potential quadratic, cubic, or exponential iteration structures.", "Static performance", tier, deep, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Heuristic, AggregationPolicy::WorstChild, false, 0.5),
        m("performance.n_plus_one", "N+1 query detection", "Repeated database or I/O operations inside loops.", "Static performance", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::Sum, false, 0.8),
        m("performance.io_hygiene", "Resource and I/O hygiene", "Unbuffered I/O and repeated string allocation in loops.", "Static performance", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::Sum, false, 0.6),
        m("architecture.cyclic_dependencies", "Cyclic dependency index", "Circular package, module, or file dependencies.", "Architecture", tier, deep, AGGREGATE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, true, 1.0),
        m("architecture.layer_violations", "Layer violation count", "Calls or dependencies that cross configured architectural boundaries.", "Architecture", tier, deep, AGGREGATE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Sum, true, 1.0),
        m("architecture.public_api_surface", "Public and private API surface", "Exported symbols relative to hidden implementation symbols.", "Architecture", tier, deep, FILE_UP_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Stable, AggregationPolicy::RatioFromTotals, true, 0.6),
        m("security.interprocedural_taint", "Interprocedural taint analysis", "Untrusted inputs reaching SQL, command, path, and execution sinks.", "Security and privacy", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Sum, true, 1.0),
        m("security.memory_corruption", "Memory corruption scanning", "Potential use-after-free, double-free, overflow, and dangling references.", "Security and privacy", tier, deep, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::WorstChild, true, 1.0),
        m("privacy.telemetry_tracking", "Telemetry and privacy tracking", "PII flow, consent markers, and anonymization boundary checks.", "Security and privacy", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::GraphDerived, false, 0.8),
        m("privacy.non_interference", "Information-flow non-interference", "Checks that secret or high-security data cannot reach public outputs.", "Security and privacy", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::GraphDerived, false, 1.0),
        m("supply_chain.reproducible_build", "Reproducible builds score", "Byte-for-byte reproducibility across deterministic build runs.", "Supply chain", tier, deep, REPOSITORY_ONLY, EvidenceKind::DynamicTest, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, false, 0.9),
        m("supply_chain.hermetic_build", "Hermetic build verification", "Absence of undeclared network and environment dependencies during builds.", "Supply chain", tier, deep, REPOSITORY_ONLY, EvidenceKind::Attestation, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, false, 0.9),
        m("supply_chain.attestation_signatures", "Build attestation and signatures", "Coverage of artifact signatures and provenance attestations.", "Supply chain", tier, deep, REPOSITORY_ONLY, EvidenceKind::Attestation, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, false, 0.8),
        m("supply_chain.sbom_slsa", "SBOM depth and SLSA level", "SBOM completeness and supply-chain assurance level.", "Supply chain", tier, deep, REPOSITORY_ONLY, EvidenceKind::Attestation, MetricMaturity::Experimental, AggregationPolicy::Custom, false, 0.8),
        m("observability.log_tracing_quality", "Log and tracing quality", "Structured fields, context propagation, and span coverage.", "Observability and risk", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.5),
        m("risk.blast_radius", "Blast radius score", "Impact potential derived from coupling, complexity, and security exposure.", "Observability and risk", tier, deep, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, true, 1.0),
        m("risk.attack_surface", "Overall attack surface index", "Combined API exposure, input sinks, and cryptographic operations.", "Observability and risk", tier, deep, AGGREGATE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::GraphDerived, false, 1.0),
    ]
}

#[allow(clippy::too_many_arguments)]
const fn m(
    id: &'static str, name: &'static str, description: &'static str,
    category: &'static str, tier: ExecutionTier, presentation: PresentationLevel,
    scopes: &'static [super::AuditScopeKind], evidence: EvidenceKind,
    maturity: MetricMaturity, aggregation: AggregationPolicy,
    default_enabled: bool, default_weight: f64,
) -> MetricDefinition {
    MetricDefinition { id, name, description, category, tier, presentation, scopes, evidence, maturity, aggregation, default_enabled, default_weight }
}
