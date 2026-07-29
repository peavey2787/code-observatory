use std::collections::{BTreeMap, BTreeSet};

use observatory_domain::{ProjectSnapshot, ValidationStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ValidationKind {
    PatternSast,
    DependencySecurity,
    LicenseCompliance,
    PropertyTesting,
    MutationTesting,
    ReproducibleBuild,
    HermeticBuild,
    AttestationVerification,
    MemorySafety,
    RustCompiler,
    FormalVerification,
    ModelChecking,
    Refinement,
}

#[derive(Debug, Clone, Default)]
pub(super) struct ValidationSummary {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub timed_out: usize,
    pub unavailable: usize,
    pub reported_percent: Option<f64>,
}

impl ValidationSummary {
    #[must_use]
    pub fn completion_percent(&self) -> Option<f64> {
        (self.total > 0).then(|| self.passed as f64 / self.total as f64 * 100.0)
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct ValidationFacts {
    summaries: BTreeMap<ValidationKind, ValidationSummary>,
    pub repeated_run_names: usize,
    pub inconsistent_run_names: usize,
}

impl ValidationFacts {
    pub fn collect(snapshot: &ProjectSnapshot) -> Self {
        let mut facts = Self::default();
        let mut statuses_by_name = BTreeMap::<String, BTreeSet<&'static str>>::new();
        let mut counts_by_name = BTreeMap::<String, usize>::new();
        for run in &snapshot.validation_runs {
            let lowered = run.name.to_ascii_lowercase();
            *counts_by_name.entry(lowered.clone()).or_default() += 1;
            statuses_by_name
                .entry(lowered.clone())
                .or_default()
                .insert(status_key(run.status));
            for kind in classify(&lowered) {
                facts.record(kind, run.status, &run.output);
            }
        }
        facts.repeated_run_names = counts_by_name
            .values()
            .filter(|count| **count > 1)
            .count();
        facts.inconsistent_run_names = statuses_by_name
            .values()
            .filter(|statuses| statuses.len() > 1)
            .count();
        facts
    }

    #[must_use]
    pub fn summary(&self, kind: ValidationKind) -> Option<&ValidationSummary> {
        self.summaries.get(&kind)
    }

    fn record(&mut self, kind: ValidationKind, status: ValidationStatus, output: &str) {
        let summary = self.summaries.entry(kind).or_default();
        summary.total = summary.total.saturating_add(1);
        match status {
            ValidationStatus::Passed => summary.passed = summary.passed.saturating_add(1),
            ValidationStatus::Failed => summary.failed = summary.failed.saturating_add(1),
            ValidationStatus::TimedOut => {
                summary.timed_out = summary.timed_out.saturating_add(1);
            }
            ValidationStatus::Unavailable => {
                summary.unavailable = summary.unavailable.saturating_add(1);
            }
        }
        if kind == ValidationKind::MutationTesting {
            summary.reported_percent = mutation_score(output).or(summary.reported_percent);
        }
    }
}

fn classify(name: &str) -> Vec<ValidationKind> {
    let mut kinds = Vec::new();
    push_if(
        &mut kinds,
        ValidationKind::PatternSast,
        contains_any(name, &["semgrep", "codeql", "sast", "security scan"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::DependencySecurity,
        contains_any(name, &["cargo audit", "dependency audit", "cve", "vulnerability"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::LicenseCompliance,
        contains_any(name, &["license", "cargo deny"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::PropertyTesting,
        contains_any(name, &["fuzz", "quickcheck", "proptest", "property test"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::MutationTesting,
        contains_any(name, &["mutation", "mutant"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::ReproducibleBuild,
        contains_any(name, &["reproducible", "repro build"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::HermeticBuild,
        contains_any(name, &["hermetic", "offline build", "network isolation"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::AttestationVerification,
        contains_any(name, &["cosign", "sigstore", "in-toto", "attestation verify"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::MemorySafety,
        contains_any(name, &["miri", "asan", "address sanitizer", "valgrind"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::RustCompiler,
        contains_any(name, &["cargo check", "cargo clippy", "rustc", "compiler"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::FormalVerification,
        contains_any(name, &["verus", "dafny", "coq", "isabelle", "lean", "spark", "easycrypt"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::ModelChecking,
        contains_any(name, &["kani", "crux", "cbmc", "model check", "model-check"]),
    );
    push_if(
        &mut kinds,
        ValidationKind::Refinement,
        contains_any(name, &["refinement", "spec-to-code", "spec to code"]),
    );
    kinds
}

fn push_if(kinds: &mut Vec<ValidationKind>, kind: ValidationKind, condition: bool) {
    if condition {
        kinds.push(kind);
    }
}

fn contains_any(value: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| value.contains(pattern))
}

fn status_key(status: ValidationStatus) -> &'static str {
    match status {
        ValidationStatus::Passed => "passed",
        ValidationStatus::Failed => "failed",
        ValidationStatus::TimedOut => "timed_out",
        ValidationStatus::Unavailable => "unavailable",
    }
}

fn mutation_score(output: &str) -> Option<f64> {
    output.lines().find_map(|line| {
        let lowered = line.to_ascii_lowercase();
        if !lowered.contains("mutation") && !lowered.contains("mutant") {
            return None;
        }
        parse_percent(line)
    })
}

fn parse_percent(line: &str) -> Option<f64> {
    let percent_index = line.find('%')?;
    let prefix = &line[..percent_index];
    let number = prefix
        .split(|character: char| !character.is_ascii_digit() && character != '.')
        .filter(|value| !value.is_empty())
        .next_back()?;
    number.parse::<f64>().ok().map(|value| value.clamp(0.0, 100.0))
}

#[cfg(test)]
mod tests {
    use super::parse_percent;

    #[test]
    fn parses_trailing_percentage() {
        assert_eq!(parse_percent("mutation score: 83.5%"), Some(83.5));
    }
}
