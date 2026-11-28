import {
  Package,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Zap,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";
import type { Language, NavTab } from "@/types";

interface SidebarProps {
  lang: Language;
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  appVersion: string;
  osSummary: string;
  osSupported: boolean;
  elevated: boolean;
  mockMode: boolean;
  appliedCount: number;
  totalTweaks: number;
  installedAppsCount: number;
  restorePointsCount: number;
  snapshotCount: number;
}

function SamovarMark() {
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
      className="shrink-0"
    >
      <path
        d="M9 3.5h6M10.5 3.5V6h3V3.5"
        stroke="#F59E0B"
        strokeWidth="1.75"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M7.5 8.2C7.5 6.9 9.2 6 12 6s4.5.9 4.5 2.2v4.6c0 2.5-1.9 4.2-4.5 4.2s-4.5-1.7-4.5-4.2V8.2Z"
        stroke="#F59E0B"
        strokeWidth="1.75"
        strokeLinejoin="round"
      />
      <path
        d="M7.5 9.2H5.6a1.1 1.1 0 0 0-1.1 1.1v1.4a1.1 1.1 0 0 0 1.1 1.1h1.9M16.5 9.2h1.9a1.1 1.1 0 0 1 1.1 1.1v1.4a1.1 1.1 0 0 1-1.1 1.1h-1.9"
        stroke="currentColor"
        strokeOpacity="0.55"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
      <path
        d="M12 17v2.5M8.5 20.5h7"
        stroke="#F59E0B"
        strokeWidth="1.75"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function Sidebar({
  lang,
  activeTab,
  onSelectTab,
  appVersion,
  osSummary,
  osSupported,
  elevated,
  mockMode,
  appliedCount,
  totalTweaks,
  installedAppsCount,
  restorePointsCount,
  snapshotCount,
}: SidebarProps) {
  const navItems: Array<{
    id: NavTab;
    label: string;
    icon: typeof Zap;
    counter?: string;
    testId: string;
  }> = [
    {
      id: "quickstart",
      label: lang === "ru" ? "Быстрый старт" : "Quick Start",
      icon: Zap,
      testId: "nav-quickstart",
    },
    {
      id: "tweaks",
      label: lang === "ru" ? "Твики системы" : "System Tweaks",
      icon: SlidersHorizontal,
      counter: `${appliedCount}/${totalTweaks}`,
      testId: "nav-tweaks",
    },
    {
      id: "apps",
      label: lang === "ru" ? "Программы" : "Apps Installer",
      icon: Package,
      counter: installedAppsCount > 0 ? String(installedAppsCount) : undefined,
      testId: "nav-apps",
    },
    {
      id: "rescue",
      label: lang === "ru" ? "Спасение" : "Rescue & Restore",
      icon: ShieldAlert,
      counter: restorePointsCount > 0 ? String(restorePointsCount) : undefined,
      testId: "nav-rescue",
    },
  ];

  return (
    <aside
      data-testid="sidebar"
      className="w-[250px] shrink-0 bg-sidebar border-r border-border flex flex-col justify-between p-3.5 select-none"
    >
      <div className="space-y-5">
        <div className="flex items-center gap-3 px-2 pt-1">
          <div className="h-9 w-9 rounded-lg bg-card border border-border flex items-center justify-center text-foreground">
            <SamovarMark />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <span className="text-[15px] font-bold tracking-tight text-foreground">
                sAmavarCHiK
              </span>
              <span className="text-[11px] font-medium text-muted-foreground tabular-nums">
                v{appVersion}
              </span>
            </div>
            <p className="text-[11.5px] text-muted-foreground truncate">
              {lang === "ru" ? "Твики и софт без лишнего" : "Clean Windows Utility"}
            </p>
          </div>
        </div>

        <nav aria-label="Primary navigation" className="space-y-1">
          {navItems.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                data-testid={item.testId}
                aria-current={active ? "page" : undefined}
                onClick={() => onSelectTab(item.id)}
                className={cn(
                  "relative w-full flex items-center justify-between gap-2.5 px-3 py-2.5 rounded-lg text-[13.5px] transition-colors duration-150",
                  active
                    ? "bg-card text-foreground font-semibold border border-border"
                    : "text-muted-foreground hover:text-foreground hover:bg-card/60 border border-transparent font-medium"
                )}
              >
                {active && (
                  <span
                    aria-hidden="true"
                    className="absolute left-0 top-1/2 -translate-y-1/2 h-5 w-[3px] rounded-r-full bg-accent"
                  />
                )}
                <span className="flex items-center gap-2.5 min-w-0">
                  <Icon
                    className={cn(
                      "h-4 w-4 shrink-0",
                      active ? "text-accent" : "text-muted-foreground"
                    )}
                    strokeWidth={1.75}
                  />
                  <span className="truncate">{item.label}</span>
                </span>
                {item.counter && (
                  <span
                    className={cn(
                      "text-[11px] font-medium tabular-nums rounded-md px-1.5 py-0.5",
                      active
                        ? "bg-subtle text-foreground"
                        : "text-muted-foreground bg-subtle/60"
                    )}
                  >
                    {item.counter}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      <div
        data-testid="system-status-card"
        className="rounded-xl border border-border bg-card p-3 space-y-2.5"
      >
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="text-[11px] uppercase tracking-wider font-semibold text-muted-foreground">
              {lang === "ru" ? "Система" : "System"}
            </div>
            <div className="mt-0.5 text-[12px] font-medium text-foreground leading-snug break-words">
              {osSummary}
            </div>
          </div>
        </div>

        <div className="flex flex-wrap gap-1.5">
          {elevated ? (
            <Badge variant="safe" className="px-2 py-0.5 text-[11px]">
              <ShieldCheck className="h-3 w-3" strokeWidth={1.75} />
              {lang === "ru" ? "Администратор" : "Administrator"}
            </Badge>
          ) : (
            <Badge variant="warning" className="px-2 py-0.5 text-[11px]">
              <ShieldAlert className="h-3 w-3" strokeWidth={1.75} />
              {lang === "ru" ? "Без прав админа" : "Standard User"}
            </Badge>
          )}

          {!osSupported && (
            <Badge variant="danger" className="px-2 py-0.5 text-[11px]">
              {lang === "ru" ? "Старая ОС" : "Legacy OS"}
            </Badge>
          )}

          {mockMode && (
            <Badge variant="warning" className="px-2 py-0.5 text-[11px]">
              Mock Mode
            </Badge>
          )}
        </div>

        <div className="pt-2 border-t border-border flex items-center justify-between text-[11.5px] text-muted-foreground tabular-nums">
          <span>{lang === "ru" ? "Откат сессии" : "Undo snapshots"}</span>
          <span className="font-semibold text-foreground">{snapshotCount}</span>
        </div>
      </div>
    </aside>
  );
}
