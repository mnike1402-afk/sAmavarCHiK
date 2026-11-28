import { useMemo, useState } from "react";
import {
  AlertTriangle,
  Info,
  RefreshCw,
  Search,
  SearchX,
  ShieldCheck,
  X,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Switch } from "@/components/ui/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { t } from "@/lib/api";
import { cn } from "@/lib/utils";
import type { Language, TweakDto } from "@/types";

interface TweaksViewProps {
  lang: Language;
  tweaks: TweakDto[];
  busy: boolean;
  onToggleTweak: (tweakId: string, apply: boolean) => void;
  onRefresh: () => void;
}

type TweakCatFilter = "all" | "privacy" | "performance" | "usability" | "cleanup";

export function TweaksView({
  lang,
  tweaks,
  busy,
  onToggleTweak,
  onRefresh,
}: TweaksViewProps) {
  const [category, setCategory] = useState<TweakCatFilter>("all");
  const [query, setQuery] = useState("");
  const [appliedOnly, setAppliedOnly] = useState(false);
  const [safeOnly, setSafeOnly] = useState(false);

  const counts = useMemo(() => {
    const map: Record<TweakCatFilter, number> = {
      all: tweaks.length,
      privacy: 0,
      performance: 0,
      usability: 0,
      cleanup: 0,
    };
    for (const item of tweaks) {
      map[item.category] += 1;
    }
    return map;
  }, [tweaks]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return tweaks.filter((item) => {
      if (category !== "all" && item.category !== category) return false;
      if (appliedOnly && !item.applied) return false;
      if (safeOnly && item.safety !== "safe") return false;
      if (!q) return true;
      const haystack = [
        item.id,
        item.title.ru,
        item.title.en,
        item.description.ru,
        item.description.en,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(q);
    });
  }, [tweaks, category, appliedOnly, safeOnly, query]);

  const categories: Array<{ id: TweakCatFilter; label: string }> = [
    { id: "all", label: lang === "ru" ? "Все" : "All" },
    { id: "privacy", label: lang === "ru" ? "Приватность" : "Privacy" },
    { id: "performance", label: lang === "ru" ? "Скорость" : "Performance" },
    { id: "usability", label: lang === "ru" ? "Удобство" : "Usability" },
    { id: "cleanup", label: lang === "ru" ? "Очистка" : "Cleanup" },
  ];

  const activeTotal = useMemo(
    () => tweaks.filter((item) => item.applied).length,
    [tweaks]
  );

  return (
    <div className="h-full flex flex-col min-h-0">
      <div className="shrink-0 border-b border-border bg-canvas/95">
        <div className="max-w-[1440px] mx-auto px-6 py-5 space-y-4">
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <div>
              <h1 className="text-[20px] font-semibold tracking-tight text-foreground">
                {lang === "ru" ? "Твики Windows" : "Windows System Tweaks"}
              </h1>
              <p className="text-[13px] text-muted-foreground tabular-nums">
                {lang === "ru"
                  ? `Активно сейчас: ${activeTotal} из ${tweaks.length}. Показано: ${filtered.length}.`
                  : `Currently active: ${activeTotal} of ${tweaks.length}. Showing: ${filtered.length}.`}
              </p>
            </div>

            <Button
              variant="secondary"
              size="sm"
              data-testid="tweaks-refresh"
              disabled={busy}
              onClick={onRefresh}
            >
              <RefreshCw
                className={cn("h-3.5 w-3.5", busy && "animate-spin")}
                strokeWidth={1.75}
              />
              {lang === "ru" ? "Обновить состояние" : "Refresh status"}
            </Button>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {categories.map((cat) => {
              const selected = category === cat.id;
              return (
                <button
                  key={cat.id}
                  type="button"
                  data-testid={`tweak-cat-${cat.id}`}
                  onClick={() => setCategory(cat.id)}
                  className={cn(
                    "inline-flex items-center gap-2 rounded-lg px-3 py-1.5 text-[12.5px] font-medium border transition-colors",
                    selected
                      ? "bg-card border-accent text-foreground font-semibold"
                      : "bg-subtle/60 border-border text-muted-foreground hover:text-foreground hover:bg-card"
                  )}
                >
                  <span>{cat.label}</span>
                  <span className="text-[11px] opacity-75 tabular-nums">
                    {counts[cat.id]}
                  </span>
                </button>
              );
            })}
          </div>

          <div className="flex flex-col sm:flex-row sm:items-center gap-2.5">
            <div className="relative flex-1 max-w-md">
              <Search
                className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-muted-foreground"
                strokeWidth={1.75}
              />
              <Input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                data-testid="tweaks-search"
                placeholder={
                  lang === "ru"
                    ? "Поиск по названию или описанию..."
                    : "Search tweaks by name or description..."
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

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                data-testid="tweaks-filter-applied"
                onClick={() => setAppliedOnly((v) => !v)}
                className={cn(
                  "h-9 inline-flex items-center gap-1.5 rounded-lg px-3 text-[12.5px] font-medium border transition-colors",
                  appliedOnly
                    ? "bg-safe-soft border-safe/35 text-safe-text font-semibold"
                    : "bg-card border-border text-muted-foreground hover:text-foreground"
                )}
              >
                {lang === "ru" ? "Только включённые" : "Active only"}
              </button>

              <button
                type="button"
                data-testid="tweaks-filter-safe"
                onClick={() => setSafeOnly((v) => !v)}
                className={cn(
                  "h-9 inline-flex items-center gap-1.5 rounded-lg px-3 text-[12.5px] font-medium border transition-colors",
                  safeOnly
                    ? "bg-accent-soft border-accent/35 text-accent-ink font-semibold"
                    : "bg-card border-border text-muted-foreground hover:text-foreground"
                )}
              >
                <ShieldCheck className="h-3.5 w-3.5" strokeWidth={1.75} />
                {lang === "ru" ? "Только безопасные" : "Safe only"}
              </button>
            </div>
          </div>
        </div>
      </div>

      <ScrollArea className="flex-1 min-h-0">
        <div className="max-w-[1440px] mx-auto px-6 py-5">
          {filtered.length === 0 ? (
            <div className="rounded-xl border border-border bg-card p-10 flex flex-col items-center justify-center text-center gap-3">
              <SearchX className="h-8 w-8 text-muted-foreground" strokeWidth={1.5} />
              <div className="space-y-1">
                <p className="text-[14.5px] font-semibold text-foreground">
                  {lang === "ru"
                    ? "Подходящие твики не найдены"
                    : "No matching tweaks found"}
                </p>
                <p className="text-[12.5px] text-muted-foreground">
                  {lang === "ru"
                    ? "Попробуйте сбросить строку поиска или фильтры категорий."
                    : "Try clearing the search query or filter toggles."}
                </p>
              </div>
              <Button
                variant="secondary"
                size="sm"
                onClick={() => {
                  setCategory("all");
                  setQuery("");
                  setAppliedOnly(false);
                  setSafeOnly(false);
                }}
              >
                {lang === "ru" ? "Сбросить фильтры" : "Reset filters"}
              </Button>
            </div>
          ) : (
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
              {filtered.map((tweak) => {
                const switchNode = (
                  <Switch
                    data-testid={`tweak-switch-${tweak.id}`}
                    checked={tweak.applied}
                    disabled={busy || !tweak.supported}
                    onCheckedChange={(checked) => onToggleTweak(tweak.id, checked)}
                    aria-label={t(tweak.title, lang)}
                  />
                );

                return (
                  <article
                    key={tweak.id}
                    data-testid={`tweak-card-${tweak.id}`}
                    className={cn(
                      "rounded-xl border bg-card p-4 flex flex-col justify-between gap-3 transition-colors duration-150",
                      tweak.applied
                        ? "border-safe/35"
                        : "border-border hover:border-border-strong",
                      !tweak.supported && "opacity-75"
                    )}
                  >
                    <div className="flex items-start justify-between gap-4">
                      <div className="space-y-2 min-w-0">
                        <h3 className="text-[14.5px] font-semibold text-foreground leading-snug">
                          {t(tweak.title, lang)}
                        </h3>

                        <div className="flex flex-wrap items-center gap-1.5">
                          <Badge
                            variant={tweak.safety === "safe" ? "safe" : "warning"}
                            className="text-[11px]"
                          >
                            {t(tweak.safetyLabel, lang)}
                          </Badge>
                          <Badge variant="neutral" className="text-[11px]">
                            {t(tweak.categoryLabel, lang)}
                          </Badge>
                          {tweak.requiresExplorerRestart && (
                            <Badge variant="neutral" className="text-[11px]">
                              {lang === "ru" ? "Проводник" : "Explorer"}
                            </Badge>
                          )}
                          {tweak.requiresReboot && (
                            <Badge variant="warning" className="text-[11px]">
                              {lang === "ru" ? "Перезагрузка" : "Reboot"}
                            </Badge>
                          )}
                        </div>
                      </div>

                      {!tweak.supported && tweak.unsupportedReason ? (
                        <Tooltip>
                          <TooltipTrigger asChild>
                            <div className="pt-0.5">{switchNode}</div>
                          </TooltipTrigger>
                          <TooltipContent>{tweak.unsupportedReason}</TooltipContent>
                        </Tooltip>
                      ) : (
                        <div className="pt-0.5">{switchNode}</div>
                      )}
                    </div>

                    <p className="text-[13px] text-muted-foreground leading-relaxed">
                      {t(tweak.description, lang)}
                    </p>

                    {!tweak.supported && tweak.unsupportedReason && (
                      <div className="flex items-center gap-2 rounded-lg bg-subtle/80 px-2.5 py-1.5 text-[11.5px] text-muted-foreground">
                        <Info className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} />
                        <span>{tweak.unsupportedReason}</span>
                      </div>
                    )}

                    {tweak.unknownError && (
                      <div className="flex items-center gap-2 rounded-lg bg-danger-soft px-2.5 py-1.5 text-[11.5px] text-danger-text">
                        <AlertTriangle
                          className="h-3.5 w-3.5 shrink-0"
                          strokeWidth={1.75}
                        />
                        <span className="break-words">{tweak.unknownError}</span>
                      </div>
                    )}
                  </article>
                );
              })}
            </div>
          )}
        </div>
      </ScrollArea>
    </div>
  );
}
