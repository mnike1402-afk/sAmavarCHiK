use crate::error::SystemError;
use crate::platform::run_powershell;
use crate::tweaks::registry::{RegHive, delete_value, read_dword, write_dword};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const SYSTEM_RESTORE_REG: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore";
const SYSTEM_RESTORE_POLICY_REG: &str =
    r"SOFTWARE\Policies\Microsoft\Windows NT\SystemRestore";
const FREQ_VALUE_NAME: &str = "SystemRestorePointCreationFrequency";

/// Metadata about an existing Windows System Restore Point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestorePointInfo {
    pub sequence_number: u32,
    pub description: String,
    pub creation_time: String,
    pub restore_point_type: u32,
}

/// Outcome of creating a Windows System Restore Point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePointCreationReport {
    pub description: String,
    pub protection_was_enabled_automatically: bool,
}

/// RAII guard that temporarily bypasses Windows' 24-hour restore point throttle
/// (`SystemRestorePointCreationFrequency = 0`) and restores the previous registry state on drop.
struct FrequencyThrottleGuard {
    previous_value: Option<u32>,
}

impl FrequencyThrottleGuard {
    fn bypass_24h_limit() -> Result<Self> {
        let previous_value = read_dword(RegHive::Hklm, SYSTEM_RESTORE_REG, FREQ_VALUE_NAME)
            .context("Failed to read SystemRestorePointCreationFrequency")?;
        write_dword(RegHive::Hklm, SYSTEM_RESTORE_REG, FREQ_VALUE_NAME, 0)
            .context("Failed to temporarily bypass 24h restore point limit")?;
        Ok(Self { previous_value })
    }
}

impl Drop for FrequencyThrottleGuard {
    fn drop(&mut self) {
        match self.previous_value {
            Some(prev) => {
                let _ = write_dword(RegHive::Hklm, SYSTEM_RESTORE_REG, FREQ_VALUE_NAME, prev);
            }
            None => {
                let _ = delete_value(RegHive::Hklm, SYSTEM_RESTORE_REG, FREQ_VALUE_NAME);
            }
        }
    }
}

/// Checks whether System Restore is disabled by Group Policy (`DisableSR = 1` or `DisableConfig = 1`).
pub fn is_blocked_by_policy() -> bool {
    let disable_sr = read_dword(RegHive::Hklm, SYSTEM_RESTORE_POLICY_REG, "DisableSR")
        .ok()
        .flatten()
        .unwrap_or(0);
    let disable_cfg = read_dword(RegHive::Hklm, SYSTEM_RESTORE_POLICY_REG, "DisableConfig")
        .ok()
        .flatten()
        .unwrap_or(0);
    disable_sr == 1 || disable_cfg == 1
}

/// Checks whether System Protection is currently enabled (`RPSessionInterval == 1`).
pub fn is_system_protection_enabled() -> bool {
    read_dword(RegHive::Hklm, SYSTEM_RESTORE_REG, "RPSessionInterval")
        .ok()
        .flatten()
        == Some(1)
}

/// Smoothly enables System Protection on the Windows system drive (usually `C:\`) if disabled.
/// Returns `Ok(true)` if protection had to be turned on, `Ok(false)` if it was already enabled.
pub fn ensure_system_protection_enabled() -> Result<bool> {
    if is_blocked_by_policy() {
        bail!(
            "Создание точек восстановления заблокировано групповой политикой Windows (DisableSR / DisableConfig)."
        );
    }

    if is_system_protection_enabled() {
        return Ok(false);
    }

    let sys_drive = system_drive_root();
    let escaped_drive = sys_drive.replace('\'', "''");
    let script = format!("Enable-ComputerRestore -Drive '{escaped_drive}' -ErrorAction Stop");

    let out = run_powershell(&script).context("Failed to execute Enable-ComputerRestore")?;
    if !out.success {
        return Err(SystemError::CommandFailed {
            command: "Enable-ComputerRestore".to_string(),
            code: out.status_code,
            stderr: out.combined_message(),
        }
        .into());
    }

    Ok(true)
}

/// Creates a Windows System Restore Point:
/// 1. Checks policy restrictions.
/// 2. Gently enables System Protection on `C:` (or `%SystemDrive%`) if disabled on fresh Windows.
/// 3. Temporarily bypasses the 24-hour `SystemRestorePointCreationFrequency` limit via an RAII guard.
/// 4. Runs `Checkpoint-Computer` invisibly (`CREATE_NO_WINDOW`) with UTF-8 output.
pub fn create_restore_point(description: &str) -> Result<RestorePointCreationReport> {
    let protection_was_enabled_automatically = ensure_system_protection_enabled()?;
    let _freq_guard = FrequencyThrottleGuard::bypass_24h_limit()?;

    let clean_desc = if description.trim().is_empty() {
        "sAmavarCHiK Safety Backup"
    } else {
        description.trim()
    };
    let escaped_desc = clean_desc.replace('\'', "''");

    let script = format!(
        "Checkpoint-Computer -Description '{escaped_desc}' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop"
    );

    let out = run_powershell(&script).context("Failed to execute Checkpoint-Computer")?;
    if !out.success {
        return Err(SystemError::CommandFailed {
            command: "Checkpoint-Computer".to_string(),
            code: out.status_code,
            stderr: format_restore_error(&out.combined_message()),
        }
        .into());
    }

    Ok(RestorePointCreationReport {
        description: clean_desc.to_string(),
        protection_was_enabled_automatically,
    })
}

/// Lists existing System Restore Points on the machine via hidden PowerShell (`Get-ComputerRestorePoint`).
pub fn list_restore_points() -> Result<Vec<RestorePointInfo>> {
    let script = r#"
$pts = @(Get-ComputerRestorePoint -ErrorAction SilentlyContinue | Select-Object SequenceNumber, Description, CreationTime, RestorePointType)
if ($pts.Count -eq 0) {
    Write-Output '[]'
} else {
    $pts | ConvertTo-Json -Compress
}
"#;
    let out = run_powershell(script)?;
    if !out.success {
        return Err(SystemError::CommandFailed {
            command: "Get-ComputerRestorePoint".to_string(),
            code: out.status_code,
            stderr: out.combined_message(),
        }
        .into());
    }

    let trimmed = out.stdout.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Ok(Vec::new());
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct RawRestorePoint {
        sequence_number: u32,
        description: String,
        creation_time: Option<String>,
        restore_point_type: u32,
    }

    // PowerShell ConvertTo-Json emits a single object rather than an array when count == 1 on PS 5.1.
    let raw_list: Vec<RawRestorePoint> = if trimmed.starts_with('{') {
        vec![serde_json::from_str(trimmed).context("Failed to parse restore point JSON object")?]
    } else {
        serde_json::from_str(trimmed).context("Failed to parse restore point JSON array")?
    };

    Ok(raw_list
        .into_iter()
        .map(|r| RestorePointInfo {
            sequence_number: r.sequence_number,
            description: r.description,
            creation_time: r.creation_time.unwrap_or_default(),
            restore_point_type: r.restore_point_type,
        })
        .collect())
}

fn system_drive_root() -> String {
    let raw = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let trimmed = raw.trim().trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        "C:\\".to_string()
    } else {
        format!("{trimmed}\\")
    }
}

fn format_restore_error(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("shadow") || lower.contains("vss") {
        format!(
            "{raw}\nПодсказка: убедитесь, что служба теневого копирования томов (VSS) не отключена и на системном диске достаточно свободного места."
        )
    } else {
        raw.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_system_drive_root() {
        let root = system_drive_root();
        assert!(root.ends_with('\\'));
        assert!(root.contains(':'));
    }
}
