use observatory_domain::{Confidence, EvidenceKind, MetricResult, MetricValue};

use super::{
    ResultContext, base_result, full_coverage, informational_count, informational_percent,
    lower_is_better, not_applicable, observed_evidence, percent_result, ratio, scored_count,
};

pub(super) fn result(context: &ResultContext<'_>) -> Option<MetricResult> {
    let definition = context.definition;
    let source = context.source();
    match definition.id {
        "crypto.cipher_mode_misuse" => Some(scored_count(
            definition,
            source.insecure_cipher_markers,
            lower_is_better(source.insecure_cipher_markers as f64, 0.0, 4.0),
            Confidence::Low,
            "Lexical insecure-primitive marker scan",
            source,
        )),
        "crypto.csprng_entropy" => Some(scored_count(
            definition,
            source.weak_randomness_markers,
            lower_is_better(source.weak_randomness_markers as f64, 0.0, 4.0),
            Confidence::Low,
            "Weak-randomness marker scan",
            source,
        )),
        "crypto.kdf_hardening" if crypto_present(context) => Some(scored_count(
            definition,
            source.hardened_kdf_markers,
            if source.hardened_kdf_markers > 0 { 100.0 } else { 40.0 },
            Confidence::Low,
            "Cryptographic and hardened-KDF marker correlation",
            source,
        )),
        "crypto.memory_zeroization" if crypto_present(context) => Some(observed_evidence(
            scored_count(
                definition,
                source.zeroization_markers,
                if source.zeroization_markers > 0 { 100.0 } else { 40.0 },
                Confidence::Low,
                "Cryptographic and zeroization marker correlation",
                source,
            ),
            EvidenceKind::Heuristic,
            Confidence::Low,
        )),
        "crypto.post_quantum_readiness" => Some(crypto_readiness(context)),
        "assurance.contract_coverage" if context.function_count > 0 => {
            let percent = ratio(source.contract_markers, context.function_count);
            Some(observed_evidence(
                percent_result(
                    definition,
                    percent,
                    percent.min(100.0),
                    Confidence::Low,
                    "Formal contract marker scan",
                    source,
                ),
                EvidenceKind::StaticAnalysis,
                Confidence::Low,
            ))
        }
        "assurance.invariant_density" => Some(observed_evidence(
            informational_percent(
                definition,
                ratio(source.invariant_markers, context.source_lines),
                Confidence::Low,
                "Invariant marker scan",
                source,
            ),
            EvidenceKind::StaticAnalysis,
            Confidence::Low,
        )),
        "assurance.ghost_code_ratio" => Some(observed_evidence(
            informational_percent(
                definition,
                ratio(source.ghost_markers, context.source_lines),
                Confidence::Low,
                "Ghost and proof-code marker scan",
                source,
            ),
            EvidenceKind::StaticAnalysis,
            Confidence::Low,
        )),
        "assurance.solver_integration" => context
            .facts
            .validations
            .summary(super::super::validation_facts::ValidationKind::FormalVerification)
            .map(|summary| {
                full_coverage(informational_count(
                    definition,
                    summary.total,
                    Confidence::Medium,
                    "Formal validation receipt inventory",
                    source,
                ))
            }),
        "assurance.spec_code_refinement" if source.spec_refinement_markers > 0 => {
            Some(observed_evidence(
                base_result(
                    definition,
                    MetricValue::Count(source.spec_refinement_markers as u64),
                    None,
                    Confidence::Low,
                    "Refinement marker inventory",
                    source,
                ),
                EvidenceKind::Heuristic,
                Confidence::Low,
            ))
        }
        "supply_chain.sbom_slsa" => Some(artifact_presence(
            context,
            context.facts.repository.has_sbom,
            "SBOM",
        )),
        "supply_chain.attestation_signatures" => Some(artifact_presence(
            context,
            context.facts.repository.has_attestation,
            "attestation or provenance",
        )),
        _ => None,
    }
}

fn crypto_present(context: &ResultContext<'_>) -> bool {
    let source = context.source();
    source.classical_crypto_markers + source.post_quantum_markers > 0
}

fn crypto_readiness(context: &ResultContext<'_>) -> MetricResult {
    let definition = context.definition;
    let source = context.source();
    let total = source.classical_crypto_markers + source.post_quantum_markers;
    if total == 0 {
        return not_applicable(
            definition,
            "No recognized cryptographic primitive markers were found in this scope.",
            "Crypto marker inventory",
            source,
        );
    }
    let readiness = ratio(source.post_quantum_markers, total);
    percent_result(
        definition,
        readiness,
        readiness,
        Confidence::Low,
        "Classical and post-quantum marker inventory",
        source,
    )
}


fn artifact_presence(
    context: &ResultContext<'_>,
    present: bool,
    artifact_name: &str,
) -> MetricResult {
    let mut result = full_coverage(base_result(
        context.definition,
        MetricValue::Boolean(present),
        None,
        Confidence::Medium,
        "Repository artifact inventory",
        context.source(),
    ));
    result.limitations.push(format!(
        "Presence of a {artifact_name} artifact does not verify its completeness, signature, provenance, or assurance level.",
    ));
    result
}
