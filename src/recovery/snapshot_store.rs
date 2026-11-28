use crate::core::TweakSessionSnapshot;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

const APP_DATA_DIR_NAME: &str = "sAmavarCHiK";
const SNAPSHOT_FILE_NAME: &str = "snapshot.json";

/// Returns `%ProgramData%\sAmavarCHiK\snapshot.json` (falling back to `%LOCALAPPDATA%` if ProgramData is unset).
pub fn default_snapshot_path() -> PathBuf {
    let base = std::env::var("ProgramData")
        .or_else(|_| std::env::var("LOCALAPPDATA"))
        .unwrap_or_else(|_| r"C:\ProgramData".to_string());
    PathBuf::from(base)
        .join(APP_DATA_DIR_NAME)
        .join(SNAPSHOT_FILE_NAME)
}

/// Loads the persisted [`TweakSessionSnapshot`] from disk, or returns a fresh snapshot if not yet created.
pub fn load_snapshot_or_default(os_build: u32) -> TweakSessionSnapshot {
    load_snapshot_from(&default_snapshot_path(), os_build)
}

pub fn load_snapshot_from(path: &Path, os_build: u32) -> TweakSessionSnapshot {
    match fs::read_to_string(path) {
        Ok(raw) => match TweakSessionSnapshot::from_json(&raw) {
            Ok(mut snap) => {
                snap.os_build = os_build;
                snap
            }
            Err(_) => TweakSessionSnapshot {
                os_build,
                applied_ids: Vec::new(),
            },
        },
        Err(_) => TweakSessionSnapshot {
            os_build,
            applied_ids: Vec::new(),
        },
    }
}

/// Atomically writes [`TweakSessionSnapshot`] to `%ProgramData%\sAmavarCHiK\snapshot.json`
/// so "Revert all my tweaks" survives restarts and PC reboots.
pub fn save_snapshot(snapshot: &TweakSessionSnapshot) -> Result<PathBuf> {
    let path = default_snapshot_path();
    save_snapshot_to(&path, snapshot)?;
    Ok(path)
}

pub fn save_snapshot_to(path: &Path, snapshot: &TweakSessionSnapshot) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create snapshot directory `{}`", parent.display())
        })?;
    }

    let json = snapshot.to_json_pretty()?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json.as_bytes()).with_context(|| {
        format!("Failed to write temporary snapshot `{}`", tmp_path.display())
    })?;

    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path)
        .with_context(|| format!("Failed to persist snapshot `{}`", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reloads_snapshot_across_sessions() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "samavarchik_snap_test_{}",
            std::process::id()
        ));
        let snap_path = tmp_dir.join("snapshot.json");

        let mut snap = TweakSessionSnapshot {
            os_build: 26100,
            applied_ids: Vec::new(),
        };
        snap.record_applied("disable_telemetry");
        snap.record_applied("show_file_extensions");

        save_snapshot_to(&snap_path, &snap).unwrap();
        let reloaded = load_snapshot_from(&snap_path, 26100);
        assert_eq!(reloaded, snap);

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
