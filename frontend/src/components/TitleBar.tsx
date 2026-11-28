import { Copy, Maximize2, Minimize2, Minus, Moon, Square, Sun, X } from "lucide-react";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { startDraggingWindow } from "@/lib/api";
import type { Language, ThemeMode } from "@/types";

interface TitleBarProps {
  lang: Language;
  theme: ThemeMode;
  isFullscreen: boolean;
  isMaximized: boolean;
  mockMode: boolean;
  onToggleTheme: () => void;
  onToggleLang: () => void;
  onToggleFullscreen: () => void;
  onMinimize: () => void;
  onToggleMaximize: () => void;
  onClose: () => void;
}

export function TitleBar({
  lang,
  theme,
  isFullscreen,
  isMaximized,
  mockMode,
  onToggleTheme,
  onToggleLang,
  onToggleFullscreen,
  onMinimize,
  onToggleMaximize,
  onClose,
}: TitleBarProps) {
  const handleDragMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button === 0 && e.detail === 1) {
      void startDraggingWindow();
    }
  };

  return (
    <header
      data-testid="titlebar"
      className="h-10 shrink-0 bg-sidebar border-b border-border flex items-center justify-between pl-4 select-none"
    >
      <div
        data-tauri-drag-region
        onMouseDown={handleDragMouseDown}
        onDoubleClick={onToggleMaximize}
        className="flex-1 h-full flex items-center gap-2.5 min-w-0 cursor-default"
      >
        <span className="text-[12.5px] font-semibold tracking-tight text-foreground">
          sAmavarCHiK
        </span>
        <span className="text-[11.5px] text-muted-foreground hidden sm:inline">
          {lang === "ru"
            ? "Системный твикер и установщик для Windows"
            : "Windows System Tweaker & App Installer"}
        </span>
        {mockMode && (
          <span className="rounded px-1.5 py-0.5 text-[10.5px] font-medium bg-accent-soft text-accent-ink border border-accent/25">
            MOCK
          </span>
        )}
      </div>

      <div className="flex items-center h-full shrink-0">
        <div className="flex items-center gap-1 pr-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <button
                type="button"
                data-testid="theme-toggle"
                onClick={onToggleTheme}
                aria-label={theme === "dark" ? "Light theme" : "Dark theme"}
                className="h-7 w-7 inline-flex items-center justify-center rounded-md text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors"
              >
                {theme === "dark" ? (
                  <Sun className="h-3.5 w-3.5" strokeWidth={1.75} />
                ) : (
                  <Moon className="h-3.5 w-3.5" strokeWidth={1.75} />
                )}
              </button>
            </TooltipTrigger>
            <TooltipContent>
              {theme === "dark"
                ? lang === "ru"
                  ? "Светлая тема"
                  : "Light theme"
                : lang === "ru"
                ? "Тёмная тема"
                : "Dark theme"}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <button
                type="button"
                data-testid="lang-toggle"
                onClick={onToggleLang}
                aria-label="Switch language"
                className="h-7 px-2 inline-flex items-center justify-center rounded-md text-[11.5px] font-semibold text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors tabular-nums"
              >
                {lang.toUpperCase()}
              </button>
            </TooltipTrigger>
            <TooltipContent>
              {lang === "ru" ? "Switch to English" : "Переключить на русский"}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <button
                type="button"
                data-testid="fullscreen-toggle"
                onClick={onToggleFullscreen}
                aria-label="Toggle Fullscreen (F11)"
                className="h-7 w-7 inline-flex items-center justify-center rounded-md text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors"
              >
                {isFullscreen ? (
                  <Minimize2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                ) : (
                  <Maximize2 className="h-3.5 w-3.5" strokeWidth={1.75} />
                )}
              </button>
            </TooltipTrigger>
            <TooltipContent>
              {lang === "ru"
                ? "Во весь экран без рамок (F11)"
                : "Toggle Fullscreen (F11)"}
            </TooltipContent>
          </Tooltip>
        </div>

        <div className="flex items-center h-full border-l border-border">
          <button
            type="button"
            data-testid="win-minimize"
            onClick={onMinimize}
            aria-label={lang === "ru" ? "Свернуть" : "Minimize"}
            className="h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors"
          >
            <Minus className="h-3.5 w-3.5" strokeWidth={1.75} />
          </button>
          <button
            type="button"
            data-testid="win-maximize"
            onClick={onToggleMaximize}
            aria-label={lang === "ru" ? "Развернуть / Восстановить" : "Maximize / Restore"}
            className="h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-subtle transition-colors"
          >
            {isMaximized ? (
              <Copy className="h-3 w-3" strokeWidth={1.75} />
            ) : (
              <Square className="h-3 w-3" strokeWidth={1.75} />
            )}
          </button>
          <button
            type="button"
            data-testid="win-close"
            onClick={onClose}
            aria-label={lang === "ru" ? "Закрыть" : "Close"}
            className="h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:bg-danger-fill hover:text-white transition-colors"
          >
            <X className="h-3.5 w-3.5" strokeWidth={1.75} />
          </button>
        </div>
      </div>
    </header>
  );
}
