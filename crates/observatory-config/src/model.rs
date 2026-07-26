use observatory_domain::{AgentAccessMode, Severity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicConfig {
    #[serde(default = "default_true")]
    pub automatic_review: bool,
    pub max_file_lines: usize,
    pub max_functions_per_file: usize,
    pub max_function_lines: usize,
    pub max_complexity_per_function: usize,
    pub minimum_readability_score: u8,
    pub minimum_coverage_percent: f32,
    pub maximum_duplication_percent: f32,
    pub watch_debounce_ms: u64,
    pub recent_commit_limit: usize,
    #[serde(default)]
    pub agent_access: AgentAccessConfig,
    #[serde(default)]
    pub structure_locks: Vec<StructureLockConfig>,
}

impl Default for BasicConfig {
    fn default() -> Self {
        Self {
            automatic_review: true,
            max_file_lines: 500,
            max_functions_per_file: 24,
            max_function_lines: 80,
            max_complexity_per_function: 12,
            minimum_readability_score: 70,
            minimum_coverage_percent: 75.0,
            maximum_duplication_percent: 8.0,
            watch_debounce_ms: 650,
            recent_commit_limit: 120,
            agent_access: AgentAccessConfig::default(),
            structure_locks: vec![StructureLockConfig::workspace_default()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAccessConfig {
    pub default_mode: AgentAccessMode,
}

impl Default for AgentAccessConfig {
    fn default() -> Self {
        Self {
            default_mode: AgentAccessMode::ObserveOnly,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockKind {
    Architecture,
    Test,
    General,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructureLockConfig {
    pub name: String,
    pub kind: LockKind,
    pub roots: Vec<String>,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    pub deny_new_paths: bool,
    pub deny_removed_paths: bool,
    pub lock_dependency_edges: bool,
    pub severity: Severity,
}

impl StructureLockConfig {
    #[must_use]
    pub fn workspace_default() -> Self {
        Self {
            name: "workspace-layout".to_owned(),
            kind: LockKind::General,
            roots: vec![
                "crates".to_owned(),
                "docs".to_owned(),
                "qa".to_owned(),
                "examples".to_owned(),
                "external".to_owned(),
                "scripts".to_owned(),
            ],
            include: Vec::new(),
            exclude: Vec::new(),
            deny_new_paths: false,
            deny_removed_paths: true,
            lock_dependency_edges: false,
            severity: Severity::Error,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadabilityWeights {
    pub line_length: f32,
    pub comment_balance: f32,
    pub function_size: f32,
    pub nesting: f32,
    pub naming: f32,
}

impl Default for ReadabilityWeights {
    fn default() -> Self {
        Self {
            line_length: 0.20,
            comment_balance: 0.15,
            function_size: 0.30,
            nesting: 0.20,
            naming: 0.15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ImpactConfig {
    pub include_probable_references: bool,
    pub include_temporal_coupling: bool,
    pub maximum_results_per_group: usize,
}

impl Default for ImpactConfig {
    fn default() -> Self {
        Self {
            include_probable_references: true,
            include_temporal_coupling: true,
            maximum_results_per_group: 200,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RegressionConfig {
    pub average_complexity_increase: f32,
    pub maximum_complexity_increase: usize,
    pub readability_drop: f32,
    pub duplication_increase_percent: f32,
    pub code_growth_percent: f32,
}

impl Default for RegressionConfig {
    fn default() -> Self {
        Self {
            average_complexity_increase: 0.5,
            maximum_complexity_increase: 2,
            readability_drop: 3.0,
            duplication_increase_percent: 1.0,
            code_growth_percent: 15.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationCommandConfig {
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_validation_timeout")]
    pub timeout_seconds: u64,
}

const fn default_true() -> bool {
    true
}

const fn default_validation_timeout() -> u64 {
    600
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageOverride {
    pub extensions: Vec<String>,
    pub max_file_lines: Option<usize>,
    pub max_complexity_per_function: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedConfig {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub max_file_bytes: u64,
    pub periodic_rescan_seconds: u64,
    pub symbol_link_confidence_floor: f32,
    pub temporal_coupling_min_commits: usize,
    pub temporal_coupling_threshold: f32,
    pub backup_generations: usize,
    #[serde(default)]
    pub readability_weights: ReadabilityWeights,
    #[serde(default)]
    pub impact: ImpactConfig,
    #[serde(default)]
    pub regressions: RegressionConfig,
    #[serde(default)]
    pub validation_commands: Vec<ValidationCommandConfig>,
    #[serde(default)]
    pub language_overrides: Vec<LanguageOverride>,
    #[serde(default)]
    pub structure_locks: Vec<StructureLockConfig>,
}

impl Default for AdvancedConfig {
    fn default() -> Self {
        Self {
            include: vec!["*".to_owned(), "**/*".to_owned()],
            exclude: vec![
                "**/.git/**".to_owned(),
                "**/target/**".to_owned(),
                "**/node_modules/**".to_owned(),
                "**/vendor/**".to_owned(),
            ],
            max_file_bytes: 2 * 1024 * 1024,
            periodic_rescan_seconds: 30,
            symbol_link_confidence_floor: 0.55,
            temporal_coupling_min_commits: 3,
            temporal_coupling_threshold: 0.60,
            backup_generations: 20,
            readability_weights: ReadabilityWeights::default(),
            impact: ImpactConfig::default(),
            regressions: RegressionConfig::default(),
            validation_commands: Vec::new(),
            language_overrides: Vec::new(),
            structure_locks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ObservatoryConfig {
    pub basic: BasicConfig,
    pub advanced: AdvancedConfig,
}

impl Default for ObservatoryConfig {
    fn default() -> Self {
        Self {
            basic: BasicConfig::default(),
            advanced: AdvancedConfig::default(),
        }
    }
}

impl ObservatoryConfig {
    #[must_use]
    pub fn all_structure_locks(&self) -> Vec<&StructureLockConfig> {
        self.basic
            .structure_locks
            .iter()
            .chain(self.advanced.structure_locks.iter())
            .collect()
    }

    #[must_use]
    pub fn max_file_lines_for_extension(&self, extension: Option<&str>) -> usize {
        extension
            .and_then(|extension| {
                self.advanced.language_overrides.iter().find_map(|entry| {
                    entry
                        .extensions
                        .iter()
                        .any(|candidate| candidate.eq_ignore_ascii_case(extension))
                        .then_some(entry.max_file_lines)
                        .flatten()
                })
            })
            .unwrap_or(self.basic.max_file_lines)
    }

    #[must_use]
    pub fn max_complexity_for_extension(&self, extension: Option<&str>) -> usize {
        extension
            .and_then(|extension| {
                self.advanced.language_overrides.iter().find_map(|entry| {
                    entry
                        .extensions
                        .iter()
                        .any(|candidate| candidate.eq_ignore_ascii_case(extension))
                        .then_some(entry.max_complexity_per_function)
                        .flatten()
                })
            })
            .unwrap_or(self.basic.max_complexity_per_function)
    }
}
