use std::{collections::HashMap, fs, path::Path};

use observatory_domain::CoverageSummary;

use crate::crawler::IndexedFile;

pub(crate) fn load_coverage(root: &Path, files: &mut [IndexedFile]) -> CoverageSummary {
    let candidates = [
        root.join("lcov.info"),
        root.join("coverage/lcov.info"),
        root.join("target/coverage/lcov.info"),
        root.join("target/llvm-cov/lcov.info"),
    ];
    let Some(path) = candidates.into_iter().find(|path| path.is_file()) else {
        return CoverageSummary::default();
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return CoverageSummary::default();
    };
    let entries = parse_lcov(&text, root);
    let mut total_covered = 0;
    let mut total_instrumented = 0;
    for file in files {
        let key = normalize_path(&file.file.relative_path);
        if let Some((covered, instrumented)) = entries.get(&key) {
            total_covered += covered;
            total_instrumented += instrumented;
            file.file.coverage_percent = Some(*covered as f32 / (*instrumented).max(1) as f32 * 100.0);
        }
    }
    CoverageSummary {
        available: total_instrumented > 0,
        covered_lines: total_covered,
        instrumented_lines: total_instrumented,
        percent: (total_instrumented > 0)
            .then_some(total_covered as f32 / total_instrumented as f32 * 100.0),
        source: Some(path.display().to_string()),
    }
}

fn parse_lcov(text: &str, root: &Path) -> HashMap<String, (usize, usize)> {
    let mut output = HashMap::new();
    let mut current_file = None;
    let mut covered = 0;
    let mut instrumented = 0;
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("SF:") {
            current_file = Some(path.to_owned());
            covered = 0;
            instrumented = 0;
        } else if let Some(record) = line.strip_prefix("DA:") {
            if let Some((_, hits)) = record.split_once(',') {
                instrumented += 1;
                if hits.parse::<usize>().unwrap_or(0) > 0 {
                    covered += 1;
                }
            }
        } else if line == "end_of_record" {
            if let Some(file) = current_file.take() {
                let path = Path::new(&file);
                let relative = path.strip_prefix(root).unwrap_or(path);
                output.insert(normalize_path(relative), (covered, instrumented));
            }
        }
    }
    output
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
