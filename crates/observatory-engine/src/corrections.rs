use std::collections::{HashMap, HashSet};

use observatory_domain::{Alert, AlertCode, Evidence, ProjectSnapshot, Severity};
use observatory_project_state::ProjectSettings;

pub(crate) fn apply(snapshot: &mut ProjectSnapshot, settings: &ProjectSettings) -> Vec<Alert> {
    let corrections = settings
        .reference_corrections
        .iter()
        .map(|correction| (correction.edge_id.as_str(), correction))
        .collect::<HashMap<_, _>>();
    let symbol_locations = snapshot
        .symbols
        .iter()
        .map(|symbol| (symbol.id.as_str(), symbol.file_id.as_str()))
        .collect::<HashMap<_, _>>();
    let mut invalid_targets = HashSet::new();

    snapshot.references.retain_mut(|edge| {
        let Some(correction) = corrections.get(edge.id.as_str()) else {
            return true;
        };
        if correction.suppressed {
            return false;
        }
        edge.confidence = correction.confidence;
        if let Some(target_symbol) = correction.target_symbol_id.as_deref() {
            if let Some(target_file) = symbol_locations.get(target_symbol) {
                edge.target_symbol = Some(target_symbol.to_owned());
                edge.target_file = Some((*target_file).to_owned());
            } else {
                invalid_targets.insert((edge.id.clone(), target_symbol.to_owned()));
            }
        }
        true
    });

    invalid_targets
        .into_iter()
        .map(|(edge_id, symbol_id)| Alert {
            severity: Severity::Warning,
            code: AlertCode::AnalysisFailure,
            title: "Saved reference correction is stale".to_owned(),
            message: format!(
                "Reference {edge_id} targets symbol {symbol_id}, which is not present in the current project snapshot."
            ),
            evidence: Evidence {
                file_id: None,
                symbol_id: Some(symbol_id),
                path: None,
                range: None,
                observed: Some("target symbol is absent".to_owned()),
                expected: Some("correction target must exist in this project".to_owned()),
            },
        })
        .collect()
}
