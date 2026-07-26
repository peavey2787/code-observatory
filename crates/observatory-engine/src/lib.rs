mod boundary;
mod corrections;
mod history;
mod regressions;
mod validation;

use std::{path::{Path, PathBuf}, sync::Arc, thread, time::Duration};

use anyhow::{Context, Result};
use crossbeam_channel::{Receiver, Sender, select, tick, unbounded};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use observatory_analysis::{calculate_impact, scan_project};
use observatory_config::{ensure_project_config, load_config};
use observatory_domain::{
    Alert, AlertCode, Evidence, ProjectSnapshot, Severity, ValidationRun, ValidationStatus,
};
use observatory_git::analyze_repository;
use observatory_guard::{evaluate_structure_baselines, initialize_access};
use observatory_project_state::load_project_settings;

#[derive(Debug, Clone)]
pub enum EngineCommand {
    Rescan,
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    Scanning,
    Snapshot(Arc<ProjectSnapshot>),
    Error(String),
}

pub struct EngineHandle {
    command_tx: Sender<EngineCommand>,
    event_rx: Receiver<EngineEvent>,
}

impl EngineHandle {
    pub fn request_scan(&self) {
        let _ = self.command_tx.send(EngineCommand::Rescan);
    }

    #[must_use]
    pub fn events(&self) -> &Receiver<EngineEvent> {
        &self.event_rx
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        let _ = self.command_tx.send(EngineCommand::Shutdown);
    }
}

pub fn start_engine(root: PathBuf) -> Result<EngineHandle> {
    ensure_project_config(&root)?;
    let (command_tx, command_rx) = unbounded();
    let (event_tx, event_rx) = unbounded();
    thread::Builder::new()
        .name("code-observatory-reviewer".to_owned())
        .spawn(move || worker(root, command_rx, event_tx))
        .context("start background review engine")?;
    Ok(EngineHandle { command_tx, event_rx })
}

fn worker(root: PathBuf, command_rx: Receiver<EngineCommand>, event_tx: Sender<EngineEvent>) {
    let (watch_tx, watch_rx) = unbounded();
    let mut watcher = create_watcher(watch_tx).ok();
    if let Some(watcher) = watcher.as_mut() {
        if let Err(error) = watcher.watch(&root, RecursiveMode::Recursive) {
            let _ = event_tx.send(EngineEvent::Error(format!("Filesystem watcher unavailable: {error}")));
        }
    }

    review(&root, &event_tx);
    let periodic_seconds = load_config(&root)
        .map(|config| config.advanced.periodic_rescan_seconds)
        .unwrap_or(30)
        .max(5);
    let periodic = tick(Duration::from_secs(periodic_seconds));

    loop {
        select! {
            recv(command_rx) -> command => match command {
                Ok(EngineCommand::Rescan) => review(&root, &event_tx),
                Ok(EngineCommand::Shutdown) | Err(_) => break,
            },
            recv(watch_rx) -> event => {
                if let Ok(event) = event {
                    if automatic_review_enabled(&root) && should_review(&root, &event) {
                        let debounce = load_config(&root)
                            .map(|config| config.basic.watch_debounce_ms)
                            .unwrap_or(650);
                        thread::sleep(Duration::from_millis(debounce));
                        while watch_rx.try_recv().is_ok() {}
                        review(&root, &event_tx);
                    }
                }
            },
            recv(periodic) -> _ => {
                if automatic_review_enabled(&root) {
                    review(&root, &event_tx);
                }
            },
        }
    }
}

fn automatic_review_enabled(root: &Path) -> bool {
    load_config(root)
        .map(|config| config.basic.automatic_review)
        .unwrap_or(true)
}

fn create_watcher(watch_tx: Sender<Event>) -> notify::Result<RecommendedWatcher> {
    notify::recommended_watcher(move |result| {
        if let Ok(event) = result {
            let _ = watch_tx.send(event);
        }
    })
}

fn review(root: &Path, event_tx: &Sender<EngineEvent>) {
    let _ = event_tx.send(EngineEvent::Scanning);
    match build_snapshot(root) {
        Ok(snapshot) => {
            let _ = event_tx.send(EngineEvent::Snapshot(Arc::new(snapshot)));
        }
        Err(error) => {
            let _ = event_tx.send(EngineEvent::Error(format!("Review failed: {error:#}")));
        }
    }
}

