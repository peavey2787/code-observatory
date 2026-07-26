use observatory_config::RegressionConfig;
use observatory_domain::{Alert, AlertCode, Evidence, RepositoryMetrics, Severity, TrendPoint};

pub(crate) fn evaluate(points: &[TrendPoint], config: &RegressionConfig) -> Vec<Alert> {
    let Some((previous, current)) = previous_and_current(points) else {
        return Vec::new();
    };
    let mut alerts = Vec::new();
    push_increase(
        &mut alerts,
        "Average complexity increased",
        previous.average_complexity,
        current.average_complexity,
        config.average_complexity_increase,
    );
    if current.maximum_complexity
        >= previous
            .maximum_complexity
            .saturating_add(config.maximum_complexity_increase)
        && current.maximum_complexity > previous.maximum_complexity
    {
        alerts.push(regression_alert(
            "Maximum complexity increased",
            current.maximum_complexity.to_string(),
            format!("previously {}", previous.maximum_complexity),
        ));
    }
    let readability_drop = previous.average_readability - current.average_readability;
    if readability_drop > 0.0 && readability_drop >= config.readability_drop {
        alerts.push(regression_alert(
            "Readability regressed",
            format!("{:.1}", current.average_readability),
            format!("previously {:.1}", previous.average_readability),
        ));
    }
    push_increase(
        &mut alerts,
        "Duplication increased",
        previous.duplication_percent,
        current.duplication_percent,
        config.duplication_increase_percent,
    );
    if previous.code_lines > 0 {
        let growth = (current.code_lines as f32 - previous.code_lines as f32)
            / previous.code_lines as f32
            * 100.0;
        if growth > 0.0 && growth >= config.code_growth_percent {
            alerts.push(regression_alert(
                "Code size increased sharply",
                format!("{} lines ({growth:.1}% growth)", current.code_lines),
                format!("previously {} lines", previous.code_lines),
            ));
        }
    }
    alerts
}

fn previous_and_current(points: &[TrendPoint]) -> Option<(&RepositoryMetrics, &RepositoryMetrics)> {
    if points.len() < 2 {
        return None;
    }
    Some((
        &points[points.len() - 2].metrics,
        &points[points.len() - 1].metrics,
    ))
}

fn push_increase(
    alerts: &mut Vec<Alert>,
    title: &str,
    previous: f32,
    current: f32,
    threshold: f32,
) {
    if current > previous && current - previous >= threshold {
        alerts.push(regression_alert(
            title,
            format!("{current:.1}"),
            format!("previously {previous:.1}"),
        ));
    }
}

fn regression_alert(title: &str, observed: String, expected: String) -> Alert {
    Alert {
        severity: Severity::Warning,
        code: AlertCode::GitRegressionRisk,
        title: title.to_owned(),
        message: format!("Repository trend crossed the configured regression sensitivity: {observed}; {expected}."),
        evidence: Evidence {
            file_id: None,
            symbol_id: None,
            path: None,
            range: None,
            observed: Some(observed),
            expected: Some(expected),
        },
    }
}
