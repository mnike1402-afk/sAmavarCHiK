use crate::state::AppState;
use crate::state::AppStateInner;
use samavarchik::apps::{AppBundle, AppCategory, WingetStatus};
use samavarchik::core::{Language, LocalizedText, PresetId, TaskProgress, TweakState};
use samavarchik::platform::ElevationStatus;
use samavarchik::tweaks::RestorePointInfo;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, mpsc};
use std::thread;
use tauri::{AppHandle, Emitter, State, Window};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEventPayload {
    pub task_id: u64,
    pub phase: &'static str,
    pub title: String,
    pub fraction: f32,
    pub message: String,
    pub is_error: bool,
    pub success: bool,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakDto {
    pub id: &'static str,
    pub title: LocalizedText,
    pub description: LocalizedText,
    pub category: &'static str,
    pub category_label: LocalizedText,
    pub safety: &'static str,
    pub safety_label: LocalizedText,
    pub presets: Vec<&'static str>,
    pub supported: bool,
    pub applied: bool,
    pub unsupported_reason: Option<String>,
    pub unknown_error: Option<String>,
    pub requires_explorer_restart: bool,
    pub requires_reboot: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetMetaDto {
    pub id: &'static str,
    pub title: LocalizedText,
    pub description: LocalizedText,
    pub highlights: [LocalizedText; 3],
    pub tweak_ids: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCategoryDto {
    pub id: &'static str,
    pub label: LocalizedText,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBundleDto {
    pub id: &'static str,
    pub label: LocalizedText,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDto {
    pub winget_id: &'static str,
    pub name: &'static str,
    pub description: LocalizedText,
    pub category: &'static str,
    pub category_label: LocalizedText,
    pub recommended_for_fresh_pc: bool,
    pub bundles: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WingetStatusDto {
    pub ready: bool,
    pub version: Option<String>,
    pub executable: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppsScanDto {
    pub winget_status: WingetStatusDto,
    pub installed_app_ids: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    pub app_version: &'static str,
    pub os_summary: String,
    pub os_generation: String,
    pub os_build: u32,
    pub os_supported: bool,
    pub elevated: bool,
    pub mock_mode: bool,
    pub tweaks: Vec<TweakDto>,
    pub preset_meta: Vec<PresetMetaDto>,
    pub apps: Vec<AppDto>,
    pub app_categories: Vec<AppCategoryDto>,
    pub app_bundles: Vec<AppBundleDto>,
    pub winget_status: WingetStatusDto,
    pub installed_app_ids: Vec<&'static str>,
    pub snapshot_count: usize,
    pub restore_points: Vec<RestorePointInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweaksRefreshDto {
    pub tweaks: Vec<TweakDto>,
    pub snapshot_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakMutationDto {
    pub tweak_id: &'static str,
    pub applied: bool,
    pub supported: bool,
    pub unknown_error: Option<String>,
    pub snapshot_count: usize,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
    pub summary: String,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetExecutionDto {
    pub tweaks: Vec<TweakDto>,
    pub snapshot_count: usize,
    pub ok_count: usize,
    pub err_count: usize,
    pub cancelled: bool,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppsInstallResultDto {
    pub apps_scan: AppsScanDto,
    pub ok_count: usize,
    pub err_count: usize,
    pub cancelled: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePointCreatedDto {
    pub description: String,
    pub protection_was_enabled_automatically: bool,
    pub restore_points: Vec<RestorePointInfo>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryExecutionDto {
    pub tweaks: Option<Vec<TweakDto>>,
    pub snapshot_count: Option<usize>,
    pub summary: String,
    pub warnings: Vec<String>,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
    pub success: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRestorePointArgs {
    pub description: String,
}

fn parse_lang(lang: Option<String>) -> Language {
    match lang.as_deref().map(str::trim) {
        Some(s) if s.eq_ignore_ascii_case("en") => Language::En,
        _ => Language::Ru,
    }
}

pub fn parse_preset_id(raw: &str) -> Result<PresetId, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "basiccomfort" | "basic_comfort" => Ok(PresetId::BasicComfort),
        "gamingmode" | "gaming_mode" => Ok(PresetId::GamingMode),
        "lowendpc" | "low_end_pc" => Ok(PresetId::LowEndPc),
        other => Err(format!("Unknown preset id: {other}")),
    }
}

fn preset_id_str(preset: PresetId) -> &'static str {
    match preset {
        PresetId::BasicComfort => "basic_comfort",
        PresetId::GamingMode => "gaming_mode",
        PresetId::LowEndPc => "low_end_pc",
    }
}

fn tweak_cat_str(cat: samavarchik::core::TweakCategory) -> &'static str {
    match cat {
        samavarchik::core::TweakCategory::Privacy => "privacy",
        samavarchik::core::TweakCategory::Performance => "performance",
        samavarchik::core::TweakCategory::Usability => "usability",
        samavarchik::core::TweakCategory::Cleanup => "cleanup",
    }
}

fn safety_str(safety: samavarchik::core::SafetyLevel) -> &'static str {
    match safety {
        samavarchik::core::SafetyLevel::Safe => "safe",
        samavarchik::core::SafetyLevel::Advanced => "advanced",
    }
}

fn build_tweak_dtos(inner: &AppStateInner, states: Vec<(&'static str, TweakState)>) -> Vec<TweakDto> {
    let state_map: HashMap<&'static str, TweakState> = states.into_iter().collect();
    inner
        .tweak_catalog
        .iter()
        .map(|t| {
            let st = state_map.get(t.id());
            let (supported, applied, unsupported_reason, unknown_error) = match st {
                Some(TweakState::Applied) => (true, true, None, None),
                Some(TweakState::NotApplied) => (true, false, None, None),
                Some(TweakState::Unsupported(reason)) => (false, false, Some(reason.clone()), None),
                Some(TweakState::Unknown(err)) => (true, false, None, Some(err.clone())),
                None => (
                    inner.os.is_supported() && t.is_supported(inner.os.build),
                    false,
                    None,
                    None,
                ),
            };
            TweakDto {
                id: t.id(),
                title: t.title(),
                description: t.description(),
                category: tweak_cat_str(t.category()),
                category_label: t.category().label(),
                safety: safety_str(t.safety()),
                safety_label: t.safety().label(),
                presets: t.presets().iter().copied().map(preset_id_str).collect(),
                supported,
                applied,
                unsupported_reason,
                unknown_error,
                requires_explorer_restart: t.requires_explorer_restart(),
                requires_reboot: t.requires_reboot(),
            }
        })
        .collect()
}

fn build_apps_scan_dto(inner: &AppStateInner) -> AppsScanDto {
    let (status, cache) = inner.backend.scan_winget_and_apps();
    let winget_status = match status {
        WingetStatus::Ready {
            executable,
            version,
        } => WingetStatusDto {
            ready: true,
            version: Some(version),
            executable: Some(executable.display().to_string()),
            reason: None,
        },
        WingetStatus::MissingOrBroken { reason } => WingetStatusDto {
            ready: false,
            version: None,
            executable: None,
            reason: Some(reason),
        },
    };
    let installed_app_ids = cache
        .map(|c| {
            inner
                .app_catalog
                .iter()
                .filter(|a| c.is_installed(a))
                .map(|a| a.winget_id)
                .collect()
        })
        .unwrap_or_default();

    AppsScanDto {
        winget_status,
        installed_app_ids,
    }
}

fn run_with_progress_channel<F, R, P>(
    task_id: u64,
    title: String,
    emit: P,
    work: F,
) -> (R, Option<ProgressEventPayload>)
where
    P: Fn(ProgressEventPayload) + Send + Sync + 'static,
    F: FnOnce(&mpsc::Sender<TaskProgress>) -> R,
{
    emit(ProgressEventPayload {
        task_id,
        phase: "started",
        title: title.clone(),
        fraction: 0.0,
        message: title.clone(),
        is_error: false,
        success: true,
        needs_explorer_restart: false,
        needs_reboot: false,
    });

    let (ptx, prx) = mpsc::channel::<TaskProgress>();
    let emit = Arc::new(emit);
    let emit_fwd = Arc::clone(&emit);
    let title_fwd = title.clone();
    let fwd = thread::spawn(move || {
        while let Ok(p) = prx.recv() {
            emit_fwd(ProgressEventPayload {
                task_id,
                phase: "progress",
                title: title_fwd.clone(),
                fraction: p.fraction,
                message: p.message,
                is_error: p.is_error,
                success: !p.is_error,
                needs_explorer_restart: false,
                needs_reboot: false,
            });
        }
    });

    let res = work(&ptx);
    drop(ptx);
    let _ = fwd.join();
    (res, None)
}

fn emit_finished<P: Fn(ProgressEventPayload)>(
    emit: &P,
    task_id: u64,
    title: String,
    success: bool,
    summary: String,
    needs_explorer_restart: bool,
    needs_reboot: bool,
) {
    emit(ProgressEventPayload {
        task_id,
        phase: "finished",
        title,
        fraction: 1.0,
        message: summary,
        is_error: !success,
        success,
        needs_explorer_restart,
        needs_reboot,
    });
}

fn app_progress_emitter(app: AppHandle) -> impl Fn(ProgressEventPayload) + Send + Sync + Clone + 'static {
    move |payload| {
        let _ = app.emit("task-progress", &payload);
    }
}

// ---------- Core testable execution helpers (used by both #[tauri::command] and integration tests) ----------

pub fn execute_bootstrap(inner: &AppStateInner, lang: Language) -> BootstrapPayload {
    let (states, snapshot_count) = inner.backend.inspect_all_tweaks(&inner.os, lang);
    let tweaks = build_tweak_dtos(inner, states);

    let preset_meta = PresetId::ALL
        .into_iter()
        .map(|preset| {
            let tweak_ids = inner
                .tweak_catalog
                .iter()
                .filter(|t| t.presets().contains(&preset))
                .map(|t| t.id())
                .collect();
            PresetMetaDto {
                id: preset_id_str(preset),
                title: preset.title(),
                description: preset.description(),
                highlights: preset.highlights(),
                tweak_ids,
            }
        })
        .collect();

    let apps = inner
        .app_catalog
        .iter()
        .map(|a| AppDto {
            winget_id: a.winget_id,
            name: a.name,
            description: a.description,
            category: a.category.id(),
            category_label: a.category.label(),
            recommended_for_fresh_pc: a.recommended_for_fresh_pc,
            bundles: a.bundles.iter().copied().map(AppBundle::id).collect(),
        })
        .collect();

    let app_categories = AppCategory::ALL
        .into_iter()
        .map(|c| AppCategoryDto {
            id: c.id(),
            label: c.label(),
        })
        .collect();

    let app_bundles = AppBundle::ALL
        .into_iter()
        .map(|b| AppBundleDto {
            id: b.id(),
            label: b.label(),
        })
        .collect();

    let apps_scan = build_apps_scan_dto(inner);
    let restore_points = inner.backend.fetch_restore_points().unwrap_or_default();

    BootstrapPayload {
        app_version: env!("CARGO_PKG_VERSION"),
        os_summary: inner.os.summary(),
        os_generation: inner.os.generation.display_name().to_string(),
        os_build: inner.os.build,
        os_supported: inner.os.is_supported(),
        elevated: inner.elevation == ElevationStatus::Elevated,
        mock_mode: inner.mock_mode,
        tweaks,
        preset_meta,
        apps,
        app_categories,
        app_bundles,
        winget_status: apps_scan.winget_status,
        installed_app_ids: apps_scan.installed_app_ids,
        snapshot_count,
        restore_points,
    }
}

pub fn execute_set_tweak<P>(
    inner: &AppStateInner,
    tweak_id: &str,
    apply: bool,
    lang: Language,
    emit: P,
) -> Result<TweakMutationDto, String>
where
    P: Fn(ProgressEventPayload) + Send + Sync + 'static,
{
    let Some(static_id) = inner.resolve_tweak_id(tweak_id) else {
        return Err(format!("Unknown tweak id: {tweak_id}"));
    };
    let (task_id, _cancel) = inner.next_task();
    let title = if apply {
        format!("Применяем твик: {static_id}")
    } else {
        format!("Откатываем твик: {static_id}")
    };

    emit(ProgressEventPayload {
        task_id,
        phase: "started",
        title: title.clone(),
        fraction: 0.1,
        message: title.clone(),
        is_error: false,
        success: true,
        needs_explorer_restart: false,
        needs_reboot: false,
    });

    let Some(outcome) = inner.backend.set_tweak(static_id, apply, &inner.os, lang) else {
        return Err(format!("Tweak `{static_id}` not found"));
    };

    let (supported, applied_state, unknown_error) = match outcome.new_state {
        TweakState::Applied => (true, true, None),
        TweakState::NotApplied => (true, false, None),
        TweakState::Unsupported(_) => (false, false, None),
        TweakState::Unknown(e) => (true, false, Some(e)),
    };

    let dto = match outcome.result {
        Ok(rep) => TweakMutationDto {
            tweak_id: static_id,
            applied: applied_state,
            supported,
            unknown_error,
            snapshot_count: outcome.snapshot_count,
            needs_explorer_restart: rep.needs_explorer_restart,
            needs_reboot: rep.needs_reboot,
            summary: if apply {
                format!("Включено: {}", outcome.title)
            } else {
                format!("Отключено: {}", outcome.title)
            },
            success: true,
        },
        Err(err) => TweakMutationDto {
            tweak_id: static_id,
            applied: applied_state,
            supported,
            unknown_error: Some(err.clone()),
            snapshot_count: outcome.snapshot_count,
            needs_explorer_restart: false,
            needs_reboot: false,
            summary: format!("Ошибка на «{}»: {err}", outcome.title),
            success: false,
        },
    };

    emit_finished(
        &emit,
        task_id,
        title,
        dto.success,
        dto.summary.clone(),
        dto.needs_explorer_restart,
        dto.needs_reboot,
    );
    Ok(dto)
}

pub fn execute_apply_preset<P>(
    inner: &AppStateInner,
    preset: PresetId,
    revert: bool,
    lang: Language,
    emit: P,
) -> PresetExecutionDto
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let (task_id, cancel) = inner.next_task();
    let preset_name = preset.title().get(lang);
    let title = if revert {
        format!("Откатываем пресет «{preset_name}»...")
    } else {
        format!("Применяем пресет «{preset_name}»...")
    };

    let (outcome, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner
            .backend
            .apply_preset(preset, revert, &inner.os, lang, &cancel, ptx)
    });

    let tweaks = build_tweak_dtos(inner, outcome.states);
    let summary = if outcome.cancelled {
        format!("Пресет «{preset_name}» отменён (применено: {}).", outcome.ok_count)
    } else if revert {
        format!(
            "Пресет «{preset_name}» откачен: {}, ошибок: {}.",
            outcome.ok_count, outcome.err_count
        )
    } else {
        format!(
            "Пресет «{preset_name}» применён: {}, ошибок: {}.",
            outcome.ok_count, outcome.err_count
        )
    };

    emit_finished(
        &emit,
        task_id,
        title,
        !outcome.cancelled && outcome.err_count == 0,
        summary.clone(),
        outcome.needs_explorer_restart,
        outcome.needs_reboot,
    );

    PresetExecutionDto {
        tweaks,
        snapshot_count: outcome.snapshot_count,
        ok_count: outcome.ok_count,
        err_count: outcome.err_count,
        cancelled: outcome.cancelled,
        needs_explorer_restart: outcome.needs_explorer_restart,
        needs_reboot: outcome.needs_reboot,
        summary,
    }
}

pub fn execute_install_apps<P>(
    inner: &AppStateInner,
    winget_ids: &[String],
    emit: P,
) -> AppsInstallResultDto
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let resolved = inner.resolve_app_ids(winget_ids);
    let (task_id, cancel) = inner.next_task();
    let title = format!("Устанавливаем выбранные программы ({})...", resolved.len());

    let (outcome, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner.backend.install_apps(&resolved, &cancel, ptx)
    });

    let apps_scan = build_apps_scan_dto(inner);
    let summary = if !outcome.winget_present {
        "Winget не найден на системе.".to_string()
    } else if outcome.cancelled {
        format!(
            "Установка отменена: установлено {} из {}.",
            outcome.ok_count,
            resolved.len()
        )
    } else {
        format!(
            "Установка завершена: успешно {}, с ошибками {}.",
            outcome.ok_count, outcome.err_count
        )
    };

    emit_finished(
        &emit,
        task_id,
        title,
        outcome.winget_present && !outcome.cancelled && outcome.err_count == 0,
        summary.clone(),
        false,
        false,
    );

    AppsInstallResultDto {
        apps_scan,
        ok_count: outcome.ok_count,
        err_count: outcome.err_count,
        cancelled: outcome.cancelled,
        summary,
    }
}

pub fn execute_create_restore_point<P>(
    inner: &AppStateInner,
    description: &str,
    emit: P,
) -> Result<RestorePointCreatedDto, String>
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let (task_id, _cancel) = inner.next_task();
    let title = "Создаём точку восстановления Windows...".to_string();
    let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner.backend.create_restore_point(description, ptx)
    });

    match res {
        Ok(report) => {
            let restore_points = inner.backend.fetch_restore_points().unwrap_or_default();
            let auto_note = if report.protection_was_enabled_automatically {
                " (защита на диске C: включена автоматически)"
            } else {
                ""
            };
            let summary = format!(
                "Точка восстановления «{}» создана{auto_note}.",
                report.description
            );
            emit_finished(&emit, task_id, title, true, summary.clone(), false, false);
            Ok(RestorePointCreatedDto {
                description: report.description,
                protection_was_enabled_automatically: report.protection_was_enabled_automatically,
                restore_points,
                summary,
            })
        }
        Err(err) => {
            let msg = format!("Не удалось создать точку восстановления: {err}");
            emit_finished(&emit, task_id, title, false, msg.clone(), false, false);
            Err(msg)
        }
    }
}

pub fn execute_revert_all<P>(
    inner: &AppStateInner,
    lang: Language,
    emit: P,
) -> RecoveryExecutionDto
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let (task_id, cancel) = inner.next_task();
    let title = "Откатываем применённые твики...".to_string();
    let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner.backend.revert_all_tweaks(&inner.os, lang, &cancel, ptx)
    });

    let dto = match res {
        Ok((report, states, snapshot_count)) => RecoveryExecutionDto {
            tweaks: Some(build_tweak_dtos(inner, states)),
            snapshot_count: Some(snapshot_count),
            summary: report.summary,
            success: report.warnings.is_empty(),
            warnings: report.warnings,
            needs_explorer_restart: report.needs_explorer_restart,
            needs_reboot: report.needs_reboot,
        },
        Err(err) => {
            let (states, snapshot_count) = inner.backend.inspect_all_tweaks(&inner.os, lang);
            RecoveryExecutionDto {
                tweaks: Some(build_tweak_dtos(inner, states)),
                snapshot_count: Some(snapshot_count),
                summary: format!("Откат прерван или завершился с ошибкой: {err}"),
                warnings: vec![err.to_string()],
                needs_explorer_restart: false,
                needs_reboot: false,
                success: false,
            }
        }
    };
    emit_finished(
        &emit,
        task_id,
        title,
        dto.success,
        dto.summary.clone(),
        dto.needs_explorer_restart,
        dto.needs_reboot,
    );
    dto
}

