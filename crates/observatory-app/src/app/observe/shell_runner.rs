use std::path::Path;

#[cfg(target_os = "linux")]
use std::{io::ErrorKind, process::Command};

use crate::app::ObservatoryApp;

use super::file_manager::checked_source;

impl ObservatoryApp {
    pub(super) fn run_shell_script(&mut self, relative: &Path) -> Result<(), String> {
        if !is_shell_script(relative) {
            return Err("Only files ending in .sh can be run from Observe.".to_owned());
        }
        let root = self
            .root
            .clone()
            .ok_or_else(|| "No project is open.".to_owned())?;
        let script = checked_source(&root, relative, false)?;
        if !script.is_file() {
            return Err(format!("{} is not a regular file.", relative.display()));
        }
        launch_shell_script(&script)
    }
}

fn is_shell_script(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("sh"))
}

#[cfg(target_os = "linux")]
fn launch_shell_script(script: &Path) -> Result<(), String> {
    let working_directory = script
        .parent()
        .ok_or_else(|| "The shell script has no parent directory.".to_owned())?;
    let runner = concat!(
        "cd -- \"$1\" || exit 1; ",
        "bash -- \"$2\"; status=$?; ",
        "printf '\\n\\nScript exited with status %s.\\nPress Enter to close this window...' \"$status\"; ",
        "IFS= read -r _; exit \"$status\""
    );
    let mut errors = Vec::new();

    let mut terminal = Command::new("x-terminal-emulator");
    terminal
        .arg("-e")
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    let mut terminal = Command::new("gnome-terminal");
    terminal
        .arg("--working-directory")
        .arg(working_directory)
        .arg("--")
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    let mut terminal = Command::new("konsole");
    terminal
        .arg("--workdir")
        .arg(working_directory)
        .arg("-e")
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    let mut terminal = Command::new("kitty");
    terminal
        .arg("--directory")
        .arg(working_directory)
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    let mut terminal = Command::new("alacritty");
    terminal
        .arg("--working-directory")
        .arg(working_directory)
        .arg("-e")
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    let mut terminal = Command::new("xterm");
    terminal
        .arg("-e")
        .arg("bash")
        .arg("-lc")
        .arg(runner)
        .arg("code-observatory-shell-runner")
        .arg(working_directory)
        .arg(script);
    if try_spawn(&mut terminal, &mut errors) {
        return Ok(());
    }

    if errors.is_empty() {
        Err(
            concat!(
                "No supported terminal emulator was found. Install x-terminal-emulator, ",
                "GNOME Terminal, Konsole, Kitty, Alacritty, or xterm."
            )
            .to_owned(),
        )
    } else {
        Err(format!(
            "Could not launch the shell script in a terminal: {}",
            errors.join("; ")
        ))
    }
}

#[cfg(target_os = "linux")]
fn try_spawn(command: &mut Command, errors: &mut Vec<String>) -> bool {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.spawn() {
        Ok(_) => true,
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => {
            errors.push(format!("{program}: {error}"));
            false
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn launch_shell_script(_script: &Path) -> Result<(), String> {
    Err("Running shell scripts from Observe is currently supported on Linux.".to_owned())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::is_shell_script;

    #[test]
    fn shell_script_detection_requires_sh_extension() {
        assert!(is_shell_script(Path::new("scripts/run.sh")));
        assert!(is_shell_script(Path::new("scripts/RUN.SH")));
        assert!(!is_shell_script(Path::new("scripts/run-linux")));
        assert!(!is_shell_script(Path::new("scripts/run.sh.txt")));
    }
}
