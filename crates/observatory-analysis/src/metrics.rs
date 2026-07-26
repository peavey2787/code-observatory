use observatory_config::ObservatoryConfig;
use observatory_domain::{FileRecord, LanguageKind, RepositoryMetrics, SymbolKind, SymbolRecord, Visibility};

#[derive(Debug, Clone, Copy)]
pub(crate) struct LineStats {
    pub total: usize,
    pub code: usize,
    pub blank: usize,
    pub comment: usize,
}

pub(crate) fn line_stats(source: &str, language: LanguageKind) -> LineStats {
    let mut stats = LineStats {
        total: source.lines().count(),
        code: 0,
        blank: 0,
        comment: 0,
    };
    let mut in_block_comment = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            stats.blank += 1;
            continue;
        }
        if in_block_comment {
            stats.comment += 1;
            if trimmed.contains("*/") {
                in_block_comment = false;
            }
            continue;
        }
        if trimmed.starts_with("/*") {
            stats.comment += 1;
            in_block_comment = !trimmed.contains("*/");
            continue;
        }
        let is_comment = match language {
            LanguageKind::Python | LanguageKind::Shell => trimmed.starts_with('#'),
            LanguageKind::Markdown => true,
            _ => trimmed.starts_with("//") || trimmed.starts_with('*'),
        };
        if is_comment {
            stats.comment += 1;
        } else {
            stats.code += 1;
        }
    }
    stats
}

pub(crate) fn normalized_code_lines(source: &str, language: LanguageKind) -> Vec<String> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| match language {
            LanguageKind::Python | LanguageKind::Shell => !line.starts_with('#'),
            LanguageKind::Markdown => false,
            _ => !line.starts_with("//") && !line.starts_with("/*") && !line.starts_with('*'),
        })
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| line.len() >= 4)
        .collect()
}

pub(crate) fn readability_score(
    source: &str,
    language: LanguageKind,
    symbols: &[SymbolRecord],
    branch_count: usize,
    config: &ObservatoryConfig,
) -> f32 {
    let weights = &config.advanced.readability_weights;
    let lines = source.lines().collect::<Vec<_>>();
    if lines.is_empty() {
        return 100.0;
    }
    let long_ratio = lines.iter().filter(|line| line.chars().count() > 100).count() as f32 / lines.len() as f32;
    let line_score = (100.0 - long_ratio * 100.0).clamp(0.0, 100.0);

    let stats = line_stats(source, language);
    let comment_ratio = stats.comment as f32 / stats.total.max(1) as f32;
    let comment_score = if (0.08..=0.35).contains(&comment_ratio) {
        100.0
    } else if comment_ratio < 0.08 {
        (comment_ratio / 0.08 * 100.0).clamp(0.0, 100.0)
    } else {
        (100.0 - (comment_ratio - 0.35) * 150.0).clamp(0.0, 100.0)
    };

    let average_function = symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
        .map(|symbol| symbol.line_count as f32)
        .sum::<f32>()
        / symbols
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
            .count()
            .max(1) as f32;
    let function_score = (100.0 - (average_function - 30.0).max(0.0) * 1.6).clamp(0.0, 100.0);
    let nesting_score = (100.0 - branch_count as f32 / lines.len().max(1) as f32 * 240.0).clamp(0.0, 100.0);

    let names = symbols.iter().map(|symbol| symbol.name.len()).collect::<Vec<_>>();
    let poor_names = names.iter().filter(|length| **length <= 2 || **length > 48).count();
    let naming_score = if names.is_empty() {
        100.0
    } else {
        100.0 - poor_names as f32 / names.len() as f32 * 100.0
    };

    let weight_sum = weights.line_length + weights.comment_balance + weights.function_size + weights.nesting + weights.naming;
    if weight_sum <= f32::EPSILON {
        return 100.0;
    }
    ((line_score * weights.line_length
        + comment_score * weights.comment_balance
        + function_score * weights.function_size
        + nesting_score * weights.nesting
        + naming_score * weights.naming)
        / weight_sum)
        .clamp(0.0, 100.0)
}

pub(crate) fn summarize(files: &[FileRecord], symbols: &[SymbolRecord]) -> RepositoryMetrics {
    let function_symbols = symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, SymbolKind::Function | SymbolKind::Method))
        .collect::<Vec<_>>();
    let total_lines = files.iter().map(|file| file.total_lines).sum();
    let code_lines = files.iter().map(|file| file.code_lines).sum();
    let duplicated_code = files
        .iter()
        .map(|file| file.code_lines as f32 * file.duplication_percent / 100.0)
        .sum::<f32>();
    RepositoryMetrics {
        file_count: files.len(),
        parsed_file_count: files.iter().filter(|file| file.language.is_parsed()).count(),
        source_bytes: files.iter().map(|file| file.size_bytes).sum(),
        total_lines,
        code_lines,
        symbol_count: symbols.len(),
        public_symbol_count: symbols.iter().filter(|symbol| symbol.visibility == Visibility::Public).count(),
        test_count: symbols.iter().filter(|symbol| symbol.is_test).count(),
        average_file_lines: total_lines as f32 / files.len().max(1) as f32,
        average_function_lines: function_symbols.iter().map(|symbol| symbol.line_count).sum::<usize>() as f32
            / function_symbols.len().max(1) as f32,
        average_complexity: function_symbols.iter().map(|symbol| symbol.complexity).sum::<usize>() as f32
            / function_symbols.len().max(1) as f32,
        maximum_complexity: function_symbols.iter().map(|symbol| symbol.complexity).max().unwrap_or(0),
        average_readability: files.iter().map(|file| file.readability_score).sum::<f32>() / files.len().max(1) as f32,
        duplication_percent: if code_lines == 0 {
            0.0
        } else {
            duplicated_code / code_lines as f32 * 100.0
        },
    }
}