pub fn execute_reset_windows_update<P>(inner: &AppStateInner, emit: P) -> RecoveryExecutionDto
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let (task_id, cancel) = inner.next_task();
    let title = "Сбрасываем кэш Центра обновлений Windows...".to_string();
    let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner.backend.reset_windows_update(&cancel, ptx)
    });
    let dto = match res {
        Ok(report) => RecoveryExecutionDto {
            tweaks: None,
            snapshot_count: None,
            summary: report.summary,
            success: report.warnings.is_empty(),
            warnings: report.warnings,
            needs_explorer_restart: false,
            needs_reboot: false,
        },
        Err(err) => RecoveryExecutionDto {
            tweaks: None,
            snapshot_count: None,
            summary: format!("Ошибка сброса кэша обновлений: {err}"),
            warnings: vec![err.to_string()],
            needs_explorer_restart: false,
            needs_reboot: false,
            success: false,
        },
    };
    emit_finished(&emit, task_id, title, dto.success, dto.summary.clone(), false, false);
    dto
}

pub fn execute_reset_network<P>(inner: &AppStateInner, emit: P) -> RecoveryExecutionDto
where
    P: Fn(ProgressEventPayload) + Send + Sync + Clone + 'static,
{
    let (task_id, cancel) = inner.next_task();
    let title = "Сбрасываем сетевые настройки и DNS...".to_string();
    let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
        inner.backend.reset_network(&cancel, ptx)
    });
    let dto = match res {
        Ok(report) => RecoveryExecutionDto {
            tweaks: None,
            snapshot_count: None,
            summary: report.summary,
            success: report.warnings.is_empty(),
            warnings: report.warnings,
            needs_explorer_restart: false,
            needs_reboot: report.needs_reboot,
        },
        Err(err) => RecoveryExecutionDto {
            tweaks: None,
            snapshot_count: None,
            summary: format!("Ошибка сброса сети: {err}"),
            warnings: vec![err.to_string()],
            needs_explorer_restart: false,
            needs_reboot: false,
            success: false,
        },
    };
    emit_finished(
        &emit,
        task_id,
        title,
        dto.success,
        dto.summary.clone(),
        false,
        dto.needs_reboot,
    );
    dto
}

