use super::{
    AggregationPolicy, CODE_SCOPES, EvidenceKind, ExecutionTier, FILE_UP_SCOPES,
    MetricDefinition, MetricMaturity, PresentationLevel, REPOSITORY_ONLY,
};

pub(super) fn definitions() -> Vec<MetricDefinition> {
    let tier = ExecutionTier::HighAssurance;
    let assurance = PresentationLevel::Assurance;
    vec![
        m("crypto.secret_dependent_branching", "Secret-dependent branching", "Branches or jumps conditioned on secret values.", "Side-channel resistance", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.secret_memory_access", "Secret-dependent memory access", "Table or array access indexed by secret-derived values.", "Side-channel resistance", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.variable_time_operations", "Variable-time operations", "Potentially variable-time comparisons, arithmetic, and library calls.", "Side-channel resistance", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.cipher_mode_misuse", "Cipher mode and padding misuse", "Insecure modes, missing authentication, and unsafe padding choices.", "Cryptographic correctness", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::Sum, false, 1.0),
        m("crypto.nonce_management", "Nonce and IV management", "Reuse, static values, and invalid nonce lifecycle handling.", "Cryptographic correctness", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.curve_parameters", "Curve and parameter selection", "Weak elliptic curves, groups, or key-size parameters.", "Cryptographic correctness", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.deterministic_signatures", "Deterministic signatures and domain separation", "Deterministic nonce generation and explicit signing contexts.", "Cryptographic correctness", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.csprng_entropy", "CSPRNG entropy and seeding", "Secure randomness sources and valid seed lifecycle.", "Randomness and key lifecycle", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.kdf_hardening", "Key derivation hardening", "Use of hardened KDFs and correct parameters.", "Randomness and key lifecycle", tier, assurance, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.memory_zeroization", "Memory zeroization", "Evidence that sensitive data is erased when no longer needed.", "Randomness and key lifecycle", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Heuristic, AggregationPolicy::WorstChild, false, 1.0),
        m("crypto.forward_secrecy", "Forward secrecy and protocol state machines", "Ephemeral exchange, downgrade resistance, and complete protocol states.", "Randomness and key lifecycle", tier, assurance, FILE_UP_SCOPES, EvidenceKind::ManualReview, MetricMaturity::Planned, AggregationPolicy::Custom, false, 1.0),
        m("crypto.post_quantum_readiness", "Post-quantum readiness", "Classical, hybrid, and post-quantum primitive usage.", "Randomness and key lifecycle", tier, assurance, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.6),
        m("assurance.contract_coverage", "Contract coverage", "Functions with formal preconditions, postconditions, and frame conditions.", "Formal assurance", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 1.0),
        m("assurance.invariant_density", "Invariant density", "Loop, recursion, state, and data-structure invariants relative to code size.", "Formal assurance", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.8),
        m("assurance.ghost_code_ratio", "Ghost code ratio", "Proof-only code relative to executable source lines.", "Formal assurance", tier, assurance, CODE_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.5),
        m("assurance.proof_discharge", "Proof obligation discharge rate", "Verification conditions solved by automated or interactive provers.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::RatioFromTotals, false, 1.0),
        m("assurance.inductive_validity_cores", "Inductive validity cores", "Minimal axioms and assumptions required for successful proofs.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.8),
        m("assurance.vacuity_checks", "Proof vacuity checks", "Checks that proofs do not succeed through contradictory or trivial premises.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("assurance.proof_effort_ratio", "Proof effort ratio", "Proof source lines relative to executable source lines.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Planned, AggregationPolicy::RatioFromTotals, false, 0.4),
        m("assurance.proof_maintenance", "Proof maintenance burden", "Proof breakage frequency relative to implementation refactoring.", "Formal assurance", tier, assurance, REPOSITORY_ONLY, EvidenceKind::ExactMeasurement, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.5),
        m("assurance.model_checking_depth", "Model checking depth", "Explored state space, temporal assertions, and bounded limits.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.9),
        m("assurance.spec_code_refinement", "Spec-to-code refinement integrity", "Evidence that executable behavior refines an independent specification.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("assurance.liveness_termination", "Liveness and termination", "Termination variants plus deadlock and livelock freedom.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("assurance.undefined_behavior_freedom", "Undefined-behavior freedom", "Mathematical evidence excluding memory-safety errors, overflow, and data races.", "Formal assurance", tier, assurance, FILE_UP_SCOPES, EvidenceKind::FormalProof, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 1.0),
        m("assurance.solver_integration", "Solver integration", "Configured SMT, SAT, and interactive proof tools with captured identities.", "Assurance tooling", tier, assurance, REPOSITORY_ONLY, EvidenceKind::ExternalTool, MetricMaturity::Experimental, AggregationPolicy::NotAggregatable, false, 0.0),
        m("assurance.human_audit_gates", "Human-in-the-loop audit gates", "Manual review requirements for unresolved, timed-out, or expert-only obligations.", "Assurance tooling", tier, assurance, REPOSITORY_ONLY, EvidenceKind::ManualReview, MetricMaturity::Planned, AggregationPolicy::NotAggregatable, false, 0.0),
        m("language.rust_lifetimes_aliasing", "Rust lifetime and aliasing statistics", "Borrowing, lifetime, unsafe-boundary, and macro-expansion evidence.", "Language plugins", tier, assurance, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Experimental, AggregationPolicy::Custom, false, 0.5),
        m("language.cpp_pointer_raii", "C and C++ pointer and RAII inspection", "Manual pointer arithmetic, lifetime rules, and RAII enforcement.", "Language plugins", tier, assurance, CODE_SCOPES, EvidenceKind::ExternalTool, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.5),
        m("language.jvm_clr_runtime", "JVM and CLR runtime inspection", "Bytecode verification, allocation pressure, and reflection boundaries.", "Language plugins", tier, assurance, CODE_SCOPES, EvidenceKind::ExternalTool, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.5),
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
