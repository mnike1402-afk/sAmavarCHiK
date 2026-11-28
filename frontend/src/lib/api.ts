import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  MOCK_APP_BUNDLES,
  MOCK_APP_CATEGORIES,
  MOCK_APPS,
  MOCK_PRESET_META,
  MOCK_TWEAKS,
} from "@/lib/mockCatalog";
import type {
  AppsInstallResultDto,
  AppsScanDto,
  BootstrapPayload,
  Language,
  LocalizedText,
  PresetExecutionDto,
  ProgressEventPayload,
  RecoveryExecutionDto,
  RestorePointCreatedDto,
  RestorePointInfo,
  ThemeMode,
  TweakDto,
  TweakMutationDto,
  TweaksRefreshDto,
} from "@/types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function t(text: LocalizedText, lang: Language): string {
  return lang === "ru" ? text.ru : text.en;
}

type ProgressListener = (payload: ProgressEventPayload) => void;

class BrowserMockRuntime {
  private tweaks: TweakDto[] = MOCK_TWEAKS.map((item) => ({ ...item }));
  private appliedSnapshots = new Set<string>();
  private installedApps = new Set<string>([
    "7zip.7zip",
    "VideoLAN.VLC",
    "Microsoft.WindowsTerminal",
  ]);
  private wingetReady = true;
  private restorePoints: RestorePointInfo[] = [];
  private sequenceCounter = 100;
  private taskCounter = 0;
  private currentCancel: { cancelled: boolean } | null = null;
  private listeners = new Set<ProgressListener>();
  private fullscreen = false;
  private maximized = true;

  subscribe(fn: ProgressListener): () => void {
    this.listeners.add(fn);
    return () => {
      this.listeners.delete(fn);
    };
  }

  private emit(payload: ProgressEventPayload) {
    for (const listener of this.listeners) {
      listener(payload);
    }
  }

  private nextTask(): { taskId: number; token: { cancelled: boolean } } {
    this.taskCounter += 1;
    const token = { cancelled: false };
    this.currentCancel = token;
    return { taskId: this.taskCounter, token };
  }

  cancel(): boolean {
    if (this.currentCancel && !this.currentCancel.cancelled) {
      this.currentCancel.cancelled = true;
      return true;
    }
    return false;
  }

