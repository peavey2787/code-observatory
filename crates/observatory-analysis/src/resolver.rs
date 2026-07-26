use std::collections::{HashMap, HashSet};

use observatory_domain::{Confidence, ReferenceEdge, ReferenceKind, SymbolRecord};

use crate::crawler::IndexedFile;

pub(crate) fn resolve(
    files: &[IndexedFile],
    confidence_floor: f32,
) -> (Vec<SymbolRecord>, Vec<ReferenceEdge>) {
    let symbols = files.iter().flat_map(|file| file.symbols.clone()).collect::<Vec<_>>();
    let mut by_name: HashMap<String, Vec<&SymbolRecord>> = HashMap::new();
    for symbol in &symbols {
        by_name.entry(symbol.name.clone()).or_default().push(symbol);
    }

    let file_by_stem = files
        .iter()
        .filter_map(|file| {
            file.file
                .relative_path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(|stem| (stem.to_owned(), file.file.id.clone()))
        })
        .collect::<HashMap<_, _>>();

    let mut edges = Vec::new();
    for file in files {
        let mut edge_occurrences = HashMap::<(Option<String>, u8, String), usize>::new();
        let imported_stems = file
            .imports
            .iter()
            .flat_map(|entry| import_candidates(&entry.path))
            .collect::<HashSet<_>>();
        for import in &file.imports {
            let target_file = import_candidates(&import.path)
                .into_iter()
                .find_map(|candidate| file_by_stem.get(&candidate).cloned());
            let source_symbol = enclosing_symbol(&file.symbols, import.line);
            let id = next_edge_id(
                &mut edge_occurrences,
                &file.file.id,
                source_symbol.as_deref(),
                ReferenceKind::Import,
                &import.path,
            );
            edges.push(ReferenceEdge {
                id,
                source_file: file.file.id.clone(),
                source_symbol,
                target_file,
                target_symbol: None,
                referenced_name: import.path.clone(),
                line: import.line,
                kind: ReferenceKind::Import,
                confidence: Confidence::High,
            });
        }
        for call in &file.calls {
            let candidates = by_name.get(&call.name).cloned().unwrap_or_default();
            let selected = choose_candidate(file, &candidates, &imported_stems);
            let (target_file, target_symbol, confidence) = if let Some((candidate, confidence)) = selected {
                if confidence_score(confidence) >= confidence_floor.clamp(0.0, 1.0) {
                    (Some(candidate.file_id.clone()), Some(candidate.id.clone()), confidence)
                } else {
                    (None, None, Confidence::Low)
                }
            } else {
                (None, None, Confidence::Low)
            };
            let source_symbol = enclosing_symbol(&file.symbols, call.line);
            let id = next_edge_id(
                &mut edge_occurrences,
                &file.file.id,
                source_symbol.as_deref(),
                ReferenceKind::Call,
                &call.name,
            );
            edges.push(ReferenceEdge {
                id,
                source_file: file.file.id.clone(),
                source_symbol,
                target_file,
                target_symbol,
                referenced_name: call.name.clone(),
                line: call.line,
                kind: ReferenceKind::Call,
                confidence,
            });
        }
    }
    (symbols, edges)
}

fn choose_candidate<'a>(
    source: &IndexedFile,
    candidates: &[&'a SymbolRecord],
    imported_stems: &HashSet<String>,
) -> Option<(&'a SymbolRecord, Confidence)> {
    if candidates.len() == 1 {
        return Some((candidates[0], Confidence::High));
    }
    let source_parent = source.file.relative_path.parent();
    candidates
        .iter()
        .copied()
        .map(|candidate| {
            let path_text = candidate.qualified_name.split("::").next().unwrap_or_default();
            let candidate_path = std::path::Path::new(path_text);
            let same_directory = source_parent.is_some_and(|parent| candidate_path.parent() == Some(parent));
            let imported = candidate_path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| imported_stems.contains(stem));
            let score = usize::from(same_directory) * 2 + usize::from(imported) * 3;
            (candidate, score)
        })
        .max_by_key(|(_, score)| *score)
        .and_then(|(candidate, score)| {
            (score > 0).then_some((candidate, if score >= 3 { Confidence::High } else { Confidence::Medium }))
        })
}

fn enclosing_symbol(symbols: &[SymbolRecord], line: usize) -> Option<String> {
    symbols
        .iter()
        .filter(|symbol| symbol.range.start_line <= line && symbol.range.end_line >= line)
        .min_by_key(|symbol| symbol.line_count)
        .map(|symbol| symbol.id.clone())
}

fn import_candidates(path: &str) -> Vec<String> {
    path.trim_matches(['\'', '"', '<', '>'])
        .split(['/', '\\', '.', ':'])
        .filter(|part| !part.is_empty() && *part != "self" && *part != "super" && *part != "crate")
        .map(str::to_owned)
        .collect()
}


fn next_edge_id(
    occurrences: &mut HashMap<(Option<String>, u8, String), usize>,
    source_file: &str,
    source_symbol: Option<&str>,
    kind: ReferenceKind,
    name: &str,
) -> String {
    let key = (source_symbol.map(str::to_owned), kind as u8, name.to_owned());
    let occurrence = occurrences.entry(key).or_default();
    let value = format!(
        "{source_file}:{}:{}:{name}:{}",
        source_symbol.unwrap_or("<file>"),
        kind as u8,
        *occurrence,
    );
    *occurrence += 1;
    blake3::hash(value.as_bytes()).to_hex().to_string()[..20].to_owned()
}

const fn confidence_score(confidence: Confidence) -> f32 {
    confidence.score()
}
