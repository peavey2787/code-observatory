use observatory_config::ObservatoryConfig;
use observatory_domain::{Alert, AlertCode, Evidence, ProjectSnapshot, Severity, SymbolKind};

pub(crate) fn evaluate(snapshot: &ProjectSnapshot, config: &ObservatoryConfig) -> Vec<Alert> {
    let mut alerts = Vec::new();
    for file in &snapshot.files {
        let extension = file.relative_path.extension().and_then(|value| value.to_str());
        let max_lines = config.max_file_lines_for_extension(extension);
        if file.total_lines > max_lines {
            alerts.push(file_alert(
                Severity::Warning,
                AlertCode::FileTooLarge,
                "File exceeds line limit",
                format!("{} has {} lines; the configured maximum is {max_lines}.", file.relative_path.display(), file.total_lines),
                file,
                file.total_lines,
                max_lines,
            ));
        }
        if file.function_count > config.basic.max_functions_per_file {
            alerts.push(file_alert(
                Severity::Warning,
                AlertCode::TooManyFunctions,
                "File has too many functions",
                format!(
                    "{} contains {} functions or methods; the configured maximum is {}.",
                    file.relative_path.display(),
                    file.function_count,
                    config.basic.max_functions_per_file
                ),
                file,
                file.function_count,
                config.basic.max_functions_per_file,
            ));
        }
        if file.readability_score < f32::from(config.basic.minimum_readability_score) {
            alerts.push(file_alert(
                Severity::Warning,
                AlertCode::ReadabilityBelowMinimum,
                "Readability score is below target",
                format!(
                    "{} scored {:.1}; the configured minimum is {}.",
                    file.relative_path.display(),
                    file.readability_score,
                    config.basic.minimum_readability_score
                ),
                file,
                file.readability_score.round() as usize,
                usize::from(config.basic.minimum_readability_score),
            ));
        }
        if file.duplication_percent > config.basic.maximum_duplication_percent {
            alerts.push(Alert {
                severity: Severity::Warning,
                code: AlertCode::DuplicationExceeded,
                title: "Duplication exceeds limit".to_owned(),
                message: format!(
                    "{} has an estimated {:.1}% duplicated shingle ratio; the configured maximum is {:.1}%.",
                    file.relative_path.display(), file.duplication_percent, config.basic.maximum_duplication_percent
                ),
                evidence: Evidence {
                    file_id: Some(file.id.clone()),
                    symbol_id: None,
                    path: Some(file.relative_path.clone()),
                    range: None,
                    observed: Some(format!("{:.1}%", file.duplication_percent)),
                    expected: Some(format!("≤ {:.1}%", config.basic.maximum_duplication_percent)),
                },
            });
        }
        if file.parse_error_count > 0 {
            alerts.push(file_alert(
                Severity::Info,
                AlertCode::ParseErrors,
                "Parser reported syntax gaps",
                format!(
                    "{} contains {} Tree-sitter error or missing nodes. The file may be incomplete while an agent is editing it.",
                    file.relative_path.display(), file.parse_error_count
                ),
                file,
                file.parse_error_count,
                0,
            ));
        }
    }

    for symbol in snapshot.symbols.iter().filter(|symbol| {
        matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method)
    }) {
        if symbol.line_count > config.basic.max_function_lines {
            alerts.push(Alert {
                severity: Severity::Warning,
                code: AlertCode::FunctionTooLarge,
                title: "Function exceeds line limit".to_owned(),
                message: format!(
                    "{} spans {} lines; the configured maximum is {}.",
                    symbol.qualified_name, symbol.line_count, config.basic.max_function_lines
                ),
                evidence: Evidence {
                    file_id: Some(symbol.file_id.clone()),
                    symbol_id: Some(symbol.id.clone()),
                    path: snapshot.file(&symbol.file_id).map(|file| file.relative_path.clone()),
                    range: Some(symbol.range),
                    observed: Some(symbol.line_count.to_string()),
                    expected: Some(format!("≤ {}", config.basic.max_function_lines)),
                },
            });
        }
        let extension = snapshot
            .file(&symbol.file_id)
            .and_then(|file| file.relative_path.extension())
            .and_then(|value| value.to_str());
        let maximum = config.max_complexity_for_extension(extension);
        if symbol.complexity > maximum {
            alerts.push(Alert {
                severity: Severity::Error,
                code: AlertCode::ComplexityExceeded,
                title: "Complexity exceeds limit".to_owned(),
                message: format!(
                    "{} has estimated cyclomatic complexity {}; the configured maximum is {maximum}.",
                    symbol.qualified_name, symbol.complexity
                ),
                evidence: Evidence {
                    file_id: Some(symbol.file_id.clone()),
                    symbol_id: Some(symbol.id.clone()),
                    path: snapshot.file(&symbol.file_id).map(|file| file.relative_path.clone()),
                    range: Some(symbol.range),
                    observed: Some(symbol.complexity.to_string()),
                    expected: Some(format!("≤ {maximum}")),
                },
            });
        }
    }

    if snapshot.coverage.available
        && snapshot.coverage.percent.unwrap_or_default() < config.basic.minimum_coverage_percent
    {
        alerts.push(Alert {
            severity: Severity::Error,
            code: AlertCode::CoverageBelowMinimum,
            title: "Coverage is below target".to_owned(),
            message: format!(
                "Imported coverage is {:.1}%; the configured minimum is {:.1}%.",
                snapshot.coverage.percent.unwrap_or_default(), config.basic.minimum_coverage_percent
            ),
            evidence: Evidence {
                file_id: None,
                symbol_id: None,
                path: None,
                range: None,
                observed: snapshot.coverage.percent.map(|value| format!("{value:.1}%")),
                expected: Some(format!("≥ {:.1}%", config.basic.minimum_coverage_percent)),
            },
        });
    }
    alerts.sort_by(|left, right| right.severity.cmp(&left.severity));
    alerts
}

fn file_alert(
    severity: Severity,
    code: AlertCode,
    title: &str,
    message: String,
    file: &observatory_domain::FileRecord,
    observed: usize,
    expected: usize,
) -> Alert {
    Alert {
        severity,
        code,
        title: title.to_owned(),
        message,
        evidence: Evidence {
            file_id: Some(file.id.clone()),
            symbol_id: None,
            path: Some(file.relative_path.clone()),
            range: None,
            observed: Some(observed.to_string()),
            expected: Some(expected.to_string()),
        },
    }
}
