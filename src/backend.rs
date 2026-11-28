use crate::apps::{
    InstalledAppsCache, WingetStatus, bootstrap_or_repair_winget, build_app_catalog,
    check_winget_status, fetch_installed_packages, install_packages_batch, reset_winget_sources,
};
use crate::core::{
    Language, PresetId, TaskProgress, Tweak, TweakOperationReport, TweakSessionSnapshot,
    TweakState, emit_progress, is_cancelled,
};
use crate::platform::{WindowsVersion, restart_explorer};
use crate::recovery::{
    RecoveryReport, create_safety_restore_point, fetch_restore_points, load_snapshot_or_default,
    reset_network_stack, reset_windows_update_cache, revert_all_saved_tweaks, save_snapshot,
};
use crate::tweaks::{
    RestorePointCreationReport, RestorePointInfo, apply_tweak, build_tweak_catalog, revert_tweak,
    tweaks_for_preset,
};
use anyhow::{Result, bail};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct TweakSetOutcome {
    pub title: String,
    pub result: std::result::Result<TweakOperationReport, String>,
    pub new_state: TweakState,
    pub snapshot_count: usize,
}

#[derive(Debug, Clone)]
pub struct PresetOutcome {
    pub ok_count: usize,
    pub err_count: usize,
    pub errors: Vec<String>,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
    pub cancelled: bool,
    pub states: Vec<(&'static str, TweakState)>,
    pub snapshot_count: usize,
}

#[derive(Debug, Clone)]
pub struct AppInstallOutcome {
    pub winget_present: bool,
    pub ok_count: usize,
    pub err_count: usize,
    pub cancelled: bool,
}

/// Abstract system execution layer allowing sAmavarCHiK
/// to run either against live Windows (`WindowsBackend`) or 100% in memory (`MockBackend`).
pub trait AppBackend: Send + Sync + 'static {
    fn inspect_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
    ) -> (Vec<(&'static str, TweakState)>, usize);

    fn set_tweak(
        &self,
        tweak_id: &'static str,
        apply: bool,
        os: &WindowsVersion,
        lang: Language,
    ) -> Option<TweakSetOutcome>;

    fn apply_preset(
        &self,
        preset: PresetId,
        revert: bool,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> PresetOutcome;

    fn revert_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<(RecoveryReport, Vec<(&'static str, TweakState)>, usize)>;

    fn scan_winget_and_apps(&self) -> (WingetStatus, Option<InstalledAppsCache>);

    fn bootstrap_winget(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<()>;

    fn reset_winget_sources(&self, progress_tx: &Sender<TaskProgress>) -> Result<()>;

    fn install_apps(
        &self,
        winget_ids: &[&'static str],
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> AppInstallOutcome;

    fn fetch_restore_points(&self) -> Result<Vec<RestorePointInfo>>;

    fn create_restore_point(
        &self,
        description: &str,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RestorePointCreationReport>;

    fn reset_windows_update(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport>;

    fn reset_network(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport>;

    fn restart_explorer(&self) -> Result<()>;
}

/// Real Windows production backend executing WinAPI/registry/SCM/PowerShell/Winget operations.
pub struct WindowsBackend {
    catalog: Vec<Box<dyn Tweak>>,
}

impl WindowsBackend {
    pub fn new() -> Self {
        Self {
            catalog: build_tweak_catalog(),
        }
    }
}

impl Default for WindowsBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBackend for WindowsBackend {
    fn inspect_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
    ) -> (Vec<(&'static str, TweakState)>, usize) {
        let states = self
            .catalog
            .iter()
            .map(|t| (t.id(), crate::core::inspect_tweak_state(t.as_ref(), os, lang)))
            .collect();
        let snap = load_snapshot_or_default(os.build);
        (states, snap.applied_ids.len())
    }

    fn set_tweak(
        &self,
        tweak_id: &'static str,
        apply: bool,
        os: &WindowsVersion,
        lang: Language,
    ) -> Option<TweakSetOutcome> {
        let tweak = self.catalog.iter().find(|t| t.id() == tweak_id)?;
        let title = tweak.title().get(lang).to_string();
        let mut snap = load_snapshot_or_default(os.build);
        let op_res = if apply {
            apply_tweak(tweak.as_ref(), os, &mut snap)
        } else {
            revert_tweak(tweak.as_ref(), os, &mut snap)
        };
        let _ = save_snapshot(&snap);
        let new_state = crate::core::inspect_tweak_state(tweak.as_ref(), os, lang);
        Some(TweakSetOutcome {
            title,
            result: op_res.map_err(|e| e.to_string()),
            new_state,
            snapshot_count: snap.applied_ids.len(),
        })
    }

    fn apply_preset(
        &self,
        preset: PresetId,
        revert: bool,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> PresetOutcome {
        let list = tweaks_for_preset(&self.catalog, preset, os);
        let total = list.len().max(1);
        let mut snap = load_snapshot_or_default(os.build);
        let mut ok_count = 0usize;
        let mut err_count = 0usize;
        let mut errors = Vec::new();
        let mut needs_explorer_restart = false;
        let mut needs_reboot = false;
        let mut cancelled = false;

        for (idx, tweak) in list.iter().enumerate() {
            if is_cancelled(Some(cancel)) {
                cancelled = true;
                let _ = progress_tx.send(TaskProgress::error(
                    idx as f32 / total as f32,
                    "Операция отменена пользователем.",
                ));
                break;
            }
            let label = tweak.title().get(lang);
            let _ = progress_tx.send(TaskProgress::info(
                idx as f32 / total as f32,
                format!("({}/{total}) {label}", idx + 1),
            ));

            let res = if revert {
                revert_tweak(*tweak, os, &mut snap)
            } else {
                apply_tweak(*tweak, os, &mut snap)
            };
            match res {
                Ok(rep) => {
                    ok_count += 1;
                    needs_explorer_restart |= rep.needs_explorer_restart;
                    needs_reboot |= rep.needs_reboot;
                }
                Err(err) => {
                    err_count += 1;
                    let msg = format!("{label}: {err}");
                    let _ = progress_tx.send(TaskProgress::error(
                        (idx + 1) as f32 / total as f32,
                        msg.clone(),
                    ));
                    errors.push(msg);
                }
            }
        }

        let _ = save_snapshot(&snap);
        let (states, snapshot_count) = self.inspect_all_tweaks(os, lang);
        PresetOutcome {
            ok_count,
            err_count,
            errors,
            needs_explorer_restart,
            needs_reboot,
            cancelled,
            states,
            snapshot_count,
        }
    }

    fn revert_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<(RecoveryReport, Vec<(&'static str, TweakState)>, usize)> {
        let res = revert_all_saved_tweaks(&self.catalog, os, Some(progress_tx), Some(cancel));
        let (states, snapshot_count) = self.inspect_all_tweaks(os, lang);
        res.map(|report| (report, states, snapshot_count))
    }

    fn scan_winget_and_apps(&self) -> (WingetStatus, Option<InstalledAppsCache>) {
        let status = check_winget_status();
        let cache = status
            .executable()
            .and_then(|exe| fetch_installed_packages(exe).ok());
        (status, cache)
    }

    fn bootstrap_winget(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<()> {
        bootstrap_or_repair_winget(Some(progress_tx), Some(cancel)).map(|_| ())
    }

    fn reset_winget_sources(&self, progress_tx: &Sender<TaskProgress>) -> Result<()> {
        let status = check_winget_status();
        let Some(exe) = status.executable() else {
            bail!("Winget не найден — сначала нажмите «Установить / Починить Winget».");
        };
        reset_winget_sources(exe, Some(progress_tx))
    }

    fn install_apps(
        &self,
        winget_ids: &[&'static str],
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> AppInstallOutcome {
        let status = check_winget_status();
        let Some(exe) = status.executable() else {
            return AppInstallOutcome {
                winget_present: false,
                ok_count: 0,
                err_count: winget_ids.len(),
                cancelled: false,
            };
        };
        let results =
            install_packages_batch(exe, winget_ids, Some(progress_tx), Some(cancel));
        let ok_count = results.iter().filter(|(_, r)| r.is_ok()).count();
        let err_count = results.len() - ok_count;
        AppInstallOutcome {
            winget_present: true,
            ok_count,
            err_count,
            cancelled: is_cancelled(Some(cancel)),
        }
    }

    fn fetch_restore_points(&self) -> Result<Vec<RestorePointInfo>> {
        fetch_restore_points()
    }

    fn create_restore_point(
        &self,
        description: &str,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RestorePointCreationReport> {
        create_safety_restore_point(description, Some(progress_tx))
    }

    fn reset_windows_update(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport> {
        reset_windows_update_cache(Some(progress_tx), Some(cancel))
    }

    fn reset_network(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport> {
        reset_network_stack(Some(progress_tx), Some(cancel))
    }

    fn restart_explorer(&self) -> Result<()> {
        restart_explorer().map_err(anyhow::Error::from)
    }
}

#[derive(Debug, Default)]
struct MockState {
    applied_tweaks: HashSet<String>,
    snapshot: TweakSessionSnapshot,
    winget_ready: bool,
    installed_apps: HashSet<String>,
    restore_points: Vec<RestorePointInfo>,
    next_rp_seq: u32,
    recorded_actions: Vec<String>,
}

/// Pure in-memory backend for UI/E2E testing (`SAMAVARCHIK_MOCK=1`).
/// Emulates all 28 tweaks, all 50 Winget apps, presets, restore points, and rescue tools
/// strictly in memory — never calls WinAPI registry, SCM, PowerShell, filesystem, or Winget.
pub struct MockBackend {
    catalog: Vec<Box<dyn Tweak>>,
    app_catalog_ids: HashSet<String>,
    state: Mutex<MockState>,
    step_delay_ms: u64,
}

impl MockBackend {
    pub fn new() -> Self {
        let catalog = build_tweak_catalog();
        let app_catalog_ids = build_app_catalog()
            .into_iter()
            .map(|a| a.winget_id.to_string())
            .collect();
        Self {
            catalog,
            app_catalog_ids,
            state: Mutex::new(MockState {
                winget_ready: true,
                next_rp_seq: 1,
                ..Default::default()
            }),
            step_delay_ms: 0,
        }
    }

    pub fn with_step_delay_ms(mut self, delay_ms: u64) -> Self {
        self.step_delay_ms = delay_ms;
        self
    }

    pub fn with_preinstalled_apps(self, ids: &[&str]) -> Self {
        if let Ok(mut st) = self.state.lock() {
            for id in ids {
                st.installed_apps.insert((*id).to_string());
            }
        }
        self
    }

    pub fn with_winget_missing(self) -> Self {
        if let Ok(mut st) = self.state.lock() {
            st.winget_ready = false;
        }
        self
    }

    pub fn is_tweak_applied(&self, id: &str) -> bool {
        self.state
            .lock()
            .map(|st| st.applied_tweaks.contains(id))
            .unwrap_or(false)
    }

    pub fn applied_tweaks_count(&self) -> usize {
        self.state
            .lock()
            .map(|st| st.applied_tweaks.len())
            .unwrap_or(0)
    }

    pub fn snapshot_count(&self) -> usize {
        self.state
            .lock()
            .map(|st| st.snapshot.applied_ids.len())
            .unwrap_or(0)
    }

    pub fn is_app_installed(&self, winget_id: &str) -> bool {
        self.state
            .lock()
            .map(|st| {
                st.installed_apps
                    .iter()
                    .any(|id| id.eq_ignore_ascii_case(winget_id))
            })
            .unwrap_or(false)
    }

    pub fn restore_point_count(&self) -> usize {
        self.state
            .lock()
            .map(|st| st.restore_points.len())
            .unwrap_or(0)
    }

    pub fn recorded_actions(&self) -> Vec<String> {
        self.state
            .lock()
            .map(|st| st.recorded_actions.clone())
            .unwrap_or_default()
    }

    fn inspect_locked(
        &self,
        st: &MockState,
        os: &WindowsVersion,
        lang: Language,
    ) -> Vec<(&'static str, TweakState)> {
        self.catalog
            .iter()
            .map(|t| {
                if !os.is_supported() || !t.is_supported(os.build) {
                    let reason = t
                        .build_constraint()
                        .unsupported_reason(os.build, lang)
                        .unwrap_or_else(|| "Unsupported".to_string());
                    (t.id(), TweakState::Unsupported(reason))
                } else if st.applied_tweaks.contains(t.id()) {
                    (t.id(), TweakState::Applied)
                } else {
                    (t.id(), TweakState::NotApplied)
                }
            })
            .collect()
    }

    fn maybe_sleep(&self) {
        if self.step_delay_ms > 0 {
            thread::sleep(Duration::from_millis(self.step_delay_ms));
        }
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBackend for MockBackend {
    fn inspect_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
    ) -> (Vec<(&'static str, TweakState)>, usize) {
        let st = self.state.lock().expect("mock lock");
        let states = self.inspect_locked(&st, os, lang);
        let snap_count = st.snapshot.applied_ids.len();
        (states, snap_count)
    }

    fn set_tweak(
        &self,
        tweak_id: &'static str,
        apply: bool,
        os: &WindowsVersion,
        lang: Language,
    ) -> Option<TweakSetOutcome> {
        let tweak = self.catalog.iter().find(|t| t.id() == tweak_id)?;
        let title = tweak.title().get(lang).to_string();
        let mut st = self.state.lock().expect("mock lock");
        if !os.is_supported() || !tweak.is_supported(os.build) {
            let new_state = self
                .inspect_locked(&st, os, lang)
                .into_iter()
                .find(|(id, _)| *id == tweak_id)
                .map(|(_, s)| s)
                .unwrap_or(TweakState::NotApplied);
            return Some(TweakSetOutcome {
                title,
                result: Err(format!("Unsupported on build {}", os.build)),
                new_state,
                snapshot_count: st.snapshot.applied_ids.len(),
            });
        }

        if apply {
            st.applied_tweaks.insert(tweak_id.to_string());
            st.snapshot.os_build = os.build;
            st.snapshot.record_applied(tweak_id);
            st.recorded_actions.push(format!("apply_tweak:{tweak_id}"));
        } else {
            st.applied_tweaks.remove(tweak_id);
            st.snapshot.remove_reverted(tweak_id);
            st.recorded_actions.push(format!("revert_tweak:{tweak_id}"));
        }

        let new_state = if st.applied_tweaks.contains(tweak_id) {
            TweakState::Applied
        } else {
            TweakState::NotApplied
        };

        Some(TweakSetOutcome {
            title,
            result: Ok(TweakOperationReport {
                tweak_id,
                applied: apply,
                needs_explorer_restart: tweak.requires_explorer_restart(),
                needs_reboot: tweak.requires_reboot(),
            }),
            new_state,
            snapshot_count: st.snapshot.applied_ids.len(),
        })
    }

    fn apply_preset(
        &self,
        preset: PresetId,
        revert: bool,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> PresetOutcome {
        let list = tweaks_for_preset(&self.catalog, preset, os);
        let total = list.len().max(1);
        let mut ok_count = 0usize;
        let mut needs_explorer_restart = false;
        let mut needs_reboot = false;
        let mut cancelled = false;

        for (idx, tweak) in list.iter().enumerate() {
            if is_cancelled(Some(cancel)) {
                cancelled = true;
                let _ = progress_tx.send(TaskProgress::error(
                    idx as f32 / total as f32,
                    "Операция отменена пользователем.",
                ));
                break;
            }
            self.maybe_sleep();
            let _ = progress_tx.send(TaskProgress::info(
                idx as f32 / total as f32,
                format!("({}/{total}) {}", idx + 1, tweak.title().get(lang)),
            ));

            {
                let mut st = self.state.lock().expect("mock lock");
                if revert {
                    st.applied_tweaks.remove(tweak.id());
                    st.snapshot.remove_reverted(tweak.id());
                } else {
                    st.applied_tweaks.insert(tweak.id().to_string());
                    st.snapshot.os_build = os.build;
                    st.snapshot.record_applied(tweak.id());
                }
            }
            ok_count += 1;
            needs_explorer_restart |= tweak.requires_explorer_restart();
            needs_reboot |= tweak.requires_reboot();
        }

        let mut st = self.state.lock().expect("mock lock");
        st.recorded_actions
            .push(format!("preset:{preset:?}:revert={revert}:ok={ok_count}"));
        let states = self.inspect_locked(&st, os, lang);
        let snapshot_count = st.snapshot.applied_ids.len();

        PresetOutcome {
            ok_count,
            err_count: 0,
            errors: Vec::new(),
            needs_explorer_restart,
            needs_reboot,
            cancelled,
            states,
            snapshot_count,
        }
    }

    fn revert_all_tweaks(
        &self,
        os: &WindowsVersion,
        lang: Language,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<(RecoveryReport, Vec<(&'static str, TweakState)>, usize)> {
        let mut report = RecoveryReport::default();
        let ids: Vec<String> = {
            let st = self.state.lock().expect("mock lock");
            if st.snapshot.applied_ids.is_empty() {
                st.applied_tweaks.iter().cloned().collect()
            } else {
                st.snapshot.applied_ids.clone()
            }
        };

        let total = ids.len().max(1);
        let mut reverted = 0usize;
        for (idx, id) in ids.iter().enumerate() {
            if is_cancelled(Some(cancel)) {
                bail!("Операция отменена пользователем");
            }
            self.maybe_sleep();
            emit_progress(
                Some(progress_tx),
                (idx + 1) as f32 / total as f32,
                format!("Откатываем: {id}"),
            );
            if let Some(tweak) = self.catalog.iter().find(|t| t.id() == id) {
                report.needs_explorer_restart |= tweak.requires_explorer_restart();
                report.needs_reboot |= tweak.requires_reboot();
            }
            let mut st = self.state.lock().expect("mock lock");
            st.applied_tweaks.remove(id);
            st.snapshot.remove_reverted(id);
            reverted += 1;
        }

        let mut st = self.state.lock().expect("mock lock");
        st.recorded_actions.push(format!("revert_all:{reverted}"));
        let states = self.inspect_locked(&st, os, lang);
        let snapshot_count = st.snapshot.applied_ids.len();
        report.summary = format!("Откат завершён (Mock): возвращено {reverted} настроек.");
        Ok((report, states, snapshot_count))
    }

    fn scan_winget_and_apps(&self) -> (WingetStatus, Option<InstalledAppsCache>) {
        let st = self.state.lock().expect("mock lock");
        if !st.winget_ready {
            return (
                WingetStatus::MissingOrBroken {
                    reason: "Mock winget missing".to_string(),
                },
                None,
            );
        }
        let mut ids_lower = HashSet::new();
        for id in &st.installed_apps {
            ids_lower.insert(id.to_ascii_lowercase());
        }
        let cache = InstalledAppsCache {
            ids_lower,
            names_lower: HashSet::new(),
            truncated_id_prefixes: Vec::new(),
            total_rows: st.installed_apps.len(),
        };
        (
            WingetStatus::Ready {
                executable: PathBuf::from("mock://winget.exe"),
                version: "v1.10.340 (Mock)".to_string(),
            },
            Some(cache),
        )
    }

    fn bootstrap_winget(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<()> {
        if is_cancelled(Some(cancel)) {
            bail!("Cancelled");
        }
        emit_progress(Some(progress_tx), 1.0, "Mock Winget bootstrap OK");
        let mut st = self.state.lock().expect("mock lock");
        st.winget_ready = true;
        st.recorded_actions.push("bootstrap_winget".to_string());
        Ok(())
    }

    fn reset_winget_sources(&self, progress_tx: &Sender<TaskProgress>) -> Result<()> {
        emit_progress(Some(progress_tx), 1.0, "Mock Winget sources reset OK");
        self.state
            .lock()
            .expect("mock lock")
            .recorded_actions
            .push("reset_winget_sources".to_string());
        Ok(())
    }

    fn install_apps(
        &self,
        winget_ids: &[&'static str],
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> AppInstallOutcome {
        let ready = self.state.lock().expect("mock lock").winget_ready;
        if !ready {
            return AppInstallOutcome {
                winget_present: false,
                ok_count: 0,
                err_count: winget_ids.len(),
                cancelled: false,
            };
        }

        let total = winget_ids.len().max(1);
        let mut ok_count = 0usize;
        let mut err_count = 0usize;
        let mut cancelled = false;

        for (idx, id) in winget_ids.iter().enumerate() {
            if is_cancelled(Some(cancel)) {
                cancelled = true;
                let _ = progress_tx.send(TaskProgress::error(
                    idx as f32 / total as f32,
                    "Установка отменена пользователем.",
                ));
                break;
            }
            self.maybe_sleep();
            emit_progress(
                Some(progress_tx),
                (idx + 1) as f32 / total as f32,
                format!("Устанавливаем (Mock): {id}"),
            );
            if self.app_catalog_ids.contains(*id) {
                let mut st = self.state.lock().expect("mock lock");
                st.installed_apps.insert((*id).to_string());
                st.recorded_actions.push(format!("install_app:{id}"));
                ok_count += 1;
            } else {
                err_count += 1;
            }
        }

        AppInstallOutcome {
            winget_present: true,
            ok_count,
            err_count,
            cancelled,
        }
    }

    fn fetch_restore_points(&self) -> Result<Vec<RestorePointInfo>> {
        Ok(self.state.lock().expect("mock lock").restore_points.clone())
    }

    fn create_restore_point(
        &self,
        description: &str,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RestorePointCreationReport> {
        emit_progress(
            Some(progress_tx),
            0.5,
            "Создаём Mock точку восстановления...",
        );
        let mut st = self.state.lock().expect("mock lock");
        let seq = st.next_rp_seq;
        st.next_rp_seq += 1;
        st.restore_points.push(RestorePointInfo {
            sequence_number: seq,
            description: description.to_string(),
            creation_time: "2026-11-27T22:00:00".to_string(),
            restore_point_type: 12,
        });
        st.recorded_actions
            .push(format!("create_restore_point:{description}"));
        emit_progress(Some(progress_tx), 1.0, "Mock точка восстановления создана.");
        Ok(RestorePointCreationReport {
            description: description.to_string(),
            protection_was_enabled_automatically: false,
        })
    }

    fn reset_windows_update(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport> {
        if is_cancelled(Some(cancel)) {
            bail!("Cancelled");
        }
        emit_progress(Some(progress_tx), 1.0, "Mock WU cache cleared");
        let mut st = self.state.lock().expect("mock lock");
        st.recorded_actions.push("reset_windows_update".to_string());
        Ok(RecoveryReport {
            summary: "Кэш Центра обновлений очищен (Mock).".to_string(),
            ..Default::default()
        })
    }

    fn reset_network(
        &self,
        cancel: &AtomicBool,
        progress_tx: &Sender<TaskProgress>,
    ) -> Result<RecoveryReport> {
        if is_cancelled(Some(cancel)) {
            bail!("Cancelled");
        }
        emit_progress(Some(progress_tx), 1.0, "Mock network & DNS reset");
        let mut st = self.state.lock().expect("mock lock");
        st.recorded_actions.push("reset_network".to_string());
        Ok(RecoveryReport {
            summary: "Сетевые настройки и DNS сброшены (Mock).".to_string(),
            needs_reboot: true,
            ..Default::default()
        })
    }

    fn restart_explorer(&self) -> Result<()> {
        self.state
            .lock()
            .expect("mock lock")
            .recorded_actions
            .push("restart_explorer".to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn sample_win11() -> WindowsVersion {
        WindowsVersion::from_parts(10, 0, 26200, 0, "25H2", "Professional")
    }

    #[test]
    fn mock_backend_handles_full_lifecycle_without_touching_os() {
        let mock = MockBackend::new();
        let os = sample_win11();
        let cancel = AtomicBool::new(false);
        let (tx, _rx) = mpsc::channel();

        let (states, snap_count) = mock.inspect_all_tweaks(&os, Language::Ru);
        assert_eq!(states.len(), 28);
        assert_eq!(snap_count, 0);

        let rp = mock
            .create_restore_point("Before Mock Test", &tx)
            .expect("restore point");
        assert_eq!(rp.description, "Before Mock Test");
        assert_eq!(mock.restore_point_count(), 1);

        let outcome = mock.apply_preset(PresetId::BasicComfort, false, &os, Language::Ru, &cancel, &tx);
        assert!(outcome.ok_count > 0);
        assert_eq!(mock.applied_tweaks_count(), outcome.ok_count);
        assert_eq!(mock.snapshot_count(), outcome.ok_count);

        let (rev_report, _, rev_snap) = mock
            .revert_all_tweaks(&os, Language::Ru, &cancel, &tx)
            .expect("revert all");
        assert_eq!(rev_snap, 0);
        assert_eq!(mock.applied_tweaks_count(), 0);
        assert!(!rev_report.summary.is_empty());

        let inst = mock.install_apps(&["7zip.7zip", "Google.Chrome"], &cancel, &tx);
        assert_eq!(inst.ok_count, 2);
        assert!(mock.is_app_installed("7zip.7zip"));
        assert!(mock.is_app_installed("Google.Chrome"));
    }
}
