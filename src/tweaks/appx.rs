use crate::error::TweakError;
use crate::platform::{run_hidden, run_powershell};

/// Specification of a removable & restorable AppX bloatware package.
#[derive(Debug, Clone, Copy)]
pub struct AppxPackageSpec {
    /// Wildcard/exact package name passed to `Get-AppxPackage -Name` (e.g. `Microsoft.BingNews`).
    pub name_pattern: &'static str,
    /// Optional Microsoft Store Winget ID used as fallback if Windows removed the local payload from `WindowsApps`.
    pub msstore_winget_id: Option<&'static str>,
}

/// Checks via hidden PowerShell (`CREATE_NO_WINDOW`) whether any matching AppX package is currently installed for the user.
pub fn are_any_appx_installed(specs: &[AppxPackageSpec]) -> Result<bool, TweakError> {
    if specs.is_empty() {
        return Ok(false);
    }

    let patterns_ps = specs
        .iter()
        .map(|s| format!("'{}'", sanitize_ps_literal(s.name_pattern)))
        .collect::<Vec<_>>()
        .join(", ");

    let script = format!(
        "$found = $false\n\
         foreach ($pat in @({patterns_ps})) {{\n\
           if (Get-AppxPackage -Name $pat -ErrorAction SilentlyContinue) {{\n\
             $found = $true\n\
             break\n\
           }}\n\
         }}\n\
         if ($found) {{ Write-Output 'INSTALLED' }} else {{ Write-Output 'ABSENT' }}"
    );

    let out = run_powershell(&script).map_err(|e| TweakError::AppX {
        package: specs[0].name_pattern.to_string(),
        details: e.to_string(),
    })?;

    if !out.success {
        return Err(TweakError::AppX {
            package: specs[0].name_pattern.to_string(),
            details: out.combined_message(),
        });
    }

    Ok(out.stdout.lines().any(|l| l.trim() == "INSTALLED"))
}

/// Safely removes the specified AppX packages for the current user (`Remove-AppxPackage`)
/// without stripping Microsoft Store infrastructure.
pub fn remove_appx_packages(specs: &[AppxPackageSpec]) -> Result<(), TweakError> {
    if specs.is_empty() {
        return Ok(());
    }

    let patterns_ps = specs
        .iter()
        .map(|s| format!("'{}'", sanitize_ps_literal(s.name_pattern)))
        .collect::<Vec<_>>()
        .join(", ");

    let script = format!(
        "foreach ($pat in @({patterns_ps})) {{\n\
           Get-AppxPackage -Name $pat -ErrorAction SilentlyContinue | ForEach-Object {{\n\
             Remove-AppxPackage -Package $_.PackageFullName -ErrorAction SilentlyContinue\n\
           }}\n\
         }}"
    );

    let out = run_powershell(&script).map_err(|e| TweakError::AppX {
        package: specs[0].name_pattern.to_string(),
        details: e.to_string(),
    })?;

    if !out.success {
        return Err(TweakError::AppX {
            package: specs[0].name_pattern.to_string(),
            details: out.combined_message(),
        });
    }

    Ok(())
}

/// Reverts AppX removal by first re-registering existing manifests from `-AllUsers` / `WindowsApps`,
/// and if unavailable locally, restoring from Microsoft Store via `winget` when an ID is known.
pub fn restore_appx_packages(specs: &[AppxPackageSpec]) -> Result<(), TweakError> {
    for spec in specs {
        let pat = sanitize_ps_literal(spec.name_pattern);
        let script = format!(
            "$pkgs = @(Get-AppxPackage -AllUsers -Name '{pat}' -ErrorAction SilentlyContinue)\n\
             $restored = $false\n\
             foreach ($p in $pkgs) {{\n\
               $manifest = Join-Path $p.InstallLocation 'AppxManifest.xml'\n\
               if ($p.InstallLocation -and (Test-Path $manifest)) {{\n\
                 Add-AppxPackage -DisableDevelopmentMode -Register $manifest -ErrorAction Stop\n\
                 $restored = $true\n\
               }}\n\
             }}\n\
             if ($restored) {{ Write-Output 'RESTORED_LOCAL' }} else {{ Write-Output 'NEEDS_STORE' }}"
        );

        let out = run_powershell(&script).map_err(|e| TweakError::AppX {
            package: spec.name_pattern.to_string(),
            details: e.to_string(),
        })?;

        if !out.success {
            return Err(TweakError::AppX {
                package: spec.name_pattern.to_string(),
                details: out.combined_message(),
            });
        }

        let restored_locally = out.stdout.lines().any(|l| l.trim() == "RESTORED_LOCAL");
        if !restored_locally {
            if let Some(store_id) = spec.msstore_winget_id {
                // Best-effort restore from Microsoft Store if winget is available.
                if let Ok(winget_out) = run_hidden(
                    "winget.exe",
                    &[
                        "install",
                        "--id",
                        store_id,
                        "--source",
                        "msstore",
                        "--accept-package-agreements",
                        "--accept-source-agreements",
                        "--silent",
                    ],
                ) {
                    if !winget_out.success {
                        // Do not fail entire revert loop if offline or Store package deprecated;
                        // surface error only when Store explicitly fails on a non-already-installed code.
                        let msg = winget_out.combined_message();
                        if !msg.to_ascii_lowercase().contains("already installed") {
                            return Err(TweakError::AppX {
                                package: spec.name_pattern.to_string(),
                                details: format!("Local manifest absent and winget restore failed: {msg}"),
                            });
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn sanitize_ps_literal(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '*'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_appx_patterns_safely() {
        assert_eq!(
            sanitize_ps_literal("Microsoft.BingNews*"),
            "Microsoft.BingNews*"
        );
        assert_eq!(
            sanitize_ps_literal("bad'; Remove-Item C:\\"),
            "badRemove-ItemC"
        );
    }
}
