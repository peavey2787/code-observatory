use std::collections::BTreeSet;

use observatory_domain::{
    EvidenceKind, ExecutionTier, MetricDefinition, PresentationLevel,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AuditProfile {
    Minimal,
    FastPr,
    #[default]
    Standard,
    DeepAudit,
    Security,
    Privacy,
    Architecture,
    Performance,
    Rust,
    Cryptographic,
    HighAssurance,
    EnterpriseSaas,
    SafetyCritical,
    RapidPrototype,
    Custom,
}

impl AuditProfile {
    pub const ALL: [Self; 15] = [
        Self::Minimal,
        Self::FastPr,
        Self::Standard,
        Self::DeepAudit,
        Self::Security,
        Self::Privacy,
        Self::Architecture,
        Self::Performance,
        Self::Rust,
        Self::Cryptographic,
        Self::HighAssurance,
        Self::EnterpriseSaas,
        Self::SafetyCritical,
        Self::RapidPrototype,
        Self::Custom,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal",
            Self::FastPr => "Fast PR",
            Self::Standard => "Standard",
            Self::DeepAudit => "Deep audit",
            Self::Security => "Security",
            Self::Privacy => "Privacy",
            Self::Architecture => "Architecture",
            Self::Performance => "Performance",
            Self::Rust => "Rust",
            Self::Cryptographic => "Cryptographic",
            Self::HighAssurance => "High assurance",
            Self::EnterpriseSaas => "Enterprise SaaS",
            Self::SafetyCritical => "Safety-critical",
            Self::RapidPrototype => "Rapid prototype",
            Self::Custom => "Custom",
        }
    }

    #[must_use]
    pub const fn tier_weights(self) -> [f64; 3] {
        match self {
            Self::SafetyCritical | Self::Cryptographic | Self::HighAssurance => [0.20, 0.30, 0.50],
            Self::RapidPrototype | Self::Minimal | Self::FastPr => [0.60, 0.30, 0.10],
            _ => [0.40, 0.35, 0.25],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MetricOverride {
    pub metric_id: String,
    pub weight: Option<f64>,
    pub warning_below: Option<f64>,
    pub failure_below: Option<f64>,
}

impl Default for MetricOverride {
    fn default() -> Self {
        Self {
            metric_id: String::new(),
            weight: None,
            warning_below: None,
            failure_below: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuditPreferences {
    pub profile: AuditProfile,
    pub enabled_metric_ids: BTreeSet<String>,
    pub disabled_metric_ids: BTreeSet<String>,
    pub metric_overrides: Vec<MetricOverride>,
    pub include_heuristics_in_health: bool,
    pub block_on_missing_required_metrics: bool,
    pub interactive_source_file_limit: usize,
    pub interactive_source_megabyte_limit: u64,
}

impl Default for AuditPreferences {
    fn default() -> Self {
        Self {
            profile: AuditProfile::Standard,
            enabled_metric_ids: BTreeSet::new(),
            disabled_metric_ids: BTreeSet::new(),
            metric_overrides: Vec::new(),
            include_heuristics_in_health: false,
            block_on_missing_required_metrics: false,
            interactive_source_file_limit: 4_096,
            interactive_source_megabyte_limit: 16,
        }
    }
}

impl AuditPreferences {
    #[must_use]
    pub fn metric_enabled(&self, definition: &MetricDefinition) -> bool {
        if self.enabled_metric_ids.contains(definition.id) {
            return true;
        }
        if self.disabled_metric_ids.contains(definition.id) {
            return false;
        }
        profile_enables(self.profile, definition)
    }

    pub fn set_metric_enabled(&mut self, metric_id: &str, enabled: bool) {
        if enabled {
            self.disabled_metric_ids.remove(metric_id);
            self.enabled_metric_ids.insert(metric_id.to_owned());
        } else {
            self.enabled_metric_ids.remove(metric_id);
            self.disabled_metric_ids.insert(metric_id.to_owned());
        }
    }

    pub fn reset_metric_overrides(&mut self) {
        self.enabled_metric_ids.clear();
        self.disabled_metric_ids.clear();
        self.metric_overrides.clear();
    }

    #[must_use]
    pub fn metric_weight(&self, definition: &MetricDefinition) -> f64 {
        self.metric_overrides
            .iter()
            .find(|item| item.metric_id == definition.id)
            .and_then(|item| item.weight)
            .unwrap_or(definition.default_weight)
            .max(0.0)
    }

    #[must_use]
    pub fn thresholds(&self, definition: &MetricDefinition) -> (f64, f64) {
        let item = self
            .metric_overrides
            .iter()
            .find(|item| item.metric_id == definition.id);
        let warning = item.and_then(|item| item.warning_below).unwrap_or(80.0);
        let failure = item.and_then(|item| item.failure_below).unwrap_or(60.0);
        (warning.clamp(0.0, 100.0), failure.clamp(0.0, 100.0))
    }

    pub fn set_metric_weight(&mut self, metric_id: &str, weight: f64) {
        self.override_mut(metric_id).weight = Some(weight.max(0.0));
    }

    pub fn set_metric_thresholds(&mut self, metric_id: &str, warning: f64, failure: f64) {
        let item = self.override_mut(metric_id);
        item.warning_below = Some(warning.clamp(0.0, 100.0));
        item.failure_below = Some(failure.clamp(0.0, 100.0));
    }

    fn override_mut(&mut self, metric_id: &str) -> &mut MetricOverride {
        if let Some(index) = self
            .metric_overrides
            .iter()
            .position(|item| item.metric_id == metric_id)
        {
            return &mut self.metric_overrides[index];
        }
        self.metric_overrides.push(MetricOverride {
            metric_id: metric_id.to_owned(),
            ..MetricOverride::default()
        });
        let index = self.metric_overrides.len().saturating_sub(1);
        &mut self.metric_overrides[index]
    }
}

fn profile_enables(profile: AuditProfile, definition: &MetricDefinition) -> bool {
    let category = definition.category;
    let category_lower = category.to_ascii_lowercase();
    match profile {
        AuditProfile::Minimal => {
            definition.presentation == PresentationLevel::Summary
                || matches!(category, "Size and scale" | "Control flow and cognition")
        }
        AuditProfile::FastPr => definition.tier == ExecutionTier::Fast && definition.default_enabled,
        AuditProfile::Standard | AuditProfile::EnterpriseSaas | AuditProfile::RapidPrototype => {
            definition.default_enabled
        }
        AuditProfile::DeepAudit => definition.tier != ExecutionTier::HighAssurance,
        AuditProfile::Security => {
            category_lower.contains("security")
                || category_lower.contains("supply chain")
                || category_lower.contains("risk")
        }
        AuditProfile::Privacy => {
            category_lower.contains("privacy") || category_lower.contains("security")
        }
        AuditProfile::Architecture => {
            category == "Architecture" || category == "Modularity" || category_lower.contains("risk")
        }
        AuditProfile::Performance => {
            category == "Static performance"
                || category == "Concurrency and memory"
                || definition.id.starts_with("complexity.")
        }
        AuditProfile::Rust => {
            definition.default_enabled || definition.id.starts_with("language.rust")
        }
        AuditProfile::Cryptographic => {
            definition.id.starts_with("crypto.")
                || definition.id.starts_with("assurance.")
                || definition.id == "memory.unsafe_density"
        }
        AuditProfile::HighAssurance => true,
        AuditProfile::SafetyCritical => {
            definition.default_enabled
                || definition.tier == ExecutionTier::HighAssurance
                || definition.evidence == EvidenceKind::FormalProof
        }
        AuditProfile::Custom => definition.default_enabled,
    }
}
