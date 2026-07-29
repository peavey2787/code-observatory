use std::collections::{BTreeMap, BTreeSet, VecDeque};

use observatory_domain::{ProjectSnapshot, SymbolKind};

use super::super::scope::ScopeData;

#[derive(Debug, Clone, Default)]
pub(super) struct GraphFacts {
    pub cyclic_file_count: usize,
    pub afferent_count: usize,
    pub efferent_count: usize,
    pub instability_percent: f64,
    pub abstractness_percent: f64,
    pub distance_main_sequence_percent: f64,
    pub blast_radius_score: f64,
    pub attack_surface_score: f64,
}

impl GraphFacts {
    pub fn collect(snapshot: &ProjectSnapshot, data: &ScopeData<'_>) -> Self {
        let file_ids = data
            .files
            .iter()
            .map(|file| file.id.as_str())
            .collect::<BTreeSet<_>>();
        let cyclic_file_count = cyclic_file_count(snapshot, &file_ids);
        let type_count = data
            .symbols
            .iter()
            .filter(|symbol| is_type(symbol.kind))
            .count();
        let abstract_count = data
            .symbols
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Interface | SymbolKind::Trait))
            .count();
        let abstractness_percent = if type_count == 0 {
            0.0
        } else {
            abstract_count as f64 / type_count as f64 * 100.0
        };
        let public_symbols = data
            .symbols
            .iter()
            .filter(|symbol| symbol.visibility == observatory_domain::Visibility::Public)
            .count();
        let afferent_count = snapshot
            .references
            .iter()
            .filter(|edge| {
                edge.target_file
                    .as_deref()
                    .is_some_and(|target| file_ids.contains(target))
                    && !file_ids.contains(edge.source_file.as_str())
            })
            .count();
        let efferent_count = snapshot
            .references
            .iter()
            .filter(|edge| {
                file_ids.contains(edge.source_file.as_str())
                    && edge
                        .target_file
                        .as_deref()
                        .is_some_and(|target| !file_ids.contains(target))
            })
            .count();
        let coupling_total = afferent_count.saturating_add(efferent_count);
        let instability_percent = if coupling_total == 0 {
            0.0
        } else {
            efferent_count as f64 / coupling_total as f64 * 100.0
        };
        let distance_main_sequence_percent =
            (abstractness_percent + instability_percent - 100.0).abs();
        let maximum_complexity = data
            .files
            .iter()
            .map(|file| file.maximum_function_complexity)
            .max()
            .unwrap_or(0);
        Self {
            cyclic_file_count,
            afferent_count,
            efferent_count,
            instability_percent,
            abstractness_percent,
            distance_main_sequence_percent,
            blast_radius_score: efferent_count as f64 * maximum_complexity.max(1) as f64,
            attack_surface_score: public_symbols as f64 + afferent_count as f64 * 2.0,
        }
    }
}

fn cyclic_file_count(snapshot: &ProjectSnapshot, file_ids: &BTreeSet<&str>) -> usize {
    let mut outgoing = BTreeMap::<&str, BTreeSet<&str>>::new();
    let mut incoming_count = file_ids
        .iter()
        .map(|id| (*id, 0_usize))
        .collect::<BTreeMap<_, _>>();
    for edge in &snapshot.references {
        let Some(target) = edge.target_file.as_deref() else {
            continue;
        };
        let source = edge.source_file.as_str();
        if source == target || !file_ids.contains(source) || !file_ids.contains(target) {
            continue;
        }
        if outgoing.entry(source).or_default().insert(target) {
            *incoming_count.entry(target).or_default() += 1;
        }
    }
    let mut queue = incoming_count
        .iter()
        .filter_map(|(id, count)| (*count == 0).then_some(*id))
        .collect::<VecDeque<_>>();
    let mut removed = 0_usize;
    while let Some(id) = queue.pop_front() {
        removed = removed.saturating_add(1);
        for target in outgoing.get(id).into_iter().flatten() {
            let Some(count) = incoming_count.get_mut(target) else {
                continue;
            };
            *count = count.saturating_sub(1);
            if *count == 0 {
                queue.push_back(target);
            }
        }
    }
    file_ids.len().saturating_sub(removed)
}

fn is_type(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Class
            | SymbolKind::Struct
            | SymbolKind::Interface
            | SymbolKind::Trait
            | SymbolKind::Enum
            | SymbolKind::TypeAlias
    )
}
