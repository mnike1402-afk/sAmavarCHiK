import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  ChevronDown,
  ChevronUp,
  FolderSync,
  RotateCw,
  ShieldCheck,
  Terminal,
  Trash2,
  X,
  XOctagon,
} from "lucide-react";
import { AppsView } from "@/components/AppsView";
import { QuickStartView } from "@/components/QuickStartView";
import { RescueView } from "@/components/RescueView";
import { Sidebar } from "@/components/Sidebar";
import { TitleBar } from "@/components/TitleBar";
import { TweaksView } from "@/components/TweaksView";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog";
import { Progress } from "@/components/ui/progress";
import { TooltipProvider } from "@/components/ui/tooltip";
import {
  applyPreset,
  bootstrapWinget,
  cancelCurrentTask,
  closeWindow,
  createRestorePoint,
  fetchRestorePoints,
  getBootstrapData,
  installApps,
  isWindowMaximized,
  listenTaskProgress,
  minimizeWindow,
  refreshTweaks,
  resetNetwork,
  resetWindowsUpdate,
  resetWingetSources,
  restartExplorer,
  revertAllTweaks,
  scanWingetAndApps,
  setFullscreenWindow,
  setTweak,
  setWindowTheme,
  toggleFullscreenWindow,
  toggleMaximizeWindow,
} from "@/lib/api";
import { cn } from "@/lib/utils";
import type {
  BootstrapPayload,
  Language,
  LogEntry,
  NavTab,
  PendingTweakAction,
  ThemeMode,
} from "@/types";

