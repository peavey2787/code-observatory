mod paths;
mod settings;

pub use paths::{ProjectStatePaths, ensure_project_state, project_state_paths};
pub use settings::{
    ObservePreferences, ObserveViewKind, ProjectSettings, ReferenceCorrection,
    load_project_settings, save_project_settings,
};
