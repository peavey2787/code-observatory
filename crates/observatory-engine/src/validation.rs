use std::{
    fs::{self, File},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use chrono::Utc;
use observatory_config::ValidationCommandConfig;
use observatory_domain::{ValidationRun, ValidationStatus};
use observatory_project_state::ensure_project_state;

const MAX_OUTPUT_CHARS: usize = 48_000;

pub(crate) fn run_all(
    root: &std::path::Path,
    commands: &[ValidationCommandConfig],
) -> Vec<ValidationRun> {
    commands
        .iter()
        .filter(|command| command.enabled)
        .map(|command| run_one(root, command))
        .collect()
}

fn run_one(root: &std::path::Path, config: &ValidationCommandConfig) -> ValidationRun {
    let started = Instant::now();
    let cache = match ensure_project_state(root) {
        Ok(paths) => paths.validation_cache,
        Err(error) => return unavailable(config, started, format!("Could not resolve validation cache: {error}")),
    };
    if let Err(error) = fs::create_dir_all(&cache) {
        return unavailable(config, started, format!("Could not create validation cache: {error}"));
    }
    let token = format!(
        "{}-{}",
        std::process::id(),
        Utc::now().timestamp_nanos_opt().unwrap_or_default()
    );
    let stdout_path = cache.join(format!("{token}.stdout"));
    let stderr_path = cache.join(format!("{token}.stderr"));
    let stdout = match File::create(&stdout_path) {
        Ok(file) => file,
        Err(error) => return unavailable(config, started, format!("Could not capture stdout: {error}")),
    };
    let stderr = match File::create(&stderr_path) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_file(&stdout_path);
            return unavailable(config, started, format!("Could not capture stderr: {error}"));
        }
    };

    let mut child = match Command::new(&config.program)
        .args(&config.args)
        .current_dir(root)
        .env("CODE_OBSERVATORY_VALIDATION", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            let output = collect_output(&stdout_path, &stderr_path);
            return unavailable(
                config,
                started,
                format!("Could not start `{}`: {error}\n{output}", config.program),
            );
        }
    };

    let timeout = Duration::from_secs(config.timeout_seconds.max(1));
    let (status, exit_code, diagnostic) = loop {
        match child.try_wait() {
            Ok(Some(exit)) => {
                let status = if exit.success() {
                    ValidationStatus::Passed
                } else {
                    ValidationStatus::Failed
                };
                break (status, exit.code(), String::new());
            }
            Ok(None) if started.elapsed() >= timeout => {
                let kill_error = child.kill().err();
                let exit_code = child.wait().ok().and_then(|exit| exit.code());
                let diagnostic = kill_error.map_or_else(
                    || format!("Command exceeded {} seconds and was terminated.", timeout.as_secs()),
                    |error| format!(
                        "Command exceeded {} seconds; termination reported: {error}",
                        timeout.as_secs()
                    ),
                );
                break (ValidationStatus::TimedOut, exit_code, diagnostic);
            }
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                break (
                    ValidationStatus::Unavailable,
                    None,
                    format!("Could not observe command status: {error}"),
                );
            }
        }
    };

    let mut output = collect_output(&stdout_path, &stderr_path);
    if !diagnostic.is_empty() {
        if !output.is_empty() {
            output.push('\n');
        }
        output.push_str(&diagnostic);
    }
    ValidationRun {
        name: config.name.clone(),
        status,
        exit_code,
        duration_ms: started.elapsed().as_millis(),
        output: truncate_output(output),
        finished_at: Utc::now(),
    }
}

fn unavailable(
    config: &ValidationCommandConfig,
    started: Instant,
    output: String,
) -> ValidationRun {
    ValidationRun {
        name: config.name.clone(),
        status: ValidationStatus::Unavailable,
        exit_code: None,
        duration_ms: started.elapsed().as_millis(),
        output: truncate_output(output),
        finished_at: Utc::now(),
    }
}

fn collect_output(stdout_path: &std::path::Path, stderr_path: &std::path::Path) -> String {
    let stdout = fs::read_to_string(stdout_path).unwrap_or_default();
    let stderr = fs::read_to_string(stderr_path).unwrap_or_default();
    let _ = fs::remove_file(stdout_path);
    let _ = fs::remove_file(stderr_path);
    match (stdout.trim().is_empty(), stderr.trim().is_empty()) {
        (false, false) => format!("{stdout}\n--- stderr ---\n{stderr}"),
        (false, true) => stdout,
        (true, false) => stderr,
        (true, true) => String::new(),
    }
}

fn truncate_output(output: String) -> String {
    let count = output.chars().count();
    if count <= MAX_OUTPUT_CHARS {
        return output;
    }
    let tail = output.chars().skip(count - MAX_OUTPUT_CHARS).collect::<String>();
    format!("… output truncated to the final {MAX_OUTPUT_CHARS} characters …\n{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_a_successful_command() {
        let temp = tempfile::tempdir().expect("temp directory");
        let run = run_one(
            temp.path(),
            &ValidationCommandConfig {
                name: "true".to_owned(),
                program: "sh".to_owned(),
                args: vec!["-c".to_owned(), "printf passed".to_owned()],
                enabled: true,
                timeout_seconds: 5,
            },
        );
        assert_eq!(run.status, ValidationStatus::Passed);
        assert!(run.output.contains("passed"));
    }
}
