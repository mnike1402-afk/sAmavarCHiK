use crate::apps::catalog::AppEntry;
use crate::core::{TaskProgress, emit_progress, emit_progress_error, is_cancelled};
use crate::error::{SystemError, WingetError};
use crate::platform::{CREATE_NO_WINDOW, decode_windows_bytes, run_hidden, run_powershell};
use anyhow::{Context, Result, bail};
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

/// Live availability status of `winget.exe` on the machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WingetStatus {
    Ready {
        executable: PathBuf,
        version: String,
    },
    MissingOrBroken {
        reason: String,
    },
}

impl WingetStatus {
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }

    pub fn executable(&self) -> Option<&Path> {
        match self {
            Self::Ready { executable, .. } => Some(executable.as_path()),
            Self::MissingOrBroken { .. } => None,
        }
    }
}

/// Fast snapshot of currently installed software IDs and names parsed from a single `winget list` call.
#[derive(Debug, Clone, Default)]
pub struct InstalledAppsCache {
    pub ids_lower: HashSet<String>,
    pub names_lower: HashSet<String>,
    /// Truncated ID prefixes (when winget shortens very long MSIX/ARP strings with `…`).
    pub truncated_id_prefixes: Vec<String>,
    pub total_rows: usize,
}

impl InstalledAppsCache {
    /// Checks instantaneously whether an [`AppEntry`] from the catalog is already installed.
    pub fn is_installed(&self, app: &AppEntry) -> bool {
        let id_lower = app.winget_id.to_ascii_lowercase();
        if self.ids_lower.contains(&id_lower) {
            return true;
        }
        if self
            .truncated_id_prefixes
            .iter()
            .any(|prefix| prefix.len() >= 12 && id_lower.starts_with(prefix))
        {
            return true;
        }
        for alias in app.match_aliases {
            let alias_lower = alias.to_lowercase();
            if self.names_lower.contains(&alias_lower) {
                return true;
            }
            if self
                .ids_lower
                .iter()
                .any(|id| id.starts_with("arp\\") && id.contains(&alias_lower))
            {
                return true;
            }
        }
        false
    }
}

/// Locates a working `winget.exe` across `PATH`, `%LOCALAPPDATA%\Microsoft\WindowsApps`,
/// and `C:\Program Files\WindowsApps\Microsoft.DesktopAppInstaller_*` (newest version first).
pub fn find_winget_executable() -> Option<PathBuf> {
    for candidate in collect_winget_candidates() {
        if probe_winget_version(&candidate).is_some() {
            return Some(candidate);
        }
    }
    None
}

/// Probes `winget.exe` availability and version without showing any console window.
pub fn check_winget_status() -> WingetStatus {
    for candidate in collect_winget_candidates() {
        if let Some(version) = probe_winget_version(&candidate) {
            return WingetStatus::Ready {
                executable: candidate,
                version,
            };
        }
    }
    WingetStatus::MissingOrBroken {
        reason: "winget.exe не найден или не инициализирован (частая ситуация на свежей Windows).".to_string(),
    }
}

fn push_unique_candidate(candidates: &mut Vec<PathBuf>, seen: &mut HashSet<String>, p: PathBuf) {
    let key = p.to_string_lossy().to_ascii_lowercase();
    if seen.insert(key) {
        candidates.push(p);
    }
}

fn collect_winget_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    // 1. %LOCALAPPDATA%\Microsoft\WindowsApps\winget.exe
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local_app_data)
            .join("Microsoft")
            .join("WindowsApps")
            .join("winget.exe");
        if p.exists() {
            push_unique_candidate(&mut candidates, &mut seen, p);
        }
    }

    // 2. PATH lookup via hidden `where.exe winget.exe`
    if let Ok(where_out) = run_hidden("where.exe", &["winget.exe"]) {
        if where_out.success {
            for line in where_out.stdout.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let p = PathBuf::from(trimmed);
                    if p.exists() {
                        push_unique_candidate(&mut candidates, &mut seen, p);
                    }
                }
            }
        }
    }

    // 3. Direct WindowsApps package folder (`C:\Program Files\WindowsApps\Microsoft.DesktopAppInstaller_*\winget.exe`)
    let program_files =
        std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    let windows_apps = PathBuf::from(program_files).join("WindowsApps");
    if let Ok(entries) = std::fs::read_dir(&windows_apps) {
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("Microsoft.DesktopAppInstaller_"))
            })
            .collect();
        // Prefer newest version directory first.
        dirs.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        for dir in dirs {
            let exe = dir.join("winget.exe");
            if exe.exists() {
                push_unique_candidate(&mut candidates, &mut seen, exe);
            }
        }
    }

    // 4. Fallback via PowerShell `Get-AppxPackage Microsoft.DesktopAppInstaller`
    if candidates.is_empty() {
        if let Ok(ps_out) = run_powershell(
            "$pkg = Get-AppxPackage -Name 'Microsoft.DesktopAppInstaller' -ErrorAction SilentlyContinue | Select-Object -First 1; if ($pkg -and $pkg.InstallLocation) { Write-Output $pkg.InstallLocation }",
        ) {
            if ps_out.success {
                for line in ps_out.stdout.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        let exe = PathBuf::from(trimmed).join("winget.exe");
                        if exe.exists() {
                            push_unique_candidate(&mut candidates, &mut seen, exe);
                        }
                    }
                }
            }
        }
    }

    candidates
}

