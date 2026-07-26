use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::Path,
};

use anyhow::{Context, Result};
use observatory_domain::{RepositoryMetrics, TrendPoint};
use observatory_project_state::ensure_project_state;

const MAX_LOADED_POINTS: usize = 120;

pub(crate) fn record(root: &Path, metrics: &RepositoryMetrics) -> Result<Vec<TrendPoint>> {
    let path = ensure_project_state(root)?.metrics_history;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut points = load(&path)?;
    if points.last().is_none_or(|point| point.metrics != *metrics) {
        let point = TrendPoint {
            captured_at: chrono::Utc::now(),
            metrics: metrics.clone(),
        };
        let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
        writeln!(file, "{}", serde_json::to_string(&point)?)?;
        file.flush()?;
        points.push(point);
    }
    if points.len() > MAX_LOADED_POINTS {
        points.drain(..points.len() - MAX_LOADED_POINTS);
        rewrite(&path, &points)?;
    }
    Ok(points)
}

fn load(path: &Path) -> Result<Vec<TrendPoint>> {
    let Ok(file) = fs::File::open(path) else {
        return Ok(Vec::new());
    };
    let mut points = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(point) = serde_json::from_str::<TrendPoint>(&line) {
            points.push(point);
        }
    }
    if points.len() > MAX_LOADED_POINTS {
        points.drain(..points.len() - MAX_LOADED_POINTS);
    }
    Ok(points)
}

fn rewrite(path: &Path, points: &[TrendPoint]) -> Result<()> {
    let temporary = path.with_extension("jsonl.tmp");
    let mut file = fs::File::create(&temporary)?;
    for point in points {
        writeln!(file, "{}", serde_json::to_string(point)?)?;
    }
    file.flush()?;
    file.sync_all()?;
    fs::rename(&temporary, path).with_context(|| format!("replace {}", path.display()))
}