// ---------- Tauri v2 IPC Commands ----------

#[tauri::command]
pub async fn get_bootstrap_data(
    state: State<'_, AppState>,
    lang: Option<String>,
) -> Result<BootstrapPayload, String> {
    let inner = Arc::clone(&state.inner);
    let parsed_lang = parse_lang(lang);
    tauri::async_runtime::spawn_blocking(move || execute_bootstrap(&inner, parsed_lang))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn refresh_tweaks(
    state: State<'_, AppState>,
    lang: Option<String>,
) -> Result<TweaksRefreshDto, String> {
    let inner = Arc::clone(&state.inner);
    let parsed_lang = parse_lang(lang);
    tauri::async_runtime::spawn_blocking(move || {
        let (states, snapshot_count) = inner.backend.inspect_all_tweaks(&inner.os, parsed_lang);
        TweaksRefreshDto {
            tweaks: build_tweak_dtos(&inner, states),
            snapshot_count,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_tweak(
    app: AppHandle,
    state: State<'_, AppState>,
    tweak_id: String,
    apply: bool,
    lang: Option<String>,
) -> Result<TweakMutationDto, String> {
    let inner = Arc::clone(&state.inner);
    let parsed_lang = parse_lang(lang);
    tauri::async_runtime::spawn_blocking(move || {
        execute_set_tweak(&inner, &tweak_id, apply, parsed_lang, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn apply_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    preset: String,
    revert: bool,
    lang: Option<String>,
) -> Result<PresetExecutionDto, String> {
    let parsed_preset = parse_preset_id(&preset)?;
    let inner = Arc::clone(&state.inner);
    let parsed_lang = parse_lang(lang);
    tauri::async_runtime::spawn_blocking(move || {
        execute_apply_preset(
            &inner,
            parsed_preset,
            revert,
            parsed_lang,
            app_progress_emitter(app),
        )
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn revert_all_tweaks(
    app: AppHandle,
    state: State<'_, AppState>,
    lang: Option<String>,
) -> Result<RecoveryExecutionDto, String> {
    let inner = Arc::clone(&state.inner);
    let parsed_lang = parse_lang(lang);
    tauri::async_runtime::spawn_blocking(move || {
        execute_revert_all(&inner, parsed_lang, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn scan_winget_and_apps(state: State<'_, AppState>) -> Result<AppsScanDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || build_apps_scan_dto(&inner))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn bootstrap_winget(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppsScanDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        let (task_id, cancel) = inner.next_task();
        let title = "Устанавливаем и настраиваем Winget...".to_string();
        let emit = app_progress_emitter(app);
        let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
            inner.backend.bootstrap_winget(&cancel, ptx)
        });
        match res {
            Ok(()) => {
                let scan = build_apps_scan_dto(&inner);
                emit_finished(
                    &emit,
                    task_id,
                    title,
                    true,
                    "Winget успешно установлен и обновлён.".to_string(),
                    false,
                    false,
                );
                Ok(scan)
            }
            Err(err) => {
                let msg = format!("Ошибка установки Winget: {err}");
                emit_finished(&emit, task_id, title, false, msg.clone(), false, false);
                Err(msg)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn reset_winget_sources(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppsScanDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        let (task_id, _cancel) = inner.next_task();
        let title = "Сбрасываем и обновляем источники Winget...".to_string();
        let emit = app_progress_emitter(app);
        let (res, _) = run_with_progress_channel(task_id, title.clone(), emit.clone(), |ptx| {
            inner.backend.reset_winget_sources(ptx)
        });
        match res {
            Ok(()) => {
                let scan = build_apps_scan_dto(&inner);
                emit_finished(
                    &emit,
                    task_id,
                    title,
                    true,
                    "Источники Winget успешно обновлены.".to_string(),
                    false,
                    false,
                );
                Ok(scan)
            }
            Err(err) => {
                let msg = format!("Ошибка обновления источников: {err}");
                emit_finished(&emit, task_id, title, false, msg.clone(), false, false);
                Err(msg)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn install_apps(
    app: AppHandle,
    state: State<'_, AppState>,
    winget_ids: Vec<String>,
) -> Result<AppsInstallResultDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        execute_install_apps(&inner, &winget_ids, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_restore_point(
    app: AppHandle,
    state: State<'_, AppState>,
    args: Option<CreateRestorePointArgs>,
    description: Option<String>,
) -> Result<RestorePointCreatedDto, String> {
    let desc = args
        .map(|a| a.description)
        .or(description)
        .unwrap_or_else(|| "sAmavarCHiK Safety Backup".to_string());
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        execute_create_restore_point(&inner, &desc, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_restore_points(
    state: State<'_, AppState>,
) -> Result<Vec<RestorePointInfo>, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        inner
            .backend
            .fetch_restore_points()
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn reset_windows_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RecoveryExecutionDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        execute_reset_windows_update(&inner, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reset_network(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RecoveryExecutionDto, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        execute_reset_network(&inner, app_progress_emitter(app))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn restart_explorer(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let inner = Arc::clone(&state.inner);
    tauri::async_runtime::spawn_blocking(move || {
        let (task_id, _cancel) = inner.next_task();
        let title = "Перезапускаем Проводник Windows...".to_string();
        let emit = app_progress_emitter(app);
        emit(ProgressEventPayload {
            task_id,
            phase: "started",
            title: title.clone(),
            fraction: 0.2,
            message: title.clone(),
            is_error: false,
            success: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        });
        match inner.backend.restart_explorer() {
            Ok(()) => {
                let summary = "Проводник (explorer.exe) перезапущен.".to_string();
                emit_finished(&emit, task_id, title, true, summary.clone(), false, false);
                Ok(summary)
            }
            Err(err) => {
                let msg = format!("Не удалось перезапустить Проводник: {err}");
                emit_finished(&emit, task_id, title, false, msg.clone(), false, false);
                Err(msg)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn cancel_current_task(state: State<'_, AppState>) -> bool {
    state.inner.cancel_current()
}

#[tauri::command]
pub fn toggle_fullscreen(window: Window) -> Result<bool, String> {
    let current = window.is_fullscreen().map_err(|e| e.to_string())?;
    let next = !current;
    window.set_fullscreen(next).map_err(|e| e.to_string())?;
    Ok(next)
}

#[tauri::command]
pub fn set_fullscreen(window: Window, fullscreen: bool) -> Result<bool, String> {
    window
        .set_fullscreen(fullscreen)
        .map_err(|e| e.to_string())?;
    Ok(fullscreen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samavarchik::backend::MockBackend;
    use samavarchik::platform::WindowsVersion;
    use std::sync::Mutex;

    fn sample_win11() -> WindowsVersion {
        WindowsVersion::from_parts(10, 0, 26200, 0, "25H2", "Professional")
    }

    #[test]
    fn tauri_commands_layer_runs_full_mock_flows_safely() {
        let mock = Arc::new(MockBackend::new().with_preinstalled_apps(&["7zip.7zip"]));
        let state = AppState::new_mock(sample_win11(), Arc::clone(&mock));
        let events: Arc<Mutex<Vec<ProgressEventPayload>>> = Arc::new(Mutex::new(Vec::new()));
        let emit_sink = {
            let events = Arc::clone(&events);
            move |p: ProgressEventPayload| {
                events.lock().unwrap().push(p);
            }
        };

        let boot = execute_bootstrap(&state.inner, Language::Ru);
        assert!(boot.mock_mode);
        assert_eq!(boot.tweaks.len(), 28);
        assert_eq!(boot.apps.len(), 50);
        assert_eq!(boot.app_categories.len(), 7);
        assert_eq!(boot.app_bundles.len(), 3);
        assert!(boot.installed_app_ids.contains(&"7zip.7zip"));

        let rp = execute_create_restore_point(&state.inner, "Stage A Test RP", emit_sink.clone())
            .expect("create rp");
        assert_eq!(rp.restore_points.len(), 1);
        assert_eq!(mock.restore_point_count(), 1);

        let preset_res = execute_apply_preset(
            &state.inner,
            PresetId::BasicComfort,
            false,
            Language::Ru,
            emit_sink.clone(),
        );
        assert!(preset_res.ok_count > 0);
        assert_eq!(preset_res.snapshot_count, preset_res.ok_count);
        assert!(events.lock().unwrap().iter().any(|e| e.phase == "finished"));

        let rev = execute_revert_all(&state.inner, Language::Ru, emit_sink.clone());
        assert!(rev.success);
        assert_eq!(rev.snapshot_count, Some(0));
        assert_eq!(mock.applied_tweaks_count(), 0);

        let inst = execute_install_apps(
            &state.inner,
            &["Google.Chrome".to_string(), "Valve.Steam".to_string()],
            emit_sink,
        );
        assert_eq!(inst.ok_count, 2);
        assert!(mock.is_app_installed("Google.Chrome"));
        assert!(mock.is_app_installed("Valve.Steam"));
    }
}