fn probe_winget_version(exe: &Path) -> Option<String> {
    let out = run_winget(exe, &["--version"]).ok()?;
    if !out.success {
        return None;
    }
    let ver = out.stdout.trim();
    if ver.is_empty() {
        None
    } else {
        Some(ver.to_string())
    }
}

/// Executes `winget.exe` invisibly (`CREATE_NO_WINDOW`) and decodes UTF-8/CP866 output cleanly.
pub fn run_winget(winget_exe: &Path, args: &[&str]) -> Result<crate::platform::CommandOutput, SystemError> {
    let mut cmd = Command::new(winget_exe);
    cmd.args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(parent) = winget_exe.parent() {
        if parent
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("windowsapps\\microsoft.desktopappinstaller")
        {
            cmd.current_dir(parent);
        }
    }

    let output = cmd.output().map_err(|source| SystemError::Io {
        action: "run winget.exe",
        source,
    })?;

    Ok(crate::platform::CommandOutput {
        status_code: output.status.code(),
        success: output.status.success(),
        stdout: decode_windows_bytes(&output.stdout),
        stderr: decode_windows_bytes(&output.stderr),
    })
}

/// Automatically installs or repairs Winget (`Microsoft.DesktopAppInstaller`) on a fresh Windows install:
/// 1. Tries re-registering existing `Microsoft.DesktopAppInstaller_8wekyb3d8bbwe` offline first.
/// 2. Downloads the latest `Microsoft.DesktopAppInstaller_8wekyb3d8bbwe.msixbundle` and
///    `DesktopAppInstaller_Dependencies.zip` (`VCLibs.140.00.UWPDesktop` + `Microsoft.UI.Xaml.2.8`)
///    from `microsoft/winget-cli` GitHub Releases (with `aka.ms` fallback) and installs via `Add-AppxPackage`.
/// 3. Resets and updates Winget sources.
pub fn bootstrap_or_repair_winget(
    progress_tx: Option<&Sender<TaskProgress>>,
    cancel: Option<&AtomicBool>,
) -> Result<PathBuf> {
    emit_progress(progress_tx, 0.05, "Проверяем текущее состояние Winget...");
    if is_cancelled(cancel) {
        bail!("Операция отменена пользователем");
    }

    // Step 1: Quick offline re-registration attempt (fixes many fresh Windows 11 installs immediately).
    emit_progress(
        progress_tx,
        0.15,
        "Пробуем перерегистрировать встроенный App Installer...",
    );
    let _ = run_powershell(
        "Add-AppxPackage -RegisterByFamilyName -MainPackage 'Microsoft.DesktopAppInstaller_8wekyb3d8bbwe' -ErrorAction SilentlyContinue",
    );

    if let Some(found) = find_winget_executable() {
        emit_progress(
            progress_tx,
            0.80,
            "Winget найден после перерегистрации, обновляем источники...",
        );
        let _ = reset_winget_sources(&found, progress_tx);
        emit_progress(progress_tx, 1.0, "Winget полностью готов к работе.");
        return Ok(found);
    }

    if is_cancelled(cancel) {
        bail!("Операция отменена пользователем");
    }

    // Step 2: Download official Winget release bundle + VCLibs / UI.Xaml dependencies from microsoft/winget-cli.
    emit_progress(
        progress_tx,
        0.30,
        "Скачиваем актуальный Microsoft.DesktopAppInstaller и зависимости (VCLibs / UI.Xaml)...",
    );

    let install_script = r#"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$tmp = Join-Path $env:TEMP ("samavarchik_winget_" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null

try {
    $headers = @{ 'User-Agent' = 'sAmavarCHiK-Windows-Tweaker' }
    $bundleUrl = $null
    $depsUrl = $null

    try {
        $release = Invoke-RestMethod -Uri 'https://api.github.com/repos/microsoft/winget-cli/releases/latest' -Headers $headers -TimeoutSec 30
        foreach ($asset in $release.assets) {
            if ($asset.name -like '*.msixbundle') {
                $bundleUrl = $asset.browser_download_url
            } elseif ($asset.name -like '*Dependencies.zip') {
                $depsUrl = $asset.browser_download_url
            }
        }
    } catch {
        Write-Warning "GitHub API unavailable, falling back to aka.ms links"
    }

    if (-not $bundleUrl) {
        $bundleUrl = 'https://aka.ms/getwinget'
    }

    $bundlePath = Join-Path $tmp 'Microsoft.DesktopAppInstaller_8wekyb3d8bbwe.msixbundle'
    Invoke-WebRequest -Uri $bundleUrl -OutFile $bundlePath -UseBasicParsing -TimeoutSec 180

    $depPaths = @()
    if ($depsUrl) {
        $depsZip = Join-Path $tmp 'Dependencies.zip'
        $depsDir = Join-Path $tmp 'deps'
        try {
            Invoke-WebRequest -Uri $depsUrl -OutFile $depsZip -UseBasicParsing -TimeoutSec 120
            Expand-Archive -Path $depsZip -DestinationPath $depsDir -Force
            $archDir = Join-Path $depsDir $arch
            if (Test-Path $archDir) {
                $depPaths += Get-ChildItem -Path $archDir -File | Where-Object { $_.Extension -in '.appx', '.msix' } | Select-Object -ExpandProperty FullName
            }
        } catch {
            Write-Warning "Dependencies.zip download failed, will use direct VCLibs fallback"
        }
    }

    if ($depPaths.Count -eq 0) {
        $vclibsUrl = if ($arch -eq 'arm64') {
            'https://aka.ms/Microsoft.VCLibs.arm64.14.00.Desktop.appx'
        } else {
            'https://aka.ms/Microsoft.VCLibs.x64.14.00.Desktop.appx'
        }
        $vclibsPath = Join-Path $tmp 'Microsoft.VCLibs.140.00.UWPDesktop.appx'
        Invoke-WebRequest -Uri $vclibsUrl -OutFile $vclibsPath -UseBasicParsing -TimeoutSec 120
        $depPaths += $vclibsPath
    }

    foreach ($dep in $depPaths) {
        try {
            Add-AppxPackage -Path $dep -ErrorAction SilentlyContinue
        } catch { }
    }

    Add-AppxPackage -Path $bundlePath -ForceApplicationShutdown -ErrorAction Stop
    Write-Output 'WINGET_BUNDLE_INSTALLED'
} finally {
    Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
"#;

    let out = run_powershell(install_script).map_err(|e| WingetError::BootstrapFailed(e.to_string()))?;
    if !out.success {
        return Err(WingetError::BootstrapFailed(out.combined_message()).into());
    }

    if is_cancelled(cancel) {
        bail!("Операция отменена пользователем");
    }

    emit_progress(
        progress_tx,
        0.78,
        "Пакет установлен. Проверяем доступность winget.exe...",
    );

    let exe = find_winget_executable().ok_or_else(|| {
        WingetError::BootstrapFailed(
            "Пакет Microsoft.DesktopAppInstaller установлен, но winget.exe по-прежнему не отвечает.".to_string(),
        )
    })?;

    emit_progress(
        progress_tx,
        0.88,
        "Сбрасываем и обновляем источники пакетов Winget...",
    );
    reset_winget_sources(&exe, progress_tx)?;

    emit_progress(progress_tx, 1.0, "Winget успешно установлен и настроен!");
    Ok(exe)
}

/// Resets and refreshes Winget package sources (`winget source reset --force` + `winget source update`).
pub fn reset_winget_sources(
    winget_exe: &Path,
    progress_tx: Option<&Sender<TaskProgress>>,
) -> Result<()> {
    emit_progress(progress_tx, 0.25, "Сброс источников (winget source reset --force)...");
    let reset = run_winget(
        winget_exe,
        &["source", "reset", "--force", "--disable-interactivity"],
    )?;
    if !reset.success {
        return Err(WingetError::BootstrapFailed(format!(
            "winget source reset failed: {}",
            reset.combined_message()
        ))
        .into());
    }

    emit_progress(progress_tx, 0.70, "Обновление базы пакетов (winget source update)...");
    let update = run_winget(winget_exe, &["source", "update", "--disable-interactivity"])?;
    if !update.success {
        return Err(WingetError::BootstrapFailed(format!(
            "winget source update failed: {}",
            update.combined_message()
        ))
        .into());
    }

    emit_progress(progress_tx, 1.0, "Источники Winget успешно обновлены.");
    Ok(())
}

/// Runs a single `winget list` call and caches all installed package IDs and display names in `HashSet`s.
pub fn fetch_installed_packages(winget_exe: &Path) -> Result<InstalledAppsCache> {
    let out = run_winget(
        winget_exe,
        &["list", "--accept-source-agreements", "--disable-interactivity"],
    )
    .context("Failed to execute winget list")?;

    if !out.success && out.stdout.trim().is_empty() {
        bail!(
            "Не удалось получить список программ через winget: {}",
            out.combined_message()
        );
    }

    Ok(parse_winget_list_output(&out.stdout))
}

/// Parses localized or English `winget list` output cleanly (stripping spinner `\r` artifacts,
/// resolving column bounds dynamically from the header row, and handling `…` truncation).
pub fn parse_winget_list_output(raw: &str) -> InstalledAppsCache {
    let mut cache = InstalledAppsCache::default();

    // Normalize spinner updates: keep only the final `\r` segment on every line.
    let lines: Vec<&str> = raw
        .lines()
        .map(|line| line.rsplit('\r').next().unwrap_or(line))
        .collect();

    let Some(sep_idx) = lines.iter().position(|line| is_table_separator(line)) else {
        return cache;
    };

    if sep_idx == 0 {
        return cache;
    }

    let header_line = lines[sep_idx - 1];
    let col_starts = detect_column_starts(header_line);
    if col_starts.len() < 2 {
        return cache;
    }

    let name_start = col_starts[0];
    let id_start = col_starts[1];
    let version_start = col_starts.get(2).copied();

    for line in &lines[sep_idx + 1..] {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        if chars.len() <= id_start {
            continue;
        }

        let (name_clean, id_clean) = if id_start > 0 && !chars[id_start - 1].is_whitespace() {
            // Wide character (e.g. emoji) shifted display column alignment; fall back to >=2-space splitting.
            let cols = split_by_multi_spaces(line);
            if cols.len() >= 2 {
                (cols[0].to_lowercase(), cols[1].to_string())
            } else {
                continue;
            }
        } else {
            let name_end = id_start.min(chars.len());
            let name: String = chars[name_start.min(name_end)..name_end].iter().collect();
            let id_end = version_start
                .map(|v| v.min(chars.len()))
                .unwrap_or(chars.len());
            let raw_id: String = chars[id_start..id_end].iter().collect();
            (name.trim().to_lowercase(), raw_id.trim().to_string())
        };

        if !name_clean.is_empty() {
            cache.names_lower.insert(name_clean);
        }

        if id_clean.is_empty() {
            continue;
        }

        let id_lower = id_clean.to_ascii_lowercase();
        if let Some(prefix) = id_lower.strip_suffix('…') {
            cache.truncated_id_prefixes.push(prefix.to_string());
        } else {
            cache.ids_lower.insert(id_lower);
        }
        cache.total_rows += 1;
    }

    cache
}

fn split_by_multi_spaces(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let bytes = line.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b' ' {
            let space_start = i;
            while i < bytes.len() && bytes[i] == b' ' {
                i += 1;
            }
            if i - space_start >= 2 {
                let seg = line[start..space_start].trim();
                if !seg.is_empty() {
                    parts.push(seg);
                }
                start = i;
            }
        } else {
            i += 1;
        }
    }
    let tail = line[start..].trim();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.len() >= 20 && trimmed.chars().all(|c| c == '-')
}

