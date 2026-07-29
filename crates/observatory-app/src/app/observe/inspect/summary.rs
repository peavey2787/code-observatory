use eframe::egui::{self, RichText};
use observatory_domain::AuditReport;

use crate::theme::{GOOD, MUTED, WARNING};

pub(super) fn show(ui: &mut egui::Ui, report: &AuditReport) {
    ui.horizontal_wrapped(|ui| {
        summary_card(
            ui,
            "Health",
            report
                .health
                .score
                .map_or_else(|| "Not scored".to_owned(), |score| format!("{score:.1}%")),
        );
        summary_card(
            ui,
            "Coverage",
            format!("{:.1}%", report.health.coverage_percent),
        );
        summary_card(
            ui,
            "Source files",
            report.source_file_count.to_string(),
        );
        summary_card(
            ui,
            "Physical files",
            report.physical_file_count.to_string(),
        );
    });
    ui.add_space(8.0);
    ui.label(
        RichText::new(format!(
            "Confidence: {} · scope: {} · profile: {}",
            report.health.confidence.label(),
            report.scope.kind().label(),
            report.run.profile.as_str(),
        ))
        .small()
        .color(MUTED),
    );
    ui.label(
        RichText::new(format!(
            "Snapshot: {} · analyzed: {}{}",
            report.run.snapshot_captured_at,
            report.run.analyzed_at,
            report
                .run
                .git_head
                .as_deref()
                .map_or_else(String::new, |head| format!(" · Git {head}")),
        ))
        .small()
        .color(MUTED),
    );
    let gate_text = if report.health.gate_blocked {
        format!(
            "Quality gate blocked · {} failed/error metrics · {} missing required metrics",
            report.health.blocking_metric_count,
            report.health.missing_required_count,
        )
    } else {
        format!(
            "Quality gate clear · {} missing metrics remain coverage gaps",
            report.health.missing_required_count,
        )
    };
    ui.label(
        RichText::new(gate_text)
            .small()
            .color(if report.health.gate_blocked { WARNING } else { GOOD }),
    );
    ui.add_space(8.0);
    ui.label(RichText::new("Tier coverage").strong());
    for tier in &report.health.tier_scores {
        ui.horizontal_wrapped(|ui| {
            ui.label(tier.tier.label());
            let score = tier
                .score
                .map_or_else(|| "not scored".to_owned(), |score| format!("{score:.1}%"));
            ui.label(RichText::new(score).color(if tier.coverage_percent >= 70.0 {
                GOOD
            } else {
                WARNING
            }));
            ui.label(
                RichText::new(format!("· {:.1}% coverage", tier.coverage_percent))
                    .small()
                    .color(MUTED),
            );
        });
    }
    ui.add_space(10.0);
    ui.label(RichText::new("Highest-risk files").strong());
    if report.hotspots.is_empty() {
        ui.label(RichText::new("No source-file hotspots are available for this scope.").color(MUTED));
    } else {
        for hotspot in &report.hotspots {
            egui::CollapsingHeader::new(format!(
                "{:.1} · {}",
                hotspot.risk_score,
                hotspot.path.display()
            ))
            .default_open(false)
            .show(ui, |ui| {
                ui.label(format!(
                    "{} source lines · maximum complexity {} · {:.1}% duplication",
                    hotspot.source_lines,
                    hotspot.maximum_complexity,
                    hotspot.duplication_percent,
                ));
                ui.label(RichText::new(&hotspot.explanation).small().color(MUTED));
            });
        }
    }
}

fn summary_card(ui: &mut egui::Ui, label: &str, value: String) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_min_width(130.0);
            ui.label(RichText::new(label).small().color(MUTED));
            ui.label(RichText::new(value).strong().size(18.0));
        });
}
