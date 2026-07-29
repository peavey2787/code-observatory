use observatory_domain::HotspotSummary;

use super::scope::ScopeData;

pub(super) fn calculate(data: &ScopeData<'_>) -> Vec<HotspotSummary> {
    let mut hotspots = data
        .files
        .iter()
        .map(|file| {
            let scale = (file.code_lines.max(1) as f64).ln_1p();
            let complexity = file.maximum_function_complexity.max(1) as f64;
            let duplication = 1.0 + f64::from(file.duplication_percent) / 100.0;
            let risk_score = complexity * scale * duplication;
            HotspotSummary {
                path: file.relative_path.clone(),
                risk_score,
                source_lines: file.code_lines,
                maximum_complexity: file.maximum_function_complexity,
                duplication_percent: file.duplication_percent,
                explanation: concat!(
                    "Current local proxy combines complexity, source size, and duplication. ",
                    "Security density, dependency fan-out, and 90-day churn remain explicit ",
                    "unavailable inputs until their providers run."
                )
                .to_owned(),
            }
        })
        .collect::<Vec<_>>();
    hotspots.sort_by(|left, right| {
        right
            .risk_score
            .total_cmp(&left.risk_score)
            .then_with(|| left.path.cmp(&right.path))
    });
    hotspots.truncate(5);
    hotspots
}