function nowStamp(): string {
  return new Date().toLocaleTimeString("ru-RU", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export default function App() {
  const [lang, setLang] = useState<Language>("ru");
  const [theme, setTheme] = useState<ThemeMode>("dark");
  const [activeTab, setActiveTab] = useState<NavTab>("quickstart");
  const [data, setData] = useState<BootstrapPayload | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [busy, setBusy] = useState(false);
  const [progressFraction, setProgressFraction] = useState(0);
  const [statusMessage, setStatusMessage] = useState("Готово к работе");
  const [statusIsError, setStatusIsError] = useState(false);

  const [needsExplorerRestart, setNeedsExplorerRestart] = useState(false);
  const [needsReboot, setNeedsReboot] = useState(false);

  const [isFullscreen, setIsFullscreen] = useState(false);
  const [isMaximized, setIsMaximized] = useState(true);

  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [logOpen, setLogOpen] = useState(false);
  const logSeqRef = useRef(0);
  const logEndRef = useRef<HTMLDivElement | null>(null);

  const [promptedRestorePoint, setPromptedRestorePoint] = useState(false);
  const [pendingAction, setPendingAction] = useState<PendingTweakAction | null>(null);

  const appendLog = useCallback((text: string, isError = false) => {
    logSeqRef.current += 1;
    const entry: LogEntry = {
      id: logSeqRef.current,
      text,
      isError,
      timestamp: nowStamp(),
    };
    setLogs((prev) => [...prev.slice(-149), entry]);
  }, []);

  // Theme synchronization
  useEffect(() => {
    const root = document.documentElement;
    if (theme === "dark") {
      root.classList.add("dark");
    } else {
      root.classList.remove("dark");
    }
    void setWindowTheme(theme).catch(() => undefined);
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  // Initial bootstrap + progress listener
  const loadInitial = useCallback(async () => {
    setLoadError(null);
    try {
      const boot = await getBootstrapData(lang);
      setData(boot);
      const maxState = await isWindowMaximized().catch(() => true);
      setIsMaximized(maxState);
      setStatusMessage(
        lang === "ru"
          ? `Система проверена · твиков в каталоге: ${boot.tweaks.length}`
          : `System inspected · ${boot.tweaks.length} tweaks loaded`
      );
      appendLog(
        `Bootstrap complete: ${boot.osSummary} | tweaks=${boot.tweaks.length}, apps=${boot.apps.length}`
      );
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setLoadError(msg);
      appendLog(`Bootstrap failed: ${msg}`, true);
    }
  }, [lang, appendLog]);

  useEffect(() => {
    void loadInitial();
  }, [loadInitial]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listenTaskProgress((payload) => {
      if (payload.phase === "started") {
        setBusy(true);
        setProgressFraction(Math.max(0.05, payload.fraction));
        setStatusMessage(payload.message);
        setStatusIsError(false);
        appendLog(payload.message, false);
      } else if (payload.phase === "progress") {
        setProgressFraction(payload.fraction);
        setStatusMessage(payload.message);
        setStatusIsError(payload.isError);
        appendLog(payload.message, payload.isError);
      } else if (payload.phase === "finished") {
        setBusy(false);
        setProgressFraction(1);
        setStatusMessage(payload.message);
        setStatusIsError(payload.isError);
        if (payload.needsExplorerRestart) setNeedsExplorerRestart(true);
        if (payload.needsReboot) setNeedsReboot(true);
        appendLog(payload.message, payload.isError);
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      if (unlisten) unlisten();
    };
  }, [appendLog]);

  useEffect(() => {
    if (logOpen) {
      logEndRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [logs, logOpen]);

  // Keyboard shortcuts: F11 fullscreen toggle, Esc exit fullscreen
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "F11") {
        e.preventDefault();
        void toggleFullscreenWindow().then(setIsFullscreen);
      } else if (e.key === "Escape" && isFullscreen && !pendingAction) {
        void setFullscreenWindow(false).then(setIsFullscreen);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isFullscreen, pendingAction]);

  const appliedTweaksCount = useMemo(
    () => (data ? data.tweaks.filter((item) => item.applied).length : 0),
    [data]
  );

  // Core operations
  const runTweakMutation = useCallback(
    async (tweakId: string, apply: boolean) => {
      setBusy(true);
      setProgressFraction(0.15);
      try {
        const res = await setTweak(tweakId, apply, lang);
        setData((prev) =>
          prev
            ? {
                ...prev,
                snapshotCount: res.snapshotCount,
                tweaks: prev.tweaks.map((item) =>
                  item.id === res.tweakId
                    ? {
                        ...item,
                        applied: res.applied,
                        supported: res.supported,
                        unknownError: res.unknownError,
                      }
                    : item
                ),
              }
            : prev
        );
        if (res.needsExplorerRestart) setNeedsExplorerRestart(true);
        if (res.needsReboot) setNeedsReboot(true);
        setStatusMessage(res.summary);
        setStatusIsError(!res.success);
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setStatusMessage(msg);
        setStatusIsError(true);
        appendLog(msg, true);
      } finally {
        setBusy(false);
      }
    },
    [lang, appendLog]
  );

  const runPresetMutation = useCallback(
    async (presetId: string, revert: boolean) => {
      setBusy(true);
      setProgressFraction(0.05);
      try {
        const res = await applyPreset(presetId, revert, lang);
        setData((prev) =>
          prev
            ? {
                ...prev,
                tweaks: res.tweaks,
                snapshotCount: res.snapshotCount,
              }
            : prev
        );
        if (res.needsExplorerRestart) setNeedsExplorerRestart(true);
        if (res.needsReboot) setNeedsReboot(true);
        setStatusMessage(res.summary);
        setStatusIsError(res.errCount > 0 || res.cancelled);
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setStatusMessage(msg);
        setStatusIsError(true);
        appendLog(msg, true);
      } finally {
        setBusy(false);
      }
    },
    [lang, appendLog]
  );

  const handleToggleTweak = useCallback(
    (tweakId: string, apply: boolean) => {
      if (busy) return;
      if (
        apply &&
        !promptedRestorePoint &&
        (data?.restorePoints.length ?? 0) === 0
      ) {
        setPendingAction({ type: "tweak", tweakId, apply: true });
        return;
      }
      void runTweakMutation(tweakId, apply);
    },
    [busy, promptedRestorePoint, data?.restorePoints.length, runTweakMutation]
  );

  const handleApplyPreset = useCallback(
    (presetId: string) => {
      if (busy) return;
      if (!promptedRestorePoint && (data?.restorePoints.length ?? 0) === 0) {
        setPendingAction({ type: "preset", presetId });
        return;
      }
      void runPresetMutation(presetId, false);
    },
    [busy, promptedRestorePoint, data?.restorePoints.length, runPresetMutation]
  );

  const handleRevertPreset = useCallback(
    (presetId: string) => {
      if (busy) return;
      void runPresetMutation(presetId, true);
    },
    [busy, runPresetMutation]
  );

  const executePendingAction = useCallback(
    (action: PendingTweakAction) => {
      if (action.type === "tweak") {
        void runTweakMutation(action.tweakId, action.apply);
      } else {
        void runPresetMutation(action.presetId, false);
      }
    },
    [runTweakMutation, runPresetMutation]
  );

  const handleCreateRestorePoint = useCallback(
    async (description?: string): Promise<boolean> => {
      setBusy(true);
      setProgressFraction(0.15);
      try {
        const created = await createRestorePoint(description);
        setData((prev) =>
          prev ? { ...prev, restorePoints: created.restorePoints } : prev
        );
        setPromptedRestorePoint(true);
        setStatusMessage(created.summary);
        setStatusIsError(false);
        return true;
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setStatusMessage(msg);
        setStatusIsError(true);
        appendLog(msg, true);
        return false;
      } finally {
        setBusy(false);
      }
    },
    [appendLog]
  );

  const handleConfirmRestoreAndProceed = async () => {
    const action = pendingAction;
    setPendingAction(null);
    setPromptedRestorePoint(true);
    const ok = await handleCreateRestorePoint("sAmavarCHiK Before Tweaks");
    if (action && ok) {
      executePendingAction(action);
    } else if (action) {
      executePendingAction(action);
    }
  };

  const handleSkipRestoreAndProceed = () => {
    const action = pendingAction;
    setPendingAction(null);
    setPromptedRestorePoint(true);
    if (action) {
      executePendingAction(action);
    }
  };

  const handleRefreshTweaks = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const refreshed = await refreshTweaks(lang);
      setData((prev) =>
        prev
          ? {
              ...prev,
              tweaks: refreshed.tweaks,
              snapshotCount: refreshed.snapshotCount,
            }
          : prev
      );
      setStatusMessage(
        lang === "ru"
          ? "Состояние твиков обновлено."
          : "Tweak status refreshed."
      );
      setStatusIsError(false);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    } finally {
      setBusy(false);
    }
  };

  const handleRescanApps = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const scan = await scanWingetAndApps();
      setData((prev) =>
        prev
          ? {
              ...prev,
              wingetStatus: scan.wingetStatus,
              installedAppIds: scan.installedAppIds,
            }
          : prev
      );
      setStatusMessage(
        lang === "ru"
          ? `Проверка ПК завершена: обнаружено программ (${scan.installedAppIds.length}).`
          : `PC scan complete: ${scan.installedAppIds.length} catalog apps detected.`
      );
      setStatusIsError(false);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    } finally {
      setBusy(false);
    }
  };

  const handleBootstrapWinget = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const scan = await bootstrapWinget();
      setData((prev) =>
        prev
          ? {
              ...prev,
              wingetStatus: scan.wingetStatus,
              installedAppIds: scan.installedAppIds,
            }
          : prev
      );
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
      appendLog(msg, true);
    } finally {
      setBusy(false);
    }
  };

  const handleResetWingetSources = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const scan = await resetWingetSources();
      setData((prev) =>
        prev
          ? {
              ...prev,
              wingetStatus: scan.wingetStatus,
              installedAppIds: scan.installedAppIds,
            }
          : prev
      );
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
      appendLog(msg, true);
    } finally {
      setBusy(false);
    }
  };

  const handleInstallApps = async (wingetIds: string[]) => {
    if (busy || wingetIds.length === 0) return;
    setBusy(true);
    setProgressFraction(0.05);
    try {
      const res = await installApps(wingetIds);
      setData((prev) =>
        prev
          ? {
              ...prev,
              wingetStatus: res.appsScan.wingetStatus,
              installedAppIds: res.appsScan.installedAppIds,
            }
          : prev
      );
      setStatusMessage(res.summary);
      setStatusIsError(res.errCount > 0 || res.cancelled);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
      appendLog(msg, true);
    } finally {
      setBusy(false);
    }
  };

  const handleRevertAllTweaks = async () => {
    if (busy) return;
    setBusy(true);
    setProgressFraction(0.05);
    try {
      const res = await revertAllTweaks(lang);
      setData((prev) =>
        prev
          ? {
              ...prev,
              tweaks: res.tweaks ?? prev.tweaks,
              snapshotCount: res.snapshotCount ?? prev.snapshotCount,
            }
          : prev
      );
      if (res.needsExplorerRestart) setNeedsExplorerRestart(true);
      if (res.needsReboot) setNeedsReboot(true);
      setStatusMessage(res.summary);
      setStatusIsError(!res.success);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
      appendLog(msg, true);
    } finally {
      setBusy(false);
    }
  };

  const handleRefreshRestorePoints = async () => {
    if (busy) return;
    try {
      const points = await fetchRestorePoints();
      setData((prev) => (prev ? { ...prev, restorePoints: points } : prev));
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    }
  };

  const handleResetWindowsUpdate = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const res = await resetWindowsUpdate();
      setStatusMessage(res.summary);
      setStatusIsError(!res.success);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    } finally {
      setBusy(false);
    }
  };

  const handleResetNetwork = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const res = await resetNetwork();
      if (res.needsReboot) setNeedsReboot(true);
      setStatusMessage(res.summary);
      setStatusIsError(!res.success);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    } finally {
      setBusy(false);
    }
  };

  const handleRestartExplorer = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const summary = await restartExplorer();
      setNeedsExplorerRestart(false);
      setStatusMessage(summary);
      setStatusIsError(false);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setStatusMessage(msg);
      setStatusIsError(true);
    } finally {
      setBusy(false);
    }
  };

  const handleRootContextMenu = (e: React.MouseEvent<HTMLDivElement>) => {
    const target = e.target as HTMLElement | null;
    if (
      target &&
      (target.closest("input") ||
        target.closest("textarea") ||
        target.closest("[data-allow-select='true']"))
    ) {
      return;
    }
    e.preventDefault();
  };

  return (
    <TooltipProvider delayDuration={300}>
      <div
        onContextMenu={handleRootContextMenu}
        className="h-screen w-screen overflow-hidden flex flex-col bg-canvas text-foreground select-none"
      >
        <TitleBar
          lang={lang}
          theme={theme}
          isFullscreen={isFullscreen}
          isMaximized={isMaximized}
          mockMode={data?.mockMode ?? false}
          onToggleTheme={() => setTheme((v) => (v === "dark" ? "light" : "dark"))}
          onToggleLang={() => setLang((v) => (v === "ru" ? "en" : "ru"))}
          onToggleFullscreen={() => {
            void toggleFullscreenWindow().then(setIsFullscreen);
          }}
          onMinimize={() => {
            void minimizeWindow();
          }}
          onToggleMaximize={() => {
            void toggleMaximizeWindow().then(setIsMaximized);
          }}
          onClose={() => {
            void closeWindow();
          }}
        />

        {!data ? (
          <main className="flex-1 flex items-center justify-center p-8">
            {loadError ? (
              <div className="max-w-md rounded-xl border border-danger/35 bg-card p-6 space-y-4 text-center">
                <AlertTriangle
                  className="h-8 w-8 text-danger-text mx-auto"
                  strokeWidth={1.75}
                />
                <div className="space-y-1">
                  <h2 className="text-[16px] font-semibold">
                    {lang === "ru"
                      ? "Не удалось инициализировать ядро"
                      : "Failed to initialize backend"}
                  </h2>
                  <p className="text-[12.5px] text-muted-foreground break-words">
                    {loadError}
                  </p>
                </div>
                <Button variant="primary" onClick={() => void loadInitial()}>
                  <RotateCw className="h-4 w-4" strokeWidth={1.75} />
                  {lang === "ru" ? "Повторить" : "Retry"}
                </Button>
              </div>
            ) : (
              <div className="flex items-center gap-3 text-[13.5px] text-muted-foreground">
                <RotateCw className="h-4 w-4 animate-spin text-accent" strokeWidth={1.75} />
                <span>
                  {lang === "ru"
                    ? "Проверяем параметры Windows..."
                    : "Inspecting Windows system state..."}
                </span>
              </div>
            )}
          </main>
        ) : (
          <div className="flex-1 flex min-h-0 overflow-hidden">
            <Sidebar
              lang={lang}
              activeTab={activeTab}
              onSelectTab={setActiveTab}
              appVersion={data.appVersion}
              osSummary={data.osSummary}
              osSupported={data.osSupported}
              elevated={data.elevated}
              mockMode={data.mockMode}
              appliedCount={appliedTweaksCount}
              totalTweaks={data.tweaks.length}
              installedAppsCount={data.installedAppIds.length}
              restorePointsCount={data.restorePoints.length}
              snapshotCount={data.snapshotCount}
            />

            <div className="flex-1 flex flex-col min-w-0 min-h-0">
              {/* Contextual Banners */}
              {(needsExplorerRestart || needsReboot || !data.elevated) && (
                <div className="shrink-0 border-b border-border bg-sidebar/70 px-6 py-2 space-y-2">
                  {!data.elevated && (
                    <div className="flex items-center gap-2 text-[12px] text-accent-ink">
                      <AlertTriangle className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} />
                      <span>
                        {lang === "ru"
                          ? "Программа запущена без прав администратора. Часть системных твиков может потребовать UAC."
                          : "Running without Administrator privileges. Some system tweaks may require elevation."}
                      </span>
                    </div>
                  )}

                  {needsExplorerRestart && (
                    <div
                      data-testid="explorer-restart-banner"
                      className="flex flex-wrap items-center justify-between gap-2 text-[12.5px]"
                    >
                      <div className="flex items-center gap-2 text-foreground">
                        <FolderSync className="h-4 w-4 text-accent shrink-0" strokeWidth={1.75} />
                        <span>
                          {lang === "ru"
                            ? "Чтобы изменения интерфейса (меню, панель задач, Проводник) вступили в силу, перезапустите Проводник."
                            : "Restart Windows Explorer so shell and taskbar changes appear immediately."}
                        </span>
                      </div>
                      <div className="flex items-center gap-2">
                        <Button
                          variant="primary"
                          size="sm"
                          data-testid="banner-restart-explorer"
                          disabled={busy}
                          onClick={handleRestartExplorer}
                        >
                          {lang === "ru" ? "Перезапустить Проводник" : "Restart Explorer"}
                        </Button>
                        <button
                          type="button"
                          aria-label="Dismiss"
                          onClick={() => setNeedsExplorerRestart(false)}
                          className="p-1 text-muted-foreground hover:text-foreground"
                        >
                          <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                        </button>
                      </div>
                    </div>
                  )}

                  {needsReboot && (
                    <div
                      data-testid="reboot-banner"
                      className="flex items-center justify-between gap-2 text-[12.5px]"
                    >
                      <div className="flex items-center gap-2 text-accent-ink">
                        <AlertTriangle className="h-4 w-4 shrink-0" strokeWidth={1.75} />
                        <span>
                          {lang === "ru"
                            ? "Для полного применения системных изменений рекомендуется перезагрузить ПК."
                            : "A system restart is recommended to apply all low-level changes."}
                        </span>
                      </div>
                      <button
                        type="button"
                        aria-label="Dismiss"
                        onClick={() => setNeedsReboot(false)}
                        className="p-1 text-muted-foreground hover:text-foreground"
                      >
                        <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                      </button>
                    </div>
                  )}
                </div>
              )}

              {/* Active Content Screen */}
              <main className="flex-1 min-h-0 overflow-hidden">
                {activeTab === "quickstart" && (
                  <QuickStartView
                    lang={lang}
                    presets={data.presetMeta}
                    tweaks={data.tweaks}
                    restorePoints={data.restorePoints}
                    busy={busy}
                    onApplyPreset={handleApplyPreset}
                    onRevertPreset={handleRevertPreset}
                    onCreateRestorePoint={() => void handleCreateRestorePoint()}
                    onNavigate={setActiveTab}
                  />
                )}

                {activeTab === "tweaks" && (
                  <TweaksView
                    lang={lang}
                    tweaks={data.tweaks}
                    busy={busy}
                    onToggleTweak={handleToggleTweak}
                    onRefresh={() => void handleRefreshTweaks()}
                  />
                )}

                {activeTab === "apps" && (
                  <AppsView
                    lang={lang}
                    apps={data.apps}
                    categories={data.appCategories}
                    bundles={data.appBundles}
                    wingetStatus={data.wingetStatus}
                    installedAppIds={data.installedAppIds}
                    busy={busy}
                    onRescan={() => void handleRescanApps()}
                    onBootstrapWinget={() => void handleBootstrapWinget()}
                    onResetWingetSources={() => void handleResetWingetSources()}
                    onInstallSelected={(ids) => void handleInstallApps(ids)}
                  />
                )}

                {activeTab === "rescue" && (
                  <RescueView
                    lang={lang}
                    restorePoints={data.restorePoints}
                    snapshotCount={data.snapshotCount}
                    appliedTweaksCount={appliedTweaksCount}
                    busy={busy}
                    onCreateRestorePoint={(desc) => void handleCreateRestorePoint(desc)}
                    onRefreshRestorePoints={() => void handleRefreshRestorePoints()}
                    onRevertAllTweaks={() => void handleRevertAllTweaks()}
                    onResetWindowsUpdate={() => void handleResetWindowsUpdate()}
                    onResetNetwork={() => void handleResetNetwork()}
                    onRestartExplorer={() => void handleRestartExplorer()}
                  />
                )}
              </main>

              {/* Collapsible Log Drawer */}
              {logOpen && (
                <section
                  data-testid="log-drawer"
                  data-allow-select="true"
                  className="h-44 shrink-0 border-t border-border bg-card flex flex-col select-text"
                >
                  <div className="px-4 py-1.5 border-b border-border flex items-center justify-between text-[11.5px] text-muted-foreground select-none">
                    <span className="font-medium flex items-center gap-1.5">
                      <Terminal className="h-3.5 w-3.5" strokeWidth={1.75} />
                      {lang === "ru" ? "Журнал операций" : "Activity Log"}
                    </span>
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        onClick={() => setLogs([])}
                        className="inline-flex items-center gap-1 text-muted-foreground hover:text-foreground transition-colors"
                      >
                        <Trash2 className="h-3 w-3" strokeWidth={1.75} />
                        {lang === "ru" ? "Очистить" : "Clear"}
                      </button>
                      <button
                        type="button"
                        onClick={() => setLogOpen(false)}
                        className="p-0.5 text-muted-foreground hover:text-foreground"
                        aria-label="Close log"
                      >
                        <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                      </button>
                    </div>
                  </div>

                  <div className="flex-1 overflow-y-auto px-4 py-2 font-mono text-[11.5px] leading-relaxed space-y-1">
                    {logs.length === 0 ? (
                      <div className="text-muted-foreground">
                        {lang === "ru"
                          ? "Журнал пока пуст."
                          : "No log entries yet."}
                      </div>
                    ) : (
                      logs.map((entry) => (
                        <div
                          key={entry.id}
                          className={cn(
                            "flex items-start gap-2.5",
                            entry.isError ? "text-danger-text" : "text-foreground/90"
                          )}
                        >
                          <span className="text-muted-foreground shrink-0 tabular-nums">
                            [{entry.timestamp}]
                          </span>
                          <span className="break-all">{entry.text}</span>
                        </div>
                      ))
                    )}
                    <div ref={logEndRef} />
                  </div>
                </section>
              )}

              {/* Bottom Status & Progress Footer */}
              <footer
                data-testid="footer-status"
                className="h-10 shrink-0 border-t border-border bg-sidebar px-4 flex items-center justify-between gap-4 text-[12px]"
              >
                <div className="flex items-center gap-2.5 min-w-0 flex-1">
                  <span
                    className={cn(
                      "h-2 w-2 rounded-full shrink-0",
                      busy
                        ? "bg-accent animate-pulse"
                        : statusIsError
                        ? "bg-danger"
                        : "bg-safe"
                    )}
                  />
                  <span
                    className={cn(
                      "truncate",
                      statusIsError ? "text-danger-text" : "text-muted-foreground"
                    )}
                  >
                    {statusMessage}
                  </span>
                </div>

                <div className="flex items-center gap-3 shrink-0">
                  {busy && (
                    <div className="flex items-center gap-2.5">
                      <Progress
                        data-testid="task-progress-bar"
                        value={Math.round(progressFraction * 100)}
                        className="w-32 h-1.5"
                      />
                      <span className="text-[11px] font-medium text-muted-foreground tabular-nums w-9 text-right">
                        {Math.round(progressFraction * 100)}%
                      </span>
                      <Button
                        variant="outline"
                        size="sm"
                        data-testid="cancel-task-btn"
                        onClick={() => void cancelCurrentTask()}
                        className="h-7 px-2.5 text-[11.5px]"
                      >
                        <XOctagon className="h-3.5 w-3.5 text-danger-text" strokeWidth={1.75} />
                        {lang === "ru" ? "Отменить" : "Cancel"}
                      </Button>
                    </div>
                  )}

                  <button
                    type="button"
                    data-testid="toggle-log-drawer"
                    onClick={() => setLogOpen((v) => !v)}
                    className="h-7 inline-flex items-center gap-1.5 rounded-md px-2 text-[11.5px] font-medium text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors tabular-nums"
                  >
                    <Terminal className="h-3.5 w-3.5" strokeWidth={1.75} />
                    <span>
                      {lang === "ru"
                        ? `Журнал (${logs.length})`
                        : `Log (${logs.length})`}
                    </span>
                    {logOpen ? (
                      <ChevronDown className="h-3 w-3" strokeWidth={1.75} />
                    ) : (
                      <ChevronUp className="h-3 w-3" strokeWidth={1.75} />
                    )}
                  </button>
                </div>
              </footer>
            </div>
          </div>
        )}

        {/* First-Change Restore Point Safety Modal */}
        <Dialog
          open={Boolean(pendingAction)}
          onOpenChange={(open) => {
            if (!open) setPendingAction(null);
          }}
        >
          <DialogContent data-testid="restore-prompt-dialog">
            <div className="flex items-center gap-3">
              <div className="h-10 w-10 rounded-lg bg-safe-soft border border-safe/25 flex items-center justify-center shrink-0">
                <ShieldCheck className="h-5 w-5 text-safe-text" strokeWidth={1.75} />
              </div>
              <DialogTitle>
                {lang === "ru"
                  ? "Создать точку восстановления перед изменением?"
                  : "Create a restore point before modifying Windows?"}
              </DialogTitle>
            </div>
            <DialogDescription>
              {lang === "ru"
                ? "Это первое изменение системы за текущую сессию, и свежая точка отката не обнаружена. Создание контрольной точки займёт несколько секунд и защитит систему от любых сбоев."
                : "This is your first system modification and no recent checkpoint exists yet. Creating a restore point takes a few seconds and lets you roll back Windows anytime."}
            </DialogDescription>
            <div className="mt-5 flex flex-wrap justify-end gap-2">
              <Button
                variant="ghost"
                data-testid="rp-modal-cancel"
                onClick={() => setPendingAction(null)}
              >
                {lang === "ru" ? "Отмена" : "Cancel"}
              </Button>
              <Button
                variant="outline"
                data-testid="rp-modal-skip-and-apply"
                onClick={handleSkipRestoreAndProceed}
              >
                {lang === "ru" ? "Пропустить и применить" : "Skip & apply"}
              </Button>
              <Button
                variant="primary"
                data-testid="rp-modal-create-and-continue"
                onClick={() => void handleConfirmRestoreAndProceed()}
              >
                {lang === "ru" ? "Создать и продолжить" : "Create & continue"}
              </Button>
            </div>
          </DialogContent>
        </Dialog>
      </div>
    </TooltipProvider>
  );
}
