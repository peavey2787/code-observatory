use std::{
    any::Any,
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui;

pub(super) enum ProjectPickerEvent {
    Selected(PathBuf),
    Cancelled,
    Failed(String),
}

#[derive(Default)]
pub(super) struct ProjectPicker {
    receiver: Option<Receiver<Result<Option<PathBuf>, String>>>,
}

impl ProjectPicker {
    pub(super) fn is_open(&self) -> bool {
        self.receiver.is_some()
    }

    pub(super) fn open(
        &mut self,
        context: &egui::Context,
        initial_directory: Option<PathBuf>,
    ) -> Result<(), String> {
        if self.is_open() {
            return Ok(());
        }

        let (sender, receiver) = mpsc::channel();
        let repaint_context = context.clone();
        let _picker_thread = thread::Builder::new()
            .name("code-observatory-project-picker".to_owned())
            .spawn(move || {
                let selection = std::panic::catch_unwind(move || {
                    let mut dialog = rfd::FileDialog::new().set_title("Choose a project folder");
                    if let Some(directory) = initial_directory {
                        dialog = dialog.set_directory(directory);
                    }
                    dialog.pick_folder()
                })
                .map_err(panic_message);
                let _ = sender.send(selection);
                repaint_context.request_repaint();
            })
            .map_err(|error| format!("could not start project folder browser: {error}"))?;

        self.receiver = Some(receiver);
        Ok(())
    }

    pub(super) fn poll(&mut self) -> Option<ProjectPickerEvent> {
        let receiver = self.receiver.as_ref()?;
        let event = match receiver.try_recv() {
            Ok(Ok(Some(path))) => ProjectPickerEvent::Selected(path),
            Ok(Ok(None)) => ProjectPickerEvent::Cancelled,
            Ok(Err(error)) => ProjectPickerEvent::Failed(error),
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => ProjectPickerEvent::Failed(
                "project folder browser stopped without returning a result".to_owned(),
            ),
        };
        self.receiver = None;
        Some(event)
    }
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return format!("native folder dialog panicked: {message}");
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return format!("native folder dialog panicked: {message}");
    }
    "native folder dialog panicked unexpectedly".to_owned()
}

#[cfg(test)]
mod tests {
    use super::ProjectPicker;

    #[test]
    fn picker_is_idle_by_default() {
        let picker = ProjectPicker::default();
        assert!(!picker.is_open());
    }
}
