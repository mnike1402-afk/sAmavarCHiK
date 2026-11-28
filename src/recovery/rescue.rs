use crate::core::{TaskProgress, Tweak, emit_progress, emit_progress_error, is_cancelled};
use crate::platform::{WindowsVersion, run_hidden};
use crate::recovery::snapshot_store::{load_snapshot_or_default, save_snapshot};
use crate::tweaks::restore_point::{
    RestorePointCreationReport, RestorePointInfo, create_restore_point, list_restore_points,
};
use crate::tweaks::revert_tweak;
use crate::tweaks::services::{start_service, stop_service};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::time::{SystemTime, UNIX_EPOCH};

const WU_SERVICES: &[&str] = &["wuauserv", "bits", "cryptsvc", "msiserver"];

/// Outcome of a recovery or rollback action shown clearly in the Rescue tab.
#[derive(Debug, Clone, Default)]
pub struct RecoveryReport {
    pub summary: String,
    pub details: Vec<String>,
    pub warnings: Vec<String>,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
}

/// RAII guard that ensures stopped Windows Update services are always restarted, even on error or cancel.
struct ServiceRestoreGuard {
    services_to_restart: Vec<&'static str>,
}

impl Drop for ServiceRestoreGuard {
    fn drop(&mut self) {
        for svc in self.services_to_restart.iter().rev() {
            let _ = start_service(svc);
        }
    }
}

/// Resets Windows Update cache (`SoftwareDistribution` and `System32\catroot2`):
/// 1. Stops `wuauserv`, `bits`, `cryptsvc`, `msiserver` cleanly via WinAPI SCM.
/// 2. Renames `SoftwareDistribution` and `catroot2` with a timestamp backup suffix, falling back
///    gracefully to cleaning unlocked sub-items if Windows/Defender still holds a handle.
/// 3. Restarts the services cleanly via RAII guard.
pub fn reset_windows_update_cache(
    progress_tx: Option<&Sender<TaskProgress>>,
    cancel: Option<&AtomicBool>,
) -> Result<RecoveryReport> {
    let mut report = RecoveryReport::default();
    let mut stopped_services = Vec::new();

    emit_progress(
        progress_tx,
        0.10,
        "Останавливаем службы Windows Update (wuauserv, bits, cryptsvc, msiserver)...",
    );

    {
        let mut guard = ServiceRestoreGuard {
            services_to_restart: Vec::new(),
        };

        for svc in WU_SERVICES {
            if is_cancelled(cancel) {
                bail!("Операция отменена пользователем");
            }
            match stop_service(svc) {
                Ok(was_running) => {
                    if was_running {
                        stopped_services.push(*svc);
                        guard.services_to_restart.push(*svc);
                    }
                    report.details.push(format!("Служба {svc} остановлена."));
                }
                Err(err) => {
                    report.warnings.push(format!(
                        "Не удалось остановить службу {svc}: {err}"
                    ));
                }
            }
        }

        let sys_root = PathBuf::from(
            std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string()),
        );
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());

        emit_progress(
            progress_tx,
            0.45,
            "Переименовываем кэш SoftwareDistribution...",
        );
        let sw_dist = sys_root.join("SoftwareDistribution");
        process_cache_folder(&sw_dist, stamp, &mut report, progress_tx);

        if is_cancelled(cancel) {
            bail!("Операция отменена пользователем");
        }

        emit_progress(
            progress_tx,
            0.70,
            "Переименовываем каталог криптографии System32\\catroot2...",
        );
        let catroot2 = sys_root.join("System32").join("catroot2");
        process_cache_folder(&catroot2, stamp, &mut report, progress_tx);

        emit_progress(
            progress_tx,
            0.90,
            "Запускаем службы Windows Update обратно...",
        );
        // Explicitly start core services before guard drops so errors can be surfaced cleanly.
        for svc in guard.services_to_restart.drain(..).rev() {
            if let Err(err) = start_service(svc) {
                report
                    .warnings
                    .push(format!("Служба {svc} не запустилась автоматически: {err}"));
            }
        }
    }

    report.summary = if report.warnings.is_empty() {
        "Кэш Windows Update успешно сброшен.".to_string()
    } else {
        "Кэш Windows Update очищен с предупреждениями (часть файлов была занята системой)."
            .to_string()
    };

    emit_progress(progress_tx, 1.0, &report.summary);
    Ok(report)
}

fn process_cache_folder(
    folder: &Path,
    stamp: u64,
    report: &mut RecoveryReport,
    progress_tx: Option<&Sender<TaskProgress>>,
) {
    if !folder.exists() {
        report
            .details
            .push(format!("Папка {} отсутствует (чисто).", folder.display()));
        return;
    }

    let backup_name = format!(
        "{}.bak.{stamp}",
        folder
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("cache")
    );
    let backup_path = folder.with_file_name(backup_name);

    match fs::rename(folder, &backup_path) {
        Ok(()) => {
            report.details.push(format!(
                "{} -> {}",
                folder.display(),
                backup_path.display()
            ));
        }
        Err(rename_err) => {
            // If another process holds an open handle inside the folder, safely clear unlocked entries inside.
            let msg = format!(
                "Не удалось целиком переименовать {} ({rename_err}); очищаем доступные файлы внутри...",
                folder.display()
            );
            emit_progress_error(progress_tx, 0.60, &msg);
            report.warnings.push(msg);
            let (removed, locked) = clean_unlocked_contents(folder);
            report.details.push(format!(
                "{}: удалено {removed} элементов, пропущено занятых: {locked}.",
                folder.display()
            ));
        }
    }
}