/// Detects character start indices of table columns separated by 2 or more spaces.
fn detect_column_starts(header: &str) -> Vec<usize> {
    let chars: Vec<char> = header.chars().collect();
    let mut starts = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        // Skip spaces
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        starts.push(i);
        // Consume until 2+ consecutive spaces or end of header
        while i < chars.len() {
            if chars[i].is_whitespace() {
                let space_start = i;
                while i < chars.len() && chars[i].is_whitespace() {
                    i += 1;
                }
                if i - space_start >= 2 || i >= chars.len() {
                    break;
                }
            } else {
                i += 1;
            }
        }
    }

    starts
}

/// Installs a single package silently via `winget` with all non-interactive flags enabled.
pub fn install_package(winget_exe: &Path, winget_id: &str) -> Result<()> {
    let out = run_winget(
        winget_exe,
        &[
            "install",
            "--id",
            winget_id,
            "--exact",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
    )?;

    if out.success {
        return Ok(());
    }

    // Winget returns 0x8A15002B / 0x8A150061 (-1978335189 / -1978335135) when already installed with no upgrade.
    let lower = out.combined_message().to_ascii_lowercase();
    if matches!(out.status_code, Some(-1978335189) | Some(-1978335135))
        || lower.contains("already installed")
        || lower.contains("уже установлен")
        || lower.contains("no applicable update")
    {
        return Ok(());
    }

    Err(WingetError::InstallFailed {
        package_id: winget_id.to_string(),
        details: out.combined_message(),
    }
    .into())
}

/// Uninstalls a single package silently via `winget`.
pub fn uninstall_package(winget_exe: &Path, winget_id: &str) -> Result<()> {
    let out = run_winget(
        winget_exe,
        &[
            "uninstall",
            "--id",
            winget_id,
            "--exact",
            "--silent",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
    )?;

    if out.success {
        return Ok(());
    }

    let lower = out.combined_message().to_ascii_lowercase();
    if lower.contains("no installed package found") || lower.contains("не найдено ни одного") {
        return Ok(());
    }

    Err(WingetError::InstallFailed {
        package_id: winget_id.to_string(),
        details: out.combined_message(),
    }
    .into())
}

/// Batch-installs selected Winget IDs sequentially with live progress events and cooperative cancellation.
pub fn install_packages_batch(
    winget_exe: &Path,
    package_ids: &[&str],
    progress_tx: Option<&Sender<TaskProgress>>,
    cancel: Option<&AtomicBool>,
) -> Vec<(String, Result<()>)> {
    let total = package_ids.len().max(1);
    let mut results = Vec::with_capacity(package_ids.len());

    for (idx, id) in package_ids.iter().enumerate() {
        if is_cancelled(cancel) {
            emit_progress_error(
                progress_tx,
                idx as f32 / total as f32,
                "Установка прервана пользователем.",
            );
            break;
        }

        let frac_start = idx as f32 / total as f32;
        emit_progress(
            progress_tx,
            frac_start,
            format!("Устанавливаем {id} ({}/{total})...", idx + 1),
        );

        let res = install_package(winget_exe, id);
        match &res {
            Ok(()) => emit_progress(
                progress_tx,
                (idx + 1) as f32 / total as f32,
                format!("Готово: {id}"),
            ),
            Err(err) => emit_progress_error(
                progress_tx,
                (idx + 1) as f32 / total as f32,
                format!("Ошибка {id}: {err}"),
            ),
        }
        results.push(((*id).to_string(), res));
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::catalog::build_app_catalog;

    #[test]
    fn parses_real_winget_list_with_spinners_unicode_and_arp_entries() {
        let sample = concat!(
            "   - \r   \\ \r   | \r                                                                                \r\n",
            "Name                                     Id                                       Version          Available     Source\n",
            "-----------------------------------------------------------------------------------------------------------------------\n",
            "7-Zip 26.00 (x64)                        7zip.7zip                                26.00            26.06         winget\n",
            "Google Chrome                            ARP\\Machine\\X86\\Google Chrome            158.0.8127.37                  \n",
            "Microsoft Visual C++ v14 Redistributabl… Microsoft.VCRedist.2015+.x64             14.51.36247.0    14.52.37029.0 winget\n",
            "Терминал Windows                         Microsoft.WindowsTerminal                1.24.11911.0     1.25.3131.0   winget\n",
            "Very Long Package Name                   Vendor.VeryLongPackageIdentifierPrefix…  1.0.0                          winget\n",
        );

        let cache = parse_winget_list_output(sample);
        assert_eq!(cache.total_rows, 5);
        assert!(cache.ids_lower.contains("7zip.7zip"));
        assert!(cache.ids_lower.contains("microsoft.vcredist.2015+.x64"));
        assert!(cache.ids_lower.contains("microsoft.windowsterminal"));
        assert!(cache.names_lower.contains("терминал windows"));

        let catalog = build_app_catalog();
        let seven_zip = catalog.iter().find(|a| a.winget_id == "7zip.7zip").unwrap();
        let chrome = catalog
            .iter()
            .find(|a| a.winget_id == "Google.Chrome")
            .unwrap();
        let vlc = catalog
            .iter()
            .find(|a| a.winget_id == "VideoLAN.VLC")
            .unwrap();

        assert!(cache.is_installed(seven_zip));
        assert!(cache.is_installed(chrome));
        assert!(!cache.is_installed(vlc));
    }
}
