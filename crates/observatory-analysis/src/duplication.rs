use std::collections::HashMap;

use crate::crawler::IndexedFile;

const SHINGLE_LINES: usize = 5;

pub(crate) fn apply_duplication(files: &mut [IndexedFile]) {
    let shingles = files
        .iter()
        .map(|file| file_shingles(&file.normalized_code_lines))
        .collect::<Vec<_>>();
    let mut occurrences: HashMap<String, HashMap<usize, usize>> = HashMap::new();

    for (file_index, file_shingles) in shingles.iter().enumerate() {
        for hash in file_shingles {
            *occurrences
                .entry(hash.clone())
                .or_default()
                .entry(file_index)
                .or_default() += 1;
        }
    }

    for (file_index, file) in files.iter_mut().enumerate() {
        let file_shingles = &shingles[file_index];
        if file_shingles.is_empty() {
            file.file.duplication_percent = 0.0;
            continue;
        }
        let duplicated = file_shingles
            .iter()
            .filter(|hash| {
                occurrences.get(*hash).is_some_and(|owners| {
                    owners.len() > 1 || owners.get(&file_index).copied().unwrap_or_default() > 1
                })
            })
            .count();
        file.file.duplication_percent = duplicated as f32 / file_shingles.len() as f32 * 100.0;
    }
}

fn file_shingles(lines: &[String]) -> Vec<String> {
    lines
        .windows(SHINGLE_LINES)
        .map(|window| blake3::hash(window.join("\n").as_bytes()).to_hex().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_stable_five_line_shingles() {
        let lines = (0..7).map(|value| format!("line {value}")).collect::<Vec<_>>();
        assert_eq!(file_shingles(&lines).len(), 3);
    }
}