fn build_snapshot(root: &Path) -> Result<ProjectSnapshot> {
    let config = load_config(root)?;
    let mut snapshot = scan_project(root, &config)?;
    match analyze_repository(root, &config) {
        Ok((git, coupling)) => {
            snapshot.git = git;
            snapshot.temporal_coupling = coupling;
        }
        Err(error) => snapshot.alerts.push(engine_alert("Git analysis failed", error.to_string())),
    }
    boundary::enforce(&mut snapshot).context("validate project boundary before analysis")?;
    match evaluate_structure_baselines(&snapshot, &config) {
        Ok(mut alerts) => snapshot.alerts.append(&mut alerts),
        Err(error) => snapshot.alerts.push(engine_alert("Structure lock evaluation failed", error.to_string())),
    }
    match initialize_access(root, config.basic.agent_access.default_mode) {
        Ok(state) => snapshot.agent_access = state.mode,
        Err(error) => snapshot.alerts.push(engine_alert("Agent access state failed", error.to_string())),
    }
    match load_project_settings(root) {
        Ok(settings) => {
            let correction_alerts = corrections::apply(&mut snapshot, &settings);
            snapshot.alerts.extend(correction_alerts);
        }
        Err(error) => snapshot
            .alerts
            .push(engine_alert("Project settings failed", error.to_string())),
    }
    snapshot.affected = calculate_impact(&snapshot, &config);
    boundary::enforce(&mut snapshot).context("validate final impact boundary")?;
    match history::record(root, &snapshot.metrics) {
        Ok(points) => {
            snapshot.trends = points;
            snapshot.alerts.extend(regressions::evaluate(
                &snapshot.trends,
                &config.advanced.regressions,
            ));
        }
        Err(error) => snapshot.alerts.push(engine_alert("Metric history failed", error.to_string())),
    }
    snapshot.validation_runs = validation::run_all(root, &config.advanced.validation_commands);
    snapshot.alerts.extend(snapshot.validation_runs.iter().filter_map(validation_alert));
    snapshot.alerts.sort_by(|left, right| right.severity.cmp(&left.severity));
    Ok(snapshot)
}

fn engine_alert(title: &str, message: String) -> Alert {
    Alert {
        severity: Severity::Warning,
        code: AlertCode::AnalysisFailure,
        title: title.to_owned(),
        message,
        evidence: Evidence {
            file_id: None,
            symbol_id: None,
            path: None,
            range: None,
            observed: None,
            expected: None,
        },
    }
}

fn should_review(root: &Path, event: &Event) -> bool {
    event.paths.iter().any(|path| {
        let relative = path.strip_prefix(root).unwrap_or(path);
        !is_high_churn_path(relative)
    })
}

fn is_high_churn_path(path: &Path) -> bool {
    path.components().any(|component| {
        component.as_os_str().to_str().is_some_and(|name| {
            name.starts_with(".code-observatory-")
                || matches!(
                    name,
                    ".git"
                        | ".observatory"
                        | "target"
                        | "node_modules"
                        | "vendor"
                        | ".venv"
                        | ".pytest_cache"
                        | "__pycache__"
                )
        })
    })
}

fn validation_alert(run: &ValidationRun) -> Option<Alert> {
    let severity = match run.status {
        ValidationStatus::Passed => return None,
        ValidationStatus::Failed => Severity::Error,
        ValidationStatus::TimedOut | ValidationStatus::Unavailable => Severity::Warning,
    };
    let detail = run.output.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("No command output");
    Some(Alert {
        severity,
        code: AlertCode::GitRegressionRisk,
        title: format!("Validation {}: {}", run.status.label(), run.name),
        message: format!("{} ({} ms): {detail}", run.status.label(), run.duration_ms),
        evidence: Evidence {
            file_id: None,
            symbol_id: None,
            path: None,
            range: None,
            observed: run.exit_code.map(|code| format!("exit code {code}")),
            expected: Some("validation command should pass".to_owned()),
        },
    })
}