  private async stepDelay(ms = 35): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve, ms));
  }

  private cloneTweaks(): TweakDto[] {
    return this.tweaks.map((item) => ({ ...item }));
  }

  private buildScan(): AppsScanDto {
    return {
      wingetStatus: this.wingetReady
        ? {
            ready: true,
            version: "v1.9.25200 (Mock)",
            executable: "mock://winget.exe",
            reason: null,
          }
        : {
            ready: false,
            version: null,
            executable: null,
            reason: "Winget не обнаружен в тестовой среде",
          },
      installedAppIds: Array.from(this.installedApps),
    };
  }

  async bootstrap(): Promise<BootstrapPayload> {
    const scan = this.buildScan();
    return {
      appVersion: "2.0.0",
      osSummary: "Windows 11 25H2 (Build 26200) · Professional",
      osGeneration: "Windows 11",
      osBuild: 26200,
      osSupported: true,
      elevated: true,
      mockMode: true,
      tweaks: this.cloneTweaks(),
      presetMeta: MOCK_PRESET_META,
      apps: MOCK_APPS,
      appCategories: MOCK_APP_CATEGORIES,
      appBundles: MOCK_APP_BUNDLES,
      wingetStatus: scan.wingetStatus,
      installedAppIds: scan.installedAppIds,
      snapshotCount: this.appliedSnapshots.size,
      restorePoints: [...this.restorePoints],
    };
  }

  async refreshTweaks(): Promise<TweaksRefreshDto> {
    return {
      tweaks: this.cloneTweaks(),
      snapshotCount: this.appliedSnapshots.size,
    };
  }

  async setTweak(
    tweakId: string,
    apply: boolean,
    lang: Language
  ): Promise<TweakMutationDto> {
    const { taskId } = this.nextTask();
    const target = this.tweaks.find((item) => item.id === tweakId);
    if (!target) {
      throw new Error(`Unknown tweak id: ${tweakId}`);
    }
    const label = t(target.title, lang);
    const title = apply
      ? lang === "ru"
        ? `Применяем твик: ${label}`
        : `Applying tweak: ${label}`
      : lang === "ru"
      ? `Откатываем твик: ${label}`
      : `Reverting tweak: ${label}`;

    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.1,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });

    await this.stepDelay(45);

    target.applied = apply;
    if (apply) {
      this.appliedSnapshots.add(target.id);
    } else {
      this.appliedSnapshots.delete(target.id);
    }

    const summary = apply
      ? lang === "ru"
        ? `Включено: ${label}`
        : `Enabled: ${label}`
      : lang === "ru"
      ? `Отключено: ${label}`
      : `Reverted: ${label}`;

    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart: target.requiresExplorerRestart,
      needsReboot: target.requiresReboot,
    });

    return {
      tweakId: target.id,
      applied: target.applied,
      supported: target.supported,
      unknownError: null,
      snapshotCount: this.appliedSnapshots.size,
      needsExplorerRestart: target.requiresExplorerRestart,
      needsReboot: target.requiresReboot,
      summary,
      success: true,
    };
  }

  async applyPreset(
    presetId: string,
    revert: boolean,
    lang: Language
  ): Promise<PresetExecutionDto> {
    const { taskId, token } = this.nextTask();
    const meta = MOCK_PRESET_META.find((p) => p.id === presetId);
    const presetName = meta ? t(meta.title, lang) : presetId;
    const title = revert
      ? lang === "ru"
        ? `Откатываем пресет «${presetName}»...`
        : `Reverting preset "${presetName}"...`
      : lang === "ru"
      ? `Применяем пресет «${presetName}»...`
      : `Applying preset "${presetName}"...`;

    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });

    const candidates = this.tweaks.filter(
      (item) => item.supported && item.presets.includes(presetId)
    );
    let okCount = 0;
    let needsExplorerRestart = false;
    let needsReboot = false;

    for (let i = 0; i < candidates.length; i += 1) {
      if (token.cancelled) {
        break;
      }
      const item = candidates[i];
      item.applied = !revert;
      if (!revert) {
        this.appliedSnapshots.add(item.id);
      } else {
        this.appliedSnapshots.delete(item.id);
      }
      okCount += 1;
      needsExplorerRestart = needsExplorerRestart || item.requiresExplorerRestart;
      needsReboot = needsReboot || item.requiresReboot;

      this.emit({
        taskId,
        phase: "progress",
        title,
        fraction: (i + 1) / Math.max(1, candidates.length),
        message: `${revert ? "Откат" : "Применение"}: ${t(item.title, lang)}`,
        isError: false,
        success: true,
        needsExplorerRestart: false,
        needsReboot: false,
      });
      await this.stepDelay(22);
    }

    const summary = token.cancelled
      ? lang === "ru"
        ? `Пресет «${presetName}» отменён (обработано: ${okCount}).`
        : `Preset "${presetName}" cancelled (processed: ${okCount}).`
      : revert
      ? lang === "ru"
        ? `Пресет «${presetName}» откачен: ${okCount}, ошибок: 0.`
        : `Preset "${presetName}" reverted: ${okCount}, errors: 0.`
      : lang === "ru"
      ? `Пресет «${presetName}» применён: ${okCount}, ошибок: 0.`
      : `Preset "${presetName}" applied: ${okCount}, errors: 0.`;

    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: token.cancelled,
      success: !token.cancelled,
      needsExplorerRestart,
      needsReboot,
    });

    return {
      tweaks: this.cloneTweaks(),
      snapshotCount: this.appliedSnapshots.size,
      okCount,
      errCount: 0,
      cancelled: token.cancelled,
      needsExplorerRestart,
      needsReboot,
      summary,
    };
  }

  async revertAll(lang: Language): Promise<RecoveryExecutionDto> {
    const { taskId, token } = this.nextTask();
    const title =
      lang === "ru"
        ? "Откатываем применённые твики..."
        : "Reverting applied tweaks...";

    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });

    const applied = this.tweaks.filter((item) => item.applied);
    let reverted = 0;
    let needsExplorerRestart = false;
    let needsReboot = false;

    for (let i = 0; i < applied.length; i += 1) {
      if (token.cancelled) break;
      const item = applied[i];
      item.applied = false;
      this.appliedSnapshots.delete(item.id);
      reverted += 1;
      needsExplorerRestart = needsExplorerRestart || item.requiresExplorerRestart;
      needsReboot = needsReboot || item.requiresReboot;
      this.emit({
        taskId,
        phase: "progress",
        title,
        fraction: (i + 1) / Math.max(1, applied.length),
        message: `${lang === "ru" ? "Откат" : "Reverting"}: ${t(item.title, lang)}`,
        isError: false,
        success: true,
        needsExplorerRestart: false,
        needsReboot: false,
      });
      await this.stepDelay(20);
    }

    this.appliedSnapshots.clear();
    const summary =
      lang === "ru"
        ? `Возвращены стандартные параметры Windows (откачено твиков: ${reverted}).`
        : `Restored Windows defaults (reverted tweaks: ${reverted}).`;

    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart,
      needsReboot,
    });

    return {
      tweaks: this.cloneTweaks(),
      snapshotCount: 0,
      summary,
      warnings: [],
      needsExplorerRestart,
      needsReboot,
      success: true,
    };
  }

  async scanApps(): Promise<AppsScanDto> {
    return this.buildScan();
  }

  async bootstrapWinget(): Promise<AppsScanDto> {
    const { taskId } = this.nextTask();
    const title = "Проверяем и обновляем Winget...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.2,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(80);
    this.wingetReady = true;
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: "Winget готов к работе.",
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    return this.buildScan();
  }

  async resetWingetSources(): Promise<AppsScanDto> {
    const { taskId } = this.nextTask();
    const title = "Обновляем источники пакетов Winget...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.25,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(70);
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: "Источники Winget обновлены.",
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    return this.buildScan();
  }

  async installApps(wingetIds: string[]): Promise<AppsInstallResultDto> {
    const { taskId, token } = this.nextTask();
    const title = `Устанавливаем выбранные программы (${wingetIds.length})...`;
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });

    let okCount = 0;
    for (let i = 0; i < wingetIds.length; i += 1) {
      if (token.cancelled) break;
      const wid = wingetIds[i];
      const app = MOCK_APPS.find((a) => a.wingetId === wid);
      this.installedApps.add(wid);
      okCount += 1;
      this.emit({
        taskId,
        phase: "progress",
        title,
        fraction: (i + 1) / Math.max(1, wingetIds.length),
        message: `Установлено: ${app?.name ?? wid}`,
        isError: false,
        success: true,
        needsExplorerRestart: false,
        needsReboot: false,
      });
      await this.stepDelay(65);
    }

    const summary = token.cancelled
      ? `Установка отменена: установлено ${okCount} из ${wingetIds.length}.`
      : `Установка завершена: успешно ${okCount}, с ошибками 0.`;

    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: token.cancelled,
      success: !token.cancelled,
      needsExplorerRestart: false,
      needsReboot: false,
    });

    return {
      appsScan: this.buildScan(),
      okCount,
      errCount: 0,
      cancelled: token.cancelled,
      summary,
    };
  }

  async createRestorePoint(description: string): Promise<RestorePointCreatedDto> {
    const { taskId } = this.nextTask();
    const cleanDesc = description.trim() || "sAmavarCHiK Safety Backup";
    const title = "Создаём точку восстановления Windows...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.2,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(80);
    this.sequenceCounter += 1;
    const now = new Date();
    const stamp = `${now.toLocaleDateString("ru-RU")} ${now.toLocaleTimeString("ru-RU", {
      hour: "2-digit",
      minute: "2-digit",
    })}`;
    this.restorePoints.unshift({
      sequence_number: this.sequenceCounter,
      description: cleanDesc,
      creation_time: stamp,
      restore_point_type: 12,
    });
    const summary = `Точка восстановления «${cleanDesc}» создана (№${this.sequenceCounter}).`;
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    return {
      description: cleanDesc,
      protectionWasEnabledAutomatically: true,
      restorePoints: [...this.restorePoints],
      summary,
    };
  }

  async fetchRestorePoints(): Promise<RestorePointInfo[]> {
    return [...this.restorePoints];
  }

  async resetWindowsUpdate(): Promise<RecoveryExecutionDto> {
    const { taskId } = this.nextTask();
    const title = "Сбрасываем кэш Центра обновлений Windows...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.25,
      message: "Остановка служб wuauserv / bits...",
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(75);
    const summary = "Кэш SoftwareDistribution очищен, службы обновлений перезапущены.";
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    return {
      tweaks: null,
      snapshotCount: null,
      summary,
      warnings: [],
      needsExplorerRestart: false,
      needsReboot: false,
      success: true,
    };
  }

  async resetNetwork(): Promise<RecoveryExecutionDto> {
    const { taskId } = this.nextTask();
    const title = "Сбрасываем сетевые настройки и DNS...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.25,
      message: "Выполнение netsh winsock reset & ipconfig /flushdns...",
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(75);
    const summary = "Стек Winsock и DNS-кэш успешно сброшены. Может потребоваться перезагрузка.";
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: true,
    });
    return {
      tweaks: null,
      snapshotCount: null,
      summary,
      warnings: [],
      needsExplorerRestart: false,
      needsReboot: true,
      success: true,
    };
  }

  async restartExplorer(): Promise<string> {
    const { taskId } = this.nextTask();
    const title = "Перезапуск Проводника Windows...";
    this.emit({
      taskId,
      phase: "started",
      title,
      fraction: 0.4,
      message: title,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    await this.stepDelay(60);
    const summary = "Проводник Windows (explorer.exe) перезапущен.";
    this.emit({
      taskId,
      phase: "finished",
      title,
      fraction: 1,
      message: summary,
      isError: false,
      success: true,
      needsExplorerRestart: false,
      needsReboot: false,
    });
    return summary;
  }

  toggleFullscreen(): boolean {
    this.fullscreen = !this.fullscreen;
    return this.fullscreen;
  }

  setFullscreen(next: boolean): boolean {
    this.fullscreen = next;
    return this.fullscreen;
  }

  toggleMaximize(): boolean {
    this.maximized = !this.maximized;
    return this.maximized;
  }

  isMaximized(): boolean {
    return this.maximized;
  }
}

const mockRuntime = new BrowserMockRuntime();

export async function listenTaskProgress(
  handler: ProgressListener
): Promise<UnlistenFn> {
  if (isTauriRuntime()) {
    return listen<ProgressEventPayload>("task-progress", (event) => {
      handler(event.payload);
    });
  }
  return mockRuntime.subscribe(handler);
}

export async function getBootstrapData(lang: Language): Promise<BootstrapPayload> {
  if (isTauriRuntime()) {
    return invoke<BootstrapPayload>("get_bootstrap_data", { lang });
  }
  return mockRuntime.bootstrap();
}

export async function refreshTweaks(lang: Language): Promise<TweaksRefreshDto> {
  if (isTauriRuntime()) {
    return invoke<TweaksRefreshDto>("refresh_tweaks", { lang });
  }
  return mockRuntime.refreshTweaks();
}

export async function setTweak(
  tweakId: string,
  apply: boolean,
  lang: Language
): Promise<TweakMutationDto> {
  if (isTauriRuntime()) {
    return invoke<TweakMutationDto>("set_tweak", { tweakId, apply, lang });
  }
  return mockRuntime.setTweak(tweakId, apply, lang);
}

export async function applyPreset(
  preset: string,
  revert: boolean,
  lang: Language
): Promise<PresetExecutionDto> {
  if (isTauriRuntime()) {
    return invoke<PresetExecutionDto>("apply_preset", { preset, revert, lang });
  }
  return mockRuntime.applyPreset(preset, revert, lang);
}

export async function revertAllTweaks(
  lang: Language
): Promise<RecoveryExecutionDto> {
  if (isTauriRuntime()) {
    return invoke<RecoveryExecutionDto>("revert_all_tweaks", { lang });
  }
  return mockRuntime.revertAll(lang);
}

export async function scanWingetAndApps(): Promise<AppsScanDto> {
  if (isTauriRuntime()) {
    return invoke<AppsScanDto>("scan_winget_and_apps");
  }
  return mockRuntime.scanApps();
}

export async function bootstrapWinget(): Promise<AppsScanDto> {
  if (isTauriRuntime()) {
    return invoke<AppsScanDto>("bootstrap_winget");
  }
  return mockRuntime.bootstrapWinget();
}

export async function resetWingetSources(): Promise<AppsScanDto> {
  if (isTauriRuntime()) {
    return invoke<AppsScanDto>("reset_winget_sources");
  }
  return mockRuntime.resetWingetSources();
}

export async function installApps(
  wingetIds: string[]
): Promise<AppsInstallResultDto> {
  if (isTauriRuntime()) {
    return invoke<AppsInstallResultDto>("install_apps", { wingetIds });
  }
  return mockRuntime.installApps(wingetIds);
}

export async function createRestorePoint(
  description?: string
): Promise<RestorePointCreatedDto> {
  const clean = description?.trim() || "sAmavarCHiK Safety Backup";
  if (isTauriRuntime()) {
    return invoke<RestorePointCreatedDto>("create_restore_point", {
      description: clean,
    });
  }
  return mockRuntime.createRestorePoint(clean);
}

export async function fetchRestorePoints(): Promise<RestorePointInfo[]> {
  if (isTauriRuntime()) {
    return invoke<RestorePointInfo[]>("fetch_restore_points");
  }
  return mockRuntime.fetchRestorePoints();
}

export async function resetWindowsUpdate(): Promise<RecoveryExecutionDto> {
  if (isTauriRuntime()) {
    return invoke<RecoveryExecutionDto>("reset_windows_update");
  }
  return mockRuntime.resetWindowsUpdate();
}

export async function resetNetwork(): Promise<RecoveryExecutionDto> {
  if (isTauriRuntime()) {
    return invoke<RecoveryExecutionDto>("reset_network");
  }
  return mockRuntime.resetNetwork();
}

export async function restartExplorer(): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("restart_explorer");
  }
  return mockRuntime.restartExplorer();
}

