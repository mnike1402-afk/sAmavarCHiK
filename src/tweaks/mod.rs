pub mod appx;
pub mod catalog;
pub mod registry;
pub mod restore_point;
pub mod services;

use crate::core::{PresetId, Tweak, TweakOperationReport, TweakSessionSnapshot};
use crate::platform::WindowsVersion;
use anyhow::Result;

pub use catalog::build_tweak_catalog;
pub use restore_point::{
    RestorePointCreationReport, RestorePointInfo, create_restore_point,
    ensure_system_protection_enabled, list_restore_points,
};

/// Returns all tweaks belonging to a 1-click preset that are supported on the detected Windows build.
pub fn tweaks_for_preset<'a>(
    catalog: &'a [Box<dyn Tweak>],
    preset: PresetId,
    os: &WindowsVersion,
) -> Vec<&'a dyn Tweak> {
    catalog
        .iter()
        .filter(|t| os.is_supported() && t.is_supported(os.build) && t.presets().contains(&preset))
        .map(|t| t.as_ref())
        .collect()
}

/// Applies a single tweak safely (verifying OS build compatibility first) and updates the session snapshot.
pub fn apply_tweak(
    tweak: &dyn Tweak,
    os: &WindowsVersion,
    snapshot: &mut TweakSessionSnapshot,
) -> Result<TweakOperationReport> {
    if !os.is_supported() || !tweak.is_supported(os.build) {
        anyhow::bail!(
            "Tweak `{}` is not supported on Windows build {}",
            tweak.id(),
            os.build
        );
    }

    tweak.apply()?;
    snapshot.record_applied(tweak.id());

    Ok(TweakOperationReport {
        tweak_id: tweak.id(),
        applied: true,
        needs_explorer_restart: tweak.requires_explorer_restart(),
        needs_reboot: tweak.requires_reboot(),
    })
}

/// Reverts a single tweak safely and updates the session snapshot.
pub fn revert_tweak(
    tweak: &dyn Tweak,
    os: &WindowsVersion,
    snapshot: &mut TweakSessionSnapshot,
) -> Result<TweakOperationReport> {
    if !os.is_supported() || !tweak.is_supported(os.build) {
        anyhow::bail!(
            "Tweak `{}` is not supported on Windows build {}",
            tweak.id(),
            os.build
        );
    }

    tweak.revert()?;
    snapshot.remove_reverted(tweak.id());

    Ok(TweakOperationReport {
        tweak_id: tweak.id(),
        applied: false,
        needs_explorer_restart: tweak.requires_explorer_restart(),
        needs_reboot: tweak.requires_reboot(),
    })
}

/// Reverts all currently applied tweaks tracked in `snapshot` (or all supported applied tweaks if `snapshot` is empty).
pub fn revert_all_tweaks(
    catalog: &[Box<dyn Tweak>],
    os: &WindowsVersion,
    snapshot: &mut TweakSessionSnapshot,
) -> Vec<Result<TweakOperationReport>> {
    let ids_to_revert: Vec<String> = if snapshot.applied_ids.is_empty() {
        catalog
            .iter()
            .filter(|t| os.is_supported() && t.is_supported(os.build))
            .filter(|t| t.is_applied().unwrap_or(false))
            .map(|t| t.id().to_string())
            .collect()
    } else {
        snapshot.applied_ids.clone()
    };

    let mut results = Vec::new();
    for id in ids_to_revert {
        if let Some(tweak) = catalog.iter().find(|t| t.id() == id) {
            results.push(revert_tweak(tweak.as_ref(), os, snapshot));
        }
    }
    results
}
