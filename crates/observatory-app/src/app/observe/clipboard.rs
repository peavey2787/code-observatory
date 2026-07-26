use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use observatory_domain::is_inspectable_project_path;

const MAX_CLIPBOARD_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub(crate) enum ClipboardRequest {
    FileText(PathBuf),
    FolderText {
        directory: PathBuf,
        files: Vec<PathBuf>,
    },
    FolderManifest {
        directory: PathBuf,
        files: Vec<PathBuf>,
    },
}

#[derive(Debug)]
pub(crate) struct ClipboardResult {
    pub text: String,
    pub message: String,
}

#[derive(Default)]
pub(crate) struct ClipboardJob {
    receiver: Option<Receiver<Result<ClipboardResult, String>>>,
}

impl ClipboardJob {
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.receiver.is_some()
    }

    pub fn start(&mut self, root: PathBuf, request: ClipboardRequest) -> Result<(), String> {
        if self.receiver.is_some() {
            return Err("A clipboard export is already running.".to_owned());
        }
        let (sender, receiver) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("code-observatory-clipboard-export".to_owned())
            .spawn(move || {
                let result = build_clipboard_text(&root, request);
                let _ = sender.send(result);
            })
            .map_err(|error| format!("Could not start clipboard export: {error}"))?;
        self.receiver = Some(receiver);
        Ok(())
    }

    pub fn poll(&mut self) -> Option<Result<ClipboardResult, String>> {
        let receiver = self.receiver.as_ref()?;
        match receiver.try_recv() {
            Ok(result) => {
                self.receiver = None;
                Some(result)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.receiver = None;
                Some(Err("Clipboard export worker stopped unexpectedly.".to_owned()))
            }
        }
    }
}

fn build_clipboard_text(root: &Path, request: ClipboardRequest) -> Result<ClipboardResult, String> {
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("Could not resolve project root: {error}"))?;
    match request {
        ClipboardRequest::FileText(relative) => {
            let path = checked_existing_path(&canonical_root, &relative)?;
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("Could not read {} as text: {error}", relative.display()))?;
            enforce_limit(text.len())?;
            Ok(ClipboardResult {
                text,
                message: format!("Copied {} to the clipboard.", relative.display()),
            })
        }
        ClipboardRequest::FolderText { directory, files } => {
            let mut output = String::new();
            let mut copied = 0_usize;
            let mut binary = 0_usize;
            for relative in sorted_descendants(&directory, files) {
                let path = checked_existing_path(&canonical_root, &relative)?;
                let bytes = fs::read(&path).map_err(|error| {
                    format!("Could not read {}: {error}", relative.display())
                })?;
                append_limited(
                    &mut output,
                    &format!("\n===== {} =====\n", relative.display()),
                )?;
                match String::from_utf8(bytes) {
                    Ok(text) => {
                        append_limited(&mut output, &text)?;
                        if !text.ends_with('\n') {
                            append_limited(&mut output, "\n")?;
                        }
                    }
                    Err(error) => {
                        binary += 1;
                        append_limited(
                            &mut output,
                            "[binary content encoded as hexadecimal]\n",
                        )?;
                        append_hex_limited(&mut output, error.as_bytes())?;
                    }
                }
                copied += 1;
            }
            if copied == 0 {
                return Err("This folder does not contain any files to copy.".to_owned());
            }
            Ok(ClipboardResult {
                text: output,
                message: format!(
                    "Copied all {copied} files from {} as text. {binary} binary files were encoded as hexadecimal.",
                    display_directory(&directory),
                ),
            })
        }
        ClipboardRequest::FolderManifest { directory, files } => {
            let descendants = sorted_descendants(&directory, files);
            let mut output = String::new();
            for relative in &descendants {
                let path = checked_existing_path(&canonical_root, relative)?;
                let bytes = fs::metadata(path).map_or(0, |metadata| metadata.len());
                append_limited(&mut output, &format!("{}\t{bytes} bytes\n", relative.display()))?;
            }
            Ok(ClipboardResult {
                text: output,
                message: format!(
                    "Copied a listing of {} files from {}.",
                    descendants.len(),
                    display_directory(&directory),
                ),
            })
        }
    }
}

fn sorted_descendants(directory: &Path, files: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut descendants = files
        .into_iter()
        .filter(|path| path.starts_with(directory))
        .collect::<Vec<_>>();
    descendants.sort();
    descendants
}

fn checked_existing_path(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    validate_relative(relative)?;
    let joined = root.join(relative);
    let metadata = fs::symlink_metadata(&joined)
        .map_err(|error| format!("Could not inspect {}: {error}", relative.display()))?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "Refusing to read symlink {} through a clipboard export.",
            relative.display()
        ));
    }
    let canonical = joined
        .canonicalize()
        .map_err(|error| format!("Could not resolve {}: {error}", relative.display()))?;
    if !canonical.starts_with(root) {
        return Err(format!(
            "Refusing to read a path outside the project: {}",
            relative.display()
        ));
    }
    Ok(canonical)
}

fn validate_relative(path: &Path) -> Result<(), String> {
    if is_inspectable_project_path(path) {
        return Ok(());
    }
    Err(format!("Invalid project-relative path: {}", path.display()))
}

fn append_limited(output: &mut String, text: &str) -> Result<(), String> {
    enforce_limit(output.len().saturating_add(text.len()))?;
    output.push_str(text);
    Ok(())
}


fn append_hex_limited(output: &mut String, bytes: &[u8]) -> Result<(), String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let encoded_length = bytes.len().saturating_mul(2).saturating_add(1);
    enforce_limit(output.len().saturating_add(encoded_length))?;
    for byte in bytes {
        output.push(char::from(HEX[(byte >> 4) as usize]));
        output.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    output.push('\n');
    Ok(())
}

fn enforce_limit(bytes: usize) -> Result<(), String> {
    if bytes > MAX_CLIPBOARD_BYTES {
        return Err(format!(
            "Clipboard export exceeds the {} MiB safety limit.",
            MAX_CLIPBOARD_BYTES / (1024 * 1024)
        ));
    }
    Ok(())
}

fn display_directory(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        "the project root".to_owned()
    } else {
        path.display().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::append_hex_limited;

    #[test]
    fn binary_files_receive_a_lossless_text_representation() {
        let mut output = String::new();
        append_hex_limited(&mut output, &[0x00, 0x7f, 0x80, 0xff]).expect("encode bytes");
        assert_eq!(output, "007f80ff\n");
    }
}
