use observatory_domain::{Confidence, EvidenceKind, MetricResult, MetricValue};

use super::{
    ResultContext, base_result, full_coverage, observed_evidence, percent_result,
};
use super::super::validation_facts::ValidationKind;

pub(super) fn result(context: &ResultContext<'_>) -> Option<MetricResult> {
    let definition = context.definition;
    let source = context.source();
    match definition.id {
        "security.pattern_vulnerabilities" => receipt_score(
            context,
            ValidationKind::PatternSast,
            "SAST validation receipts",
        ),
        "security.dependency_cves" => receipt_score(
            context,
            ValidationKind::DependencySecurity,
            "Dependency vulnerability validation receipts",
        ),
        "supply_chain.license_compliance" => receipt_score(
            context,
            ValidationKind::LicenseCompliance,
            "License validation receipts",
        ),
        "testing.property_oracles" => receipt_score(
            context,
            ValidationKind::PropertyTesting,
            "Property and fuzz validation receipts",
        ),
        "testing.mutation_score" => {
            let summary = context
                .facts
                .validations
                .summary(ValidationKind::MutationTesting)?;
            summary.reported_percent.map(|score| {
                full_coverage(percent_result(
                    definition,
                    score,
                    score,
                    Confidence::Medium,
                    "Mutation-testing report",
                    source,
                ))
            })
        }
        "testing.flakiness_isolation" if context.facts.validations.repeated_run_names > 0 => {
            let inconsistent = context.facts.validations.inconsistent_run_names;
            let repeated = context.facts.validations.repeated_run_names;
            let consistency = 100.0 - inconsistent as f64 / repeated as f64 * 100.0;
            Some(full_coverage(base_result(
                definition,
                MetricValue::Ratio {
                    numerator: repeated.saturating_sub(inconsistent) as u64,
                    denominator: repeated as u64,
                },
                Some(consistency.clamp(0.0, 100.0)),
                Confidence::Medium,
                "Repeated validation-run comparison",
                source,
            )))
        }
        "supply_chain.reproducible_build" => receipt_score(
            context,
            ValidationKind::ReproducibleBuild,
            "Reproducible-build validation receipts",
        ),
        "supply_chain.hermetic_build" => receipt_score(
            context,
            ValidationKind::HermeticBuild,
            "Hermetic-build validation receipts",
        ),
        "supply_chain.attestation_signatures" => receipt_score(
            context,
            ValidationKind::AttestationVerification,
            "Attestation verification receipts",
        ),
        "security.memory_corruption" => receipt_score(
            context,
            ValidationKind::MemorySafety,
            "Memory-safety validation receipts",
        ),
        "language.rust_lifetimes_aliasing" => receipt_score(
            context,
            ValidationKind::RustCompiler,
            "Rust compiler and lint validation receipts",
        ),
        "assurance.proof_discharge" => formal_receipt_inventory(
            context,
            ValidationKind::FormalVerification,
            "Formal-verification receipts",
        ),
        "assurance.model_checking_depth" => formal_receipt_inventory(
            context,
            ValidationKind::ModelChecking,
            "Model-checking receipts",
        ),
        "assurance.spec_code_refinement" => formal_receipt_inventory(
            context,
            ValidationKind::Refinement,
            "Refinement validation receipts",
        ),
        _ => None,
    }
}

fn formal_receipt_inventory(
    context: &ResultContext<'_>,
    kind: ValidationKind,
    provider: &str,
) -> Option<MetricResult> {
    let summary = context.facts.validations.summary(kind)?;
    let mut result = full_coverage(observed_evidence(
        base_result(
            context.definition,
            MetricValue::Ratio {
                numerator: summary.passed as u64,
                denominator: summary.total as u64,
            },
            None,
            Confidence::Medium,
            provider,
            context.source(),
        ),
        EvidenceKind::ExternalTool,
        Confidence::Medium,
    ));
    result.limitations.push(format!(
        "{} failed, {} timed out, and {} were unavailable.",
        summary.failed, summary.timed_out, summary.unavailable,
    ));
    result.limitations.push(
        "This is an inventory of external validation runs. It does not discharge a formal metric until a dedicated adapter binds tool identity, exact source, obligations, and receipts."
            .to_owned(),
    );
    Some(result)
}

fn receipt_score(
    context: &ResultContext<'_>,
    kind: ValidationKind,
    provider: &str,
) -> Option<MetricResult> {
    let summary = context.facts.validations.summary(kind)?;
    let score = summary.completion_percent()?;
    let mut result = full_coverage(base_result(
        context.definition,
        MetricValue::Ratio {
            numerator: summary.passed as u64,
            denominator: summary.total as u64,
        },
        Some(score),
        Confidence::Medium,
        provider,
        context.source(),
    ));
    result.limitations.push(format!(
        "{} failed, {} timed out, and {} were unavailable.",
        summary.failed, summary.timed_out, summary.unavailable,
    ));
    result.limitations.push(
        "Receipt source binding and tool identity must be supplied by the producing adapter before this is treated as high-assurance evidence."
            .to_owned(),
    );
    Some(result)
}

