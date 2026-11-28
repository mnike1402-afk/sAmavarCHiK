import { useMemo, useState } from "react";
import {
  AlertTriangle,
  Briefcase,
  CheckCircle2,
  CheckSquare,
  Download,
  Gamepad2,
  PackageCheck,
  RefreshCw,
  Search,
  SearchX,
  Sparkles,
  Wrench,
  X,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import { t } from "@/lib/api";
import { cn } from "@/lib/utils";
import type {
  AppBundleDto,
  AppCategoryDto,
  AppDto,
  Language,
  WingetStatusDto,
} from "@/types";

interface AppsViewProps {
  lang: Language;
  apps: AppDto[];
  categories: AppCategoryDto[];
  bundles: AppBundleDto[];
  wingetStatus: WingetStatusDto;
  installedAppIds: string[];
  busy: boolean;
  onRescan: () => void;
  onBootstrapWinget: () => void;
  onResetWingetSources: () => void;
  onInstallSelected: (wingetIds: string[]) => void;
}

const BUNDLE_ICONS = {
  fresh_pc: Sparkles,
  gaming: Gamepad2,
  study_office: Briefcase,
} as const;

export function AppsView({
  lang,
  apps,
  categories,
  bundles,
  wingetStatus,
  installedAppIds,
  busy,
  onRescan,
  onBootstrapWinget,
  onResetWingetSources,
  onInstallSelected,
}: AppsViewProps) {
  const [selectedCategory, setSelectedCategory] = useState<string>("all");
  const [query, setQuery] = useState("");
  const [selectedIds, setSelectedIds] = useState<Set<string>>(() => new Set());

  const installedSet = useMemo(() => new Set(installedAppIds), [installedAppIds]);

  const effectiveSelected = useMemo(() => {
    const clean = new Set<string>();
    for (const id of selectedIds) {
      if (!installedSet.has(id)) {
        clean.add(id);
      }
    }
    return clean;
  }, [selectedIds, installedSet]);

  const categoryCounts = useMemo(() => {
    const counts: Record<string, number> = { all: apps.length };
    for (const app of apps) {
      counts[app.category] = (counts[app.category] ?? 0) + 1;
    }
    return counts;
  }, [apps]);

  const filteredApps = useMemo(() => {
    const q = query.trim().toLowerCase();
    return apps.filter((app) => {
      if (selectedCategory !== "all" && app.category !== selectedCategory) {
        return false;
      }
      if (!q) return true;
      const haystack = [
        app.name,
        app.wingetId,
        app.description.ru,
        app.description.en,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(q);
    });
  }, [apps, selectedCategory, query]);

  const toggleApp = (wingetId: string) => {
    if (installedSet.has(wingetId) || busy) return;
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(wingetId)) {
        next.delete(wingetId);
      } else {
        next.add(wingetId);
      }
      return next;
    });
  };

  const applyBundleSelection = (bundleId: string) => {
    const next = new Set<string>();
    for (const app of apps) {
      if (app.bundles.includes(bundleId) && !installedSet.has(app.wingetId)) {
        next.add(app.wingetId);
      }
    }
    setSelectedIds(next);
  };

  const selectedList = useMemo(
    () =>
      apps
        .map((a) => a.wingetId)
        .filter((wid) => effectiveSelected.has(wid)),
    [apps, effectiveSelected]
  );

  return (
    <div className="h-full relative flex flex-col min-h-0">
      <div className="shrink-0 border-b border-border bg-canvas/95">
        <div className="max-w-[1440px] mx-auto px-6 py-5 space-y-3.5">
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <div>
              <h1 className="text-[20px] font-semibold tracking-tight text-foreground">
                {lang === "ru" ? "Установка программ (Winget)" : "App Installer (Winget)"}
              </h1>
              <p className="text-[13px] text-muted-foreground tabular-nums">
                {lang === "ru"
                  ? `Каталог: ${apps.length} · Установлено на ПК: ${installedSet.size}`
                  : `Catalog: ${apps.length} · Installed on PC: ${installedSet.size}`}
                {wingetStatus.ready && wingetStatus.version
                  ? ` · Winget ${wingetStatus.version}`
                  : ""}
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <Button
                variant="secondary"
                size="sm"
                data-testid="winget-reset-btn"
                disabled={busy || !wingetStatus.ready}
                onClick={onResetWingetSources}
              >
                <Wrench className="h-3.5 w-3.5" strokeWidth={1.75} />
                {lang === "ru" ? "Обновить источники" : "Reset sources"}
              </Button>
              <Button
                variant="secondary"
                size="sm"
                data-testid="apps-rescan"
                disabled={busy}
                onClick={onRescan}
              >
                <RefreshCw
                  className={cn("h-3.5 w-3.5", busy && "animate-spin")}
                  strokeWidth={1.75}
                />
                {lang === "ru" ? "Проверить ПК" : "Rescan PC"}
              </Button>
            </div>
          </div>

          {!wingetStatus.ready && (
            <div
              data-testid="winget-missing-banner"
              className="rounded-xl border border-accent/35 bg-accent-soft px-4 py-3 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3"
            >
              <div className="flex items-start gap-2.5 min-w-0">
                <AlertTriangle
                  className="h-4 w-4 text-accent-ink shrink-0 mt-0.5"
                  strokeWidth={1.75}
                />
                <div className="text-[12.5px] text-foreground leading-snug">
                  <span className="font-semibold">
                    {lang === "ru"
                      ? "Winget пока не готов на этой системе."
                      : "Winget is not ready on this system."}
                  </span>{" "}
                  <span className="text-muted-foreground">
                    {wingetStatus.reason ??
                      (lang === "ru"
                        ? "Можно автоматически скачать и настроить App Installer."
                        : "You can automatically install and configure App Installer.")}
                  </span>
                </div>
              </div>
              <Button
                variant="primary"
                size="sm"
                data-testid="winget-bootstrap-btn"
                disabled={busy}
                onClick={onBootstrapWinget}
                className="shrink-0"
              >
                {lang === "ru" ? "Настроить Winget" : "Setup Winget"}
              </Button>
            </div>
          )}

          {/* Row 1: 3 Bundle quick-select buttons + Clear + Search input */}
          <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-2.5">
            <div className="flex flex-wrap items-center gap-2">
              {bundles.map((bundle) => {
                const Icon =
                  BUNDLE_ICONS[bundle.id as keyof typeof BUNDLE_ICONS] ??
                  PackageCheck;
                return (
                  <Button
                    key={bundle.id}
                    variant="secondary"
                    size="sm"
                    data-testid={`bundle-btn-${bundle.id}`}
                    disabled={busy}
                    onClick={() => applyBundleSelection(bundle.id)}
                  >
                    <Icon className="h-3.5 w-3.5 text-accent" strokeWidth={1.75} />
                    {t(bundle.label, lang)}
                  </Button>
                );
              })}

              {effectiveSelected.size > 0 && (
                <Button
                  variant="ghost"
                  size="sm"
                  data-testid="apps-clear-selection"
                  disabled={busy}
                  onClick={() => setSelectedIds(new Set())}
                >
                  <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                  {lang === "ru" ? "Снять выбор" : "Clear"}
                </Button>
              )}
            </div>

            <div className="relative w-full lg:w-72 shrink-0">
              <Search
                className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-muted-foreground"
                strokeWidth={1.75}
              />
              <Input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                data-testid="apps-search"
                placeholder={
                  lang === "ru" ? "Поиск программ или ID..." : "Search apps or Winget ID..."
                }
                className="pl-9 pr-8"
              />
              {query && (
                <button
                  type="button"
                  aria-label="Clear search"
                  onClick={() => setQuery("")}
                  className="absolute right-2.5 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
                >
                  <X className="h-3.5 w-3.5" strokeWidth={1.75} />
                </button>
              )}
            </div>
          </div>

          {/* Row 2: Dedicated wrapped row for Category tabs (zero overlap with bundles/search) */}
          <div className="flex flex-wrap items-center gap-1.5 pt-0.5">
            <button
              type="button"
              data-testid="app-cat-all"
              onClick={() => setSelectedCategory("all")}
              className={cn(
                "inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[12px] font-medium border transition-colors",
                selectedCategory === "all"
                  ? "bg-card border-accent text-foreground font-semibold"
                  : "bg-subtle/60 border-border text-muted-foreground hover:text-foreground hover:bg-card"
              )}
            >
              <span>{lang === "ru" ? "Все" : "All"}</span>
              <span className="text-[11px] opacity-75 tabular-nums">
                {categoryCounts.all}
              </span>
            </button>

            {categories.map((cat) => {
              const active = selectedCategory === cat.id;
              return (
                <button
                  key={cat.id}
                  type="button"
                  data-testid={`app-cat-${cat.id}`}
                  onClick={() => setSelectedCategory(cat.id)}
                  className={cn(
                    "inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[12px] font-medium border transition-colors",
                    active
                      ? "bg-card border-accent text-foreground font-semibold"
                      : "bg-subtle/60 border-border text-muted-foreground hover:text-foreground hover:bg-card"
                  )}
                >
                  <span>{t(cat.label, lang)}</span>
                  <span className="text-[11px] opacity-75 tabular-nums">
                    {categoryCounts[cat.id] ?? 0}
                  </span>
                </button>
              );
            })}
          </div>
        </div>
      </div>

      <ScrollArea className="flex-1 min-h-0">
        <div
          className={cn(
            "max-w-[1440px] mx-auto px-6 py-5",
            selectedList.length > 0 && "pb-24"
          )}
        >
          {filteredApps.length === 0 ? (
            <div className="rounded-xl border border-border bg-card p-10 flex flex-col items-center justify-center text-center gap-3">
              <SearchX className="h-8 w-8 text-muted-foreground" strokeWidth={1.5} />
              <div className="space-y-1">
                <p className="text-[14.5px] font-semibold text-foreground">
                  {lang === "ru"
                    ? "Программы по запросу не найдены"
                    : "No matching apps found"}
                </p>
                <p className="text-[12.5px] text-muted-foreground">
                  {lang === "ru"
                    ? "Попробуйте выбрать вкладку «Все» или очистить поиск."
                    : "Try switching back to All categories or clearing the search."}
                </p>
              </div>
              <Button
                variant="secondary"
                size="sm"
                onClick={() => {
                  setSelectedCategory("all");
                  setQuery("");
                }}
              >
                {lang === "ru" ? "Показать весь каталог" : "Show full catalog"}
              </Button>
            </div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
              {filteredApps.map((app) => {
                const isInstalled = installedSet.has(app.wingetId);
                const isChecked = isInstalled || effectiveSelected.has(app.wingetId);

                return (
                  <div
                    key={app.wingetId}
                    data-testid={`app-card-${app.wingetId}`}
                    onClick={() => toggleApp(app.wingetId)}
                    className={cn(
                      "rounded-xl border bg-card p-4 flex flex-col justify-between gap-3 transition-colors duration-150",
                      isInstalled
                        ? "border-safe/30 bg-card/80 cursor-default"
                        : isChecked
                        ? "border-accent bg-card cursor-pointer"
                        : "border-border hover:border-border-strong hover:bg-card-hover cursor-pointer"
                    )}
                  >
                    <div className="space-y-2">
                      <div className="flex items-start justify-between gap-3">
                        <div className="flex items-start gap-2.5 min-w-0">
                          <div
                            onClick={(e) => e.stopPropagation()}
                            className="pt-0.5"
                          >
                            <Checkbox
                              data-testid={`app-checkbox-${app.wingetId}`}
                              checked={isChecked}
                              disabled={isInstalled || busy}
                              onCheckedChange={() => toggleApp(app.wingetId)}
                              aria-label={app.name}
                            />
                          </div>
                          <div className="min-w-0">
                            <h3 className="text-[14px] font-semibold text-foreground leading-snug">
                              {app.name}
                            </h3>
                            <div className="text-[11px] font-mono text-muted-foreground truncate">
                              {app.wingetId}
                            </div>
                          </div>
                        </div>

                        {isInstalled ? (
                          <Badge variant="safe" className="shrink-0 text-[11px]">
                            <CheckCircle2 className="h-3 w-3" strokeWidth={2} />
                            {lang === "ru" ? "Установлено" : "Installed"}
                          </Badge>
                        ) : (
                          app.recommendedForFreshPc && (
                            <Badge variant="warning" className="shrink-0 text-[11px]">
                              {lang === "ru" ? "База" : "Essential"}
                            </Badge>
                          )
                        )}
                      </div>

                      <p className="text-[12.5px] text-muted-foreground leading-relaxed">
                        {t(app.description, lang)}
                      </p>
                    </div>

                    <div className="pt-1 flex items-center justify-between text-[11px] text-muted-foreground">
                      <span>{t(app.categoryLabel, lang)}</span>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </ScrollArea>

      {selectedList.length > 0 && (
        <div
          data-testid="apps-install-bar"
          className="pointer-events-none absolute inset-x-0 bottom-4 z-20 flex justify-center px-6"
        >
          <div className="pointer-events-auto w-full max-w-2xl rounded-xl border border-border-strong bg-card/95 backdrop-blur-sm px-4 py-3 shadow-xl flex items-center justify-between gap-4">
            <div className="flex items-center gap-2.5 text-[13.5px] font-medium text-foreground tabular-nums">
              <CheckSquare className="h-4 w-4 text-accent" strokeWidth={1.75} />
              <span>
                {lang === "ru"
                  ? `Выбрано к установке: ${selectedList.length}`
                  : `Selected to install: ${selectedList.length}`}
              </span>
            </div>

            <div className="flex items-center gap-2 shrink-0">
              <Button
                variant="outline"
                size="sm"
                disabled={busy}
                onClick={() => setSelectedIds(new Set())}
              >
                {lang === "ru" ? "Сбросить" : "Clear"}
              </Button>
              <Button
                variant="primary"
                size="md"
                data-testid="apps-install-btn"
                disabled={busy || !wingetStatus.ready}
                onClick={() => onInstallSelected(selectedList)}
              >
                <Download className="h-4 w-4" strokeWidth={1.75} />
                {lang === "ru"
                  ? `Установить выбранные (${selectedList.length})`
                  : `Install selected (${selectedList.length})`}
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
