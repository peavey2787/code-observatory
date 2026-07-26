use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};
use observatory_domain::{FileId, ProjectSnapshot};
use observatory_project_state::ObserveViewKind;

use super::model::ObserveState;
use crate::theme::MUTED;

#[derive(Debug, Clone)]
pub(crate) enum BreadcrumbAction {
    FocusDirectory(PathBuf),
    SelectFile(FileId),
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    snapshot: &ProjectSnapshot,
    state: &ObserveState,
    selected_file: Option<&str>,
) -> Option<BreadcrumbAction> {
    let (path, file_id) = breadcrumb_target(snapshot, state, selected_file);
    let root_label = snapshot
        .root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project");
    let mut action = None;

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Location").color(MUTED));
        if ui.small_button(root_label).clicked() {
            action = Some(BreadcrumbAction::FocusDirectory(PathBuf::new()));
        }
        let mut current = PathBuf::new();
        let components = path.components().collect::<Vec<_>>();
        for (index, component) in components.iter().enumerate() {
            ui.label(RichText::new("›").color(MUTED));
            current.push(component.as_os_str());
            let label = component.as_os_str().to_string_lossy();
            let is_last = index + 1 == components.len();
            if ui.small_button(label.as_ref()).clicked() {
                action = if is_last {
                    file_id.clone().map(BreadcrumbAction::SelectFile).or_else(|| {
                        Some(BreadcrumbAction::FocusDirectory(current.clone()))
                    })
                } else {
                    Some(BreadcrumbAction::FocusDirectory(current.clone()))
                };
            }
        }
    });
    action
}

fn breadcrumb_target<'a>(
    snapshot: &'a ProjectSnapshot,
    state: &'a ObserveState,
    selected_file: Option<&str>,
) -> (&'a Path, Option<FileId>) {
    if state.settings.observe.view == ObserveViewKind::Topology {
        return match state.selection.as_ref() {
            Some(super::model::ObserveSelection::File(file_id)) => snapshot
                .file(file_id)
                .map_or((&state.focus_path, None), |file| {
                    (&file.relative_path, Some(file.id.clone()))
                }),
            Some(super::model::ObserveSelection::Directory(path)) => (path, None),
            _ => (&state.focus_path, None),
        };
    }
    selected_file
        .and_then(|file_id| snapshot.file(file_id))
        .map_or((&state.focus_path, None), |file| {
            (&file.relative_path, Some(file.id.clone()))
        })
}
