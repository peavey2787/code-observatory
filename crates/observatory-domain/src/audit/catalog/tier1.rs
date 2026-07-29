use super::{
    AggregationPolicy, CODE_SCOPES, EvidenceKind, ExecutionTier, FILE_UP_SCOPES,
    MetricDefinition, MetricMaturity, PresentationLevel, REPOSITORY_ONLY,
};

pub(super) fn definitions() -> Vec<MetricDefinition> {
    let tier = ExecutionTier::Fast;
    let core = PresentationLevel::Core;
    vec![
        m("size.physical_loc", "Physical lines of code", "All physical lines in the selected source scope.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.source_loc", "Source lines of code", "Executable or logical source lines excluding blanks and comments.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.comment_lines", "Comment lines", "Lines containing source comments.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.blank_lines", "Blank lines", "Whitespace-only or empty source lines.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.comment_to_code_ratio", "Comment-to-code ratio", "Comment lines divided by source lines.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::RatioFromTotals, true, 0.2),
        m("size.file_count", "File count", "Number of physical files in the selected scope.", "Size and scale", tier, core, FILE_UP_SCOPES, EvidenceKind::ExactMeasurement, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.type_count", "Type count", "Classes, structs, traits, interfaces, enums, and aliases.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.function_count", "Function and method count", "Functions and methods declared in the selected scope.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Stable, AggregationPolicy::Sum, true, 0.0),
        m("size.average_method_length", "Average method length", "Average source-line length of functions and methods.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Stable, AggregationPolicy::WeightedMeanBySourceLines, true, 0.3),
        m("size.maximum_method_length", "Maximum method length", "Largest function or method by source lines.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Stable, AggregationPolicy::Maximum, true, 0.4),
        m("size.parameter_count", "Function parameter count", "Average and maximum parameters per function.", "Size and scale", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Planned, AggregationPolicy::Distribution, false, 0.3),
        m("complexity.cyclomatic", "Cyclomatic complexity", "Independent control-flow paths through functions and methods.", "Control flow and cognition", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Stable, AggregationPolicy::Distribution, true, 1.0),
        m("complexity.cognitive", "Cognitive complexity", "Human comprehension cost from nesting, jumps, and control-flow breaks.", "Control flow and cognition", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Distribution, true, 1.0),
        m("complexity.npath", "N-path complexity", "Estimated number of execution paths through a function.", "Control flow and cognition", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::Maximum, false, 0.7),
        m("complexity.maximum_nesting", "Maximum nesting depth", "Deepest control-flow or block nesting level.", "Control flow and cognition", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Maximum, true, 0.8),
        m("smells.classical", "Classical code smells", "Blob objects, feature envy, data clumps, primitive obsession, refused bequest, and shotgun surgery.", "Code smells and errors", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.7),
        m("errors.swallowed_exceptions", "Swallowed exceptions and catch-alls", "Bare catches, wildcard catches, and unchecked unwrap or expect usage.", "Code smells and errors", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Sum, true, 0.8),
        m("errors.panic_abort_density", "Panic and abort density", "Unrecoverable transitions relative to source size.", "Code smells and errors", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::RatioFromTotals, true, 0.8),
        m("errors.silent_failures", "Silent failures", "Failure paths returning defaults or null values without reporting the error.", "Code smells and errors", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.7),
        m("errors.resource_leak_risk", "Resource leak risk", "Potentially unmanaged handles, streams, or resources.", "Code smells and errors", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::WorstChild, false, 0.8),
        m("maintainability.index", "Maintainability index", "Composite maintainability score combining complexity, volume, and size.", "Maintainability and debt", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::WeightedMeanBySourceLines, true, 1.0),
        m("maintainability.sqale", "SQALE rating and debt hours", "Estimated remediation effort and A-to-E technical-debt grade.", "Maintainability and debt", tier, core, FILE_UP_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.8),
        m("security.pattern_vulnerabilities", "Pattern-based vulnerabilities", "Fast OWASP and CWE-oriented static rules.", "Security and dependencies", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Sum, true, 1.0),
        m("security.dependency_cves", "Known dependency vulnerabilities", "Known CVEs and advisories in direct dependencies.", "Security and dependencies", tier, core, FILE_UP_SCOPES, EvidenceKind::ExternalTool, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 1.0),
        m("security.secret_leakage", "High-entropy secret leakage", "Potential API keys, private keys, certificates, and tokens.", "Security and dependencies", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Heuristic, AggregationPolicy::Sum, true, 1.0),
        m("supply_chain.license_compliance", "License compliance", "Restrictive, missing, or conflicting dependency licenses.", "Security and dependencies", tier, core, FILE_UP_SCOPES, EvidenceKind::ExternalTool, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 0.8),
        m("ai.hallucination_markers", "AI-generated code signals", "Dead imports, generic comments, inconsistent confidence, and nonexistent API calls.", "AI and LLM signals", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Sum, false, 0.2),
        m("ai.training_data_leakage", "Training-data leakage risk", "Potential verbatim matches to public corpora or boilerplate sources.", "AI and LLM signals", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Planned, AggregationPolicy::Custom, false, 0.2),
        m("i18n.hardcoded_string_ratio", "Hardcoded string ratio", "User-facing literals relative to localized key usage.", "Internationalization and accessibility", tier, core, CODE_SCOPES, EvidenceKind::Heuristic, MetricMaturity::Heuristic, AggregationPolicy::RatioFromTotals, false, 0.4),
        m("i18n.key_coverage", "Internationalization key coverage", "UI endpoints connected to valid translation keys.", "Internationalization and accessibility", tier, core, FILE_UP_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Planned, AggregationPolicy::RatioFromTotals, false, 0.5),
        m("hygiene.doc_density", "Documentation density", "Public types and functions with documentation comments.", "Repository hygiene", tier, core, CODE_SCOPES, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::RatioFromTotals, true, 0.5),
        m("hygiene.dead_code", "Dead and unreachable code", "Unused functions, branches, and methods.", "Repository hygiene", tier, core, CODE_SCOPES, EvidenceKind::CompilerDerived, MetricMaturity::Planned, AggregationPolicy::Sum, true, 0.7),
        m("hygiene.configuration_drift", "Configuration drift", "Mismatched language, toolchain, container, or build definitions.", "Repository hygiene", tier, core, REPOSITORY_ONLY, EvidenceKind::StaticAnalysis, MetricMaturity::Experimental, AggregationPolicy::Custom, true, 0.6),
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