fn clean_unlocked_contents(dir: &Path) -> (usize, usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 1);
    };
    let mut removed = 0usize;
    let mut locked = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        let res = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        if res.is_ok() {
            removed += 1;
        } else {
            locked += 1;
        }
    }
    (removed, locked)
}

/// Resets Windows DNS cache, Winsock catalog, and TCP/IP stack invisibly (`CREATE_NO_WINDOW`).
/// Explicitly sets `needs_reboot = true` in the returned [`RecoveryReport`].
pub fn reset_network_stack(
    progress_tx: Option<&Sender<TaskProgress>>,
    cancel: Option<&AtomicBool>,
) -> Result<RecoveryReport> {
    let mut report = RecoveryReport {
        needs_reboot: true,
        ..Default::default()
    };

    let steps: &[(&str, &[&str], &str, f32)] = &[
        (
            "ipconfig.exe",
            &["/flushdns"],
            "Очищаем DNS-кэш (ipconfig /flushdns)...",
            0.25,
        ),
        (
            "netsh.exe",
            &["winsock", "reset"],
            "Сбрасываем каталог Winsock (netsh winsock reset)...",
            0.55,
        ),
        (
            "netsh.exe",
            &["int", "ip", "reset"],
            "Сбрасываем стек TCP/IP (netsh int ip reset)...",
            0.85,
        ),
    ];

    for (prog, args, label, frac) in steps {
        if is_cancelled(cancel) {
            bail!("Сброс сети отменён пользователем");
        }
        emit_progress(progress_tx, *frac, *label);
        let out = run_hidden(prog, args)
            .with_context(|| format!("Failed to execute {prog} {}", args.join(" ")))?;
        if out.success {
            let msg = out.stdout.trim();
            report.details.push(if msg.is_empty() {
                format!("{prog} {} — OK", args.join(" "))
            } else {
                format!("{prog} {}: {msg}", args.join(" "))
            });
        } else {
            report.warnings.push(format!(
                "{prog} {} завершился с предупреждением: {}",
                args.join(" "),
                out.combined_message()
            ));
        }
    }

    report.summary = "Сетевые настройки сброшены. Для полного применения желательно перезагрузить ПК."
        .to_string();
    emit_progress(progress_tx, 1.0, &report.summary);
    Ok(report)
}

/// Reverts all tweaks saved in `%ProgramData%\sAmavarCHiK\snapshot.json`
/// (or any currently active tweaks in the catalog if no snapshot exists yet),
/// and persists the updated snapshot back to disk.
pub fn revert_all_saved_tweaks(
    catalog: &[Box<dyn Tweak>],
    os: &WindowsVersion,
    progress_tx: Option<&Sender<TaskProgress>>,
    cancel: Option<&AtomicBool>,
) -> Result<RecoveryReport> {
    let mut snapshot = load_snapshot_or_default(os.build);
    let mut report = RecoveryReport::default();

    let target_ids: Vec<String> = if !snapshot.applied_ids.is_empty() {
        snapshot.applied_ids.clone()
    } else {
        catalog
            .iter()
            .filter(|t| os.is_supported() && t.is_supported(os.build))
            .filter(|t| t.is_applied().unwrap_or(false))
            .map(|t| t.id().to_string())
            .collect()
    };

    if target_ids.is_empty() {
        report.summary = "Активных применённых твиков для отката не найдено.".to_string();
        emit_progress(progress_tx, 1.0, &report.summary);
        return Ok(report);
    }

    let total = target_ids.len();
    for (idx, id) in target_ids.iter().enumerate() {
        if is_cancelled(cancel) {
            let _ = save_snapshot(&snapshot);
            bail!("Массовый откат прерван пользователем");
        }

        emit_progress(
            progress_tx,
            idx as f32 / total as f32,
            format!("Откатываем {id} ({}/{total})...", idx + 1),
        );

        let Some(tweak) = catalog.iter().find(|t| t.id() == id) else {
            snapshot.remove_reverted(id);
            continue;
        };

        match revert_tweak(tweak.as_ref(), os, &mut snapshot) {
            Ok(op) => {
                report.needs_explorer_restart |= op.needs_explorer_restart;
                report.needs_reboot |= op.needs_reboot;
                report
                    .details
                    .push(format!("Откачен: {}", tweak.title().ru));
            }
            Err(err) => {
                let msg = format!("Ошибка отката {}: {err}", tweak.id());
                emit_progress_error(progress_tx, (idx + 1) as f32 / total as f32, &msg);
                report.warnings.push(msg);
            }
        }
    }

    save_snapshot(&snapshot)?;

    report.summary = if report.warnings.is_empty() {
        format!("Успешно отменено твиков: {}.", report.details.len())
    } else {
        format!(
            "Откачено твиков: {}, с предупреждениями: {}.",
            report.details.len(),
            report.warnings.len()
        )
    };
    emit_progress(progress_tx, 1.0, &report.summary);
    Ok(report)
}

/// Convenience wrapper for creating a System Restore Point with progress updates.
pub fn create_safety_restore_point(
    description: &str,
    progress_tx: Option<&Sender<TaskProgress>>,
) -> Result<RestorePointCreationReport> {
    emit_progress(
        progress_tx,
        0.20,
        "Проверяем защиту системы на системном диске...",
    );
    let result = create_restore_point(description)?;
    emit_progress(
        progress_tx,
        1.0,
        format!("Точка восстановления «{}» создана.", result.description),
    );
    Ok(result)
}

/// Convenience wrapper for enumerating existing System Restore Points.
pub fn fetch_restore_points() -> Result<Vec<RestorePointInfo>> {
    list_restore_points()
}
