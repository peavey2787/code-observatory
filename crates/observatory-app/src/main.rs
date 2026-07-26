mod app;
mod theme;
mod widgets;

use std::{ffi::OsStr, path::PathBuf};

use app::ObservatoryApp;
use eframe::egui;

fn startup_project_from<I>(arguments: I) -> Result<Option<PathBuf>, String>
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    let mut arguments = arguments.into_iter();
    let Some(first) = arguments.next() else {
        return Ok(None);
    };

    let project = if first.as_os_str() == OsStr::new("--project") {
        arguments
            .next()
            .map(PathBuf::from)
            .ok_or_else(|| "--project requires a directory path".to_owned())?
    } else {
        PathBuf::from(first)
    };

    if arguments.next().is_some() {
        return Err("expected no arguments, a project path, or --project PATH".to_owned());
    }
    Ok(Some(project))
}

fn main() -> eframe::Result<()> {
    let initial_root = match startup_project_from(std::env::args_os().skip(1)) {
        Ok(project) => project,
        Err(error) => {
            eprintln!("Code Observatory: {error}");
            std::process::exit(2);
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Code Observatory")
            .with_inner_size([1480.0, 920.0])
            .with_min_inner_size([1100.0, 700.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "Code Observatory",
        options,
        Box::new(move |creation_context| {
            theme::install(&creation_context.egui_ctx);
            Ok(Box::new(ObservatoryApp::new(initial_root)))
        }),
    )
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::startup_project_from;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn startup_project_is_optional() {
        assert_eq!(startup_project_from(args(&[])).unwrap(), None);
    }

    #[test]
    fn startup_project_accepts_positional_and_named_forms() {
        assert_eq!(
            startup_project_from(args(&["/tmp/project"])).unwrap(),
            Some("/tmp/project".into())
        );
        assert_eq!(
            startup_project_from(args(&["--project", "/tmp/project"])).unwrap(),
            Some("/tmp/project".into())
        );
    }

    #[test]
    fn startup_project_rejects_ambiguous_arguments() {
        assert!(startup_project_from(args(&["--project"])).is_err());
        assert!(startup_project_from(args(&["one", "two"])).is_err());
    }
}
