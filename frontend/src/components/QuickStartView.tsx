import {
  ArrowRight,
  Check,
  Gamepad2,
  Gauge,
  History,
  Package,
  RotateCcw,
  ShieldCheck,
  SlidersHorizontal,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { t } from "@/lib/api";
import { cn } from "@/lib/utils";
import type {
  Language,
  NavTab,
  PresetMetaDto,
  RestorePointInfo,
  TweakDto,
} from "@/types";

interface QuickStartViewProps {
  lang: Language;
  presets: PresetMetaDto[];
  tweaks: TweakDto[];
  restorePoints: RestorePointInfo[];
  busy: boolean;
  onApplyPreset: (presetId: string) => void;
  onRevertPreset: (presetId: string) => void;
  onCreateRestorePoint: () => void;
  onNavigate: (tab: NavTab) => void;
}

const PRESET_ICONS = {
  basic_comfort: ShieldCheck,
  gaming_mode: Gamepad2,
  low_end_pc: Gauge,
} as const;

export function QuickStartView({
  lang,
  presets,
  tweaks,
  restorePoints,
  busy,
  onApplyPreset,
  onRevertPreset,
  onCreateRestorePoint,
  onNavigate,
}: QuickStartViewProps) {
  const tweakMap = new Map(tweaks.map((item) => [item.id, item]));
  const latestRp = restorePoints[0] ?? null;

  return (
    <ScrollArea className="h-full">
      <div className="max-w-[1440px] mx-auto px-6 py-6 space-y-6">
        <div className="flex flex-col gap-3 md:flex-row md:items-end md:justify-between">
          <div className="space-y-1">
            <h1 className="text-[22px] font-semibold tracking-tight text-foreground">
              {lang === "ru" ? "Быстрая настройка Windows" : "Quick Windows Setup"}
            </h1>
            <p className="text-[13.5px] text-muted-foreground max-w-2xl leading-relaxed">
              {lang === "ru"
                ? "Выберите готовый профиль под свои задачи. Каждый твик полностью обратим, а перед первым изменением мы предложим создать точку восстановления."
                : "Choose a curated profile tailored to your PC. Every tweak is fully reversible, and you can create a safety restore point before the first change."}
            </p>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            {latestRp ? (
              <Badge variant="safe" className="py-1 px-3 text-[12px] tabular-nums">
                <History className="h-3.5 w-3.5" strokeWidth={1.75} />
                {lang === "ru"
                  ? `Последняя точка: №${latestRp.sequence_number}`
                  : `Latest checkpoint: #${latestRp.sequence_number}`}
              </Badge>
            ) : (
              <Button
                variant="secondary"
                size="sm"
                data-testid="quickstart-create-rp"
                disabled={busy}
                onClick={onCreateRestorePoint}
              >
                <History className="h-3.5 w-3.5 text-accent" strokeWidth={1.75} />
                {lang === "ru" ? "Создать точку отката" : "Create Restore Point"}
              </Button>
            )}
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
          {presets.map((preset) => {
            const Icon =
              PRESET_ICONS[preset.id as keyof typeof PRESET_ICONS] ?? ShieldCheck;
            const supportedTweaks = preset.tweakIds
              .map((id) => tweakMap.get(id))
              .filter((item): item is TweakDto => Boolean(item && item.supported));
            const appliedInPreset = supportedTweaks.filter((item) => item.applied).length;
            const totalInPreset = supportedTweaks.length;
            const allApplied = totalInPreset > 0 && appliedInPreset === totalInPreset;

            return (
              <section
                key={preset.id}
                data-testid={`preset-card-${preset.id}`}
                className={cn(
                  "rounded-xl border bg-card p-5 flex flex-col justify-between transition-colors duration-150",
                  allApplied ? "border-safe/40" : "border-border hover:border-border-strong"
                )}
              >
                <div className="space-y-4">
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex items-center gap-3 min-w-0">
                      <div className="h-10 w-10 rounded-lg bg-accent-soft border border-accent/25 flex items-center justify-center shrink-0">
                        <Icon className="h-5 w-5 text-accent-ink" strokeWidth={1.75} />
                      </div>
                      <div className="min-w-0">
                        <h2 className="text-[16px] font-semibold text-foreground leading-tight">
                          {t(preset.title, lang)}
                        </h2>
                        <span className="text-[11.5px] text-muted-foreground tabular-nums">
                          {lang === "ru"
                            ? `${totalInPreset} твиков в профиле`
                            : `${totalInPreset} tweaks included`}
                        </span>
                      </div>
                    </div>

                    <Badge
                      variant={allApplied ? "safe" : appliedInPreset > 0 ? "warning" : "neutral"}
                      className="tabular-nums shrink-0"
                    >
                      {appliedInPreset}/{totalInPreset}
                    </Badge>
                  </div>

                  <p className="text-[13px] text-muted-foreground leading-relaxed">
                    {t(preset.description, lang)}
                  </p>

                  <ul className="space-y-2 pt-1">
                    {preset.highlights.map((highlight, idx) => (
                      <li
                        key={idx}
                        className="flex items-start gap-2.5 text-[12.5px] text-foreground/90 leading-snug"
                      >
                        <Check
                          className="h-4 w-4 text-accent shrink-0 mt-0.5"
                          strokeWidth={2}
                        />
                        <span>{t(highlight, lang)}</span>
                      </li>
                    ))}
                  </ul>
                </div>

                <div className="mt-6 pt-4 border-t border-border flex items-center gap-2.5">
                  <Button
                    variant="primary"
                    size="md"
                    data-testid={`preset-apply-${preset.id}`}
                    disabled={busy}
                    onClick={() => onApplyPreset(preset.id)}
                    className="flex-1"
                  >
                    {lang === "ru" ? "Применить пресет" : "Apply preset"}
                  </Button>
                  <Button
                    variant="outline"
                    size="md"
                    data-testid={`preset-revert-${preset.id}`}
                    disabled={busy || appliedInPreset === 0}
                    onClick={() => onRevertPreset(preset.id)}
                  >
                    <RotateCcw className="h-3.5 w-3.5" strokeWidth={1.75} />
                    {lang === "ru" ? "Откатить" : "Revert"}
                  </Button>
                </div>
              </section>
            );
          })}
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <button
            type="button"
            data-testid="quickstart-goto-tweaks"
            onClick={() => onNavigate("tweaks")}
            className="group rounded-xl border border-border bg-card hover:bg-card-hover hover:border-border-strong p-4 text-left transition-colors flex items-center justify-between gap-4"
          >
            <div className="flex items-center gap-3.5 min-w-0">
              <div className="h-9 w-9 rounded-lg bg-subtle flex items-center justify-center shrink-0">
                <SlidersHorizontal className="h-4 w-4 text-foreground" strokeWidth={1.75} />
              </div>
              <div className="min-w-0">
                <div className="text-[14px] font-semibold text-foreground">
                  {lang === "ru"
                    ? "Тонкая настройка вручную"
                    : "Manual Per-Tweak Control"}
                </div>
                <div className="text-[12.5px] text-muted-foreground truncate">
                  {lang === "ru"
                    ? "Приватность, производительность, интерфейс и очистка"
                    : "Privacy, speed, usability, and bloatware cleanup"}
                </div>
              </div>
            </div>
            <ArrowRight
              className="h-4 w-4 text-muted-foreground group-hover:text-foreground transition-colors shrink-0"
              strokeWidth={1.75}
            />
          </button>

          <button
            type="button"
            data-testid="quickstart-goto-apps"
            onClick={() => onNavigate("apps")}
            className="group rounded-xl border border-border bg-card hover:bg-card-hover hover:border-border-strong p-4 text-left transition-colors flex items-center justify-between gap-4"
          >
            <div className="flex items-center gap-3.5 min-w-0">
              <div className="h-9 w-9 rounded-lg bg-subtle flex items-center justify-center shrink-0">
                <Package className="h-4 w-4 text-foreground" strokeWidth={1.75} />
              </div>
              <div className="min-w-0">
                <div className="text-[14px] font-semibold text-foreground">
                  {lang === "ru"
                    ? "Установка нужных программ через Winget"
                    : "Install Essential Software via Winget"}
                </div>
                <div className="text-[12.5px] text-muted-foreground truncate">
                  {lang === "ru"
                    ? "50 проверенных программ: браузеры, драйверы/рантаймы, утилиты"
                    : "50 curated apps across browsers, runtimes, gaming, and study"}
                </div>
              </div>
            </div>
            <ArrowRight
              className="h-4 w-4 text-muted-foreground group-hover:text-foreground transition-colors shrink-0"
              strokeWidth={1.75}
            />
          </button>
        </div>
      </div>
    </ScrollArea>
  );
}