export async function cancelCurrentTask(): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>("cancel_current_task");
  }
  return mockRuntime.cancel();
}

export async function toggleFullscreenWindow(): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>("toggle_fullscreen");
  }
  return mockRuntime.toggleFullscreen();
}

export async function setFullscreenWindow(fullscreen: boolean): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>("set_fullscreen", { fullscreen });
  }
  return mockRuntime.setFullscreen(fullscreen);
}

export async function minimizeWindow(): Promise<void> {
  if (isTauriRuntime()) {
    await getCurrentWindow().minimize();
  }
}

export async function toggleMaximizeWindow(): Promise<boolean> {
  if (isTauriRuntime()) {
    const win = getCurrentWindow();
    await win.toggleMaximize();
    return win.isMaximized();
  }
  return mockRuntime.toggleMaximize();
}

export async function isWindowMaximized(): Promise<boolean> {
  if (isTauriRuntime()) {
    return getCurrentWindow().isMaximized();
  }
  return mockRuntime.isMaximized();
}

export async function closeWindow(): Promise<void> {
  if (isTauriRuntime()) {
    await getCurrentWindow().close();
  }
}

export async function startDraggingWindow(): Promise<void> {
  if (isTauriRuntime()) {
    await getCurrentWindow().startDragging();
  }
}

export async function setWindowTheme(theme: ThemeMode): Promise<void> {
  if (isTauriRuntime()) {
    await getCurrentWindow().setTheme(theme);
  }
}
