import { useState } from "react";
import {
  FolderSync,
  History,
  RefreshCw,
  RotateCcw,
  ShieldPlus,
  Wifi,
  Wrench,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import type { Language, RestorePointInfo } from "@/types";

interface RescueViewProps {
  lang: Language;
  restorePoints: RestorePointInfo[];
  snapshotCount: number;
  appliedTweaksCount: number;
  busy: boolean;
  onCreateRestorePoint: (description: string) => void;
  onRefreshRestorePoints: () => void;
  onRevertAllTweaks: () => void;
  onResetWindowsUpdate: () => void;
  onResetNetwork: () => void;
  onRestartExplorer: () => void;
}

export function RescueView({
  lang,
  restorePoints,
  snapshotCount,
  appliedTweaksCount,
  busy,
  onCreateRestorePoint,
  onRefreshRestorePoints,
  onRevertAllTweaks,
  onResetWindowsUpdate,
  onResetNetwork,
  onRestartExplorer,
}: RescueViewProps) {
  const [rpDesc, setRpDesc] = useState("sAmavarCHiK Safety Backup");
  const [confirmRevertOpen, setConfirmRevertOpen] = useState(false);

  return (
    <ScrollArea className="h-full">
      <div className="max-w-[1440px] mx-auto px-6 py-6 space-y-5">
        <div className="space-y-1">
          <h1 className="text-[22px] font-semibold tracking-tight text-foreground">
            {lang === "ru"
              ? "Спасение и восстановление"
              : "Rescue & System Recovery"}
          </h1>
          <p className="text-[13.5px] text-muted-foreground max-w-2xl leading-relaxed">
            {lang === "ru"
              ? "Инструменты безопасности, возврат твиков в исходное состояние Windows и быстрая починка обновлений или сети."
              : "Safety checkpoints, full tweak rollback, and one-click fixes for Windows Update and network stacks."}
          </p>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {/* Card 1: Restore Points */}
          <section
            data-testid="rescue-restore-card"
            className="rounded-xl border border-border bg-card p-5 flex flex-col justify-between gap-4"
          >
            <div className="space-y-3">
              <div className="flex items-start justify-between gap-3">
                <div className="flex items-center gap-3">
                  <div className="h-9 w-9 rounded-lg bg-accent-soft border border-accent/25 flex items-center justify-center shrink-0">
                    <History className="h-4 w-4 text-accent-ink" strokeWidth={1.75} />
                  </div>
                  <div>
                    <h2 className="text-[15.5px] font-semibold text-foreground">
                      {lang === "ru"
                        ? "Точки восстановления Windows"
                        : "Windows Restore Points"}
                    </h2>
                    <p className="text-[12.5px] text-muted-foreground">
                      {lang === "ru"
                        ? "Автоматически включает защиту на диске C:, если она была выключена"
                        : "Automatically enables C: drive protection if disabled"}
                    </p>
                  </div>
                </div>

                <Button
                  variant="ghost"
                  size="icon"
                  data-testid="rescue-refresh-rps"
                  disabled={busy}
                  onClick={onRefreshRestorePoints}
                  aria-label="Refresh restore points"
                >
                  <RefreshCw className="h-4 w-4" strokeWidth={1.75} />
                </Button>
              </div>

              <div className="flex flex-col sm:flex-row gap-2">
                <Input
                  value={rpDesc}
                  onChange={(e) => setRpDesc(e.target.value)}
                  data-testid="rescue-rp-input"
                  placeholder={
                    lang === "ru" ? "Название точки отката..." : "Restore point description..."
                  }
                  disabled={busy}
                />
                <Button
                  variant="primary"
                  size="md"
                  data-testid="rescue-create-rp-btn"
                  disabled={busy}
                  onClick={() => onCreateRestorePoint(rpDesc)}
                  className="shrink-0"
                >
                  <ShieldPlus className="h-4 w-4" strokeWidth={1.75} />
                  {lang === "ru" ? "Создать точку" : "Create point"}
                </Button>
              </div>

              <div className="rounded-lg border border-border bg-canvas/70 overflow-hidden">
                <div className="px-3 py-2 border-b border-border flex items-center justify-between text-[11.5px] font-medium text-muted-foreground">
                  <span>
                    {lang === "ru" ? "Сохранённые точки" : "Saved checkpoints"}
                  </span>
                  <span className="tabular-nums">{restorePoints.length}</span>
                </div>

                {restorePoints.length === 0 ? (
                  <div className="px-3 py-4 text-[12.5px] text-muted-foreground">
                    {lang === "ru"
                      ? "Пока не найдено ни одной точки восстановления Windows."
                      : "No Windows restore points found yet."}
                  </div>
                ) : (
                  <div className="max-h-40 overflow-y-auto divide-y divide-border">
                    {restorePoints.map((rp) => (
                      <div
                        key={rp.sequence_number}
                        className="px-3 py-2 flex items-center justify-between gap-3 text-[12.5px]"
                      >
                        <div className="min-w-0 truncate font-medium text-foreground">
                          <span className="text-muted-foreground tabular-nums mr-2">
                            #{rp.sequence_number}
                          </span>
                          {rp.description}
                        </div>
                        <span className="text-[11.5px] text-muted-foreground tabular-nums shrink-0">
                          {rp.creation_time}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          </section>

          {/* Card 2: Revert All Tweaks */}
          <section
            data-testid="rescue-revert-card"
            className="rounded-xl border border-border bg-card p-5 flex flex-col justify-between gap-4"
          >
            <div className="space-y-3">
              <div className="flex items-start justify-between gap-3">
                <div className="flex items-center gap-3">
                  <div className="h-9 w-9 rounded-lg bg-danger-soft border border-danger/25 flex items-center justify-center shrink-0">
                    <RotateCcw className="h-4 w-4 text-danger-text" strokeWidth={1.75} />
                  </div>
                  <div>
                    <h2 className="text-[15.5px] font-semibold text-foreground">
                      {lang === "ru"
                        ? "Полный откат всех твиков"
                        : "Revert All Applied Tweaks"}
                    </h2>
                    <p className="text-[12.5px] text-muted-foreground">
                      {lang === "ru"
                        ? "Возвращает настройки Windows к исходному состоянию до вмешательства"
                        : "Restores Windows parameters back to defaults"}
                    </p>
                  </div>
                </div>

                <Badge variant="neutral" className="tabular-nums shrink-0">
                  {lang === "ru"
                    ? `Снимков: ${snapshotCount}`
                    : `Snapshots: ${snapshotCount}`}
                </Badge>
              </div>

              <p className="text-[13px] text-muted-foreground leading-relaxed">
                {lang === "ru"
                  ? `Сейчас на системе активно ${appliedTweaksCount} твиков из каталога, а в истории отката сохранено ${snapshotCount} записей. Вы можете безопасно вернуть стандартное поведение в один клик.`
                  : `Currently ${appliedTweaksCount} tweaks are active and ${snapshotCount} session snapshots are tracked. Use this option to cleanly revert everything back to Windows defaults.`}
              </p>
            </div>

            <div className="pt-2 border-t border-border flex justify-end">
              <Button
                variant="danger"
                size="md"
                data-testid="rescue-revert-all-btn"
                disabled={busy}
                onClick={() => setConfirmRevertOpen(true)}
              >
                <RotateCcw className="h-4 w-4" strokeWidth={1.75} />
                {lang === "ru" ? "Откатить все твики" : "Revert all tweaks"}
              </Button>
            </div>
          </section>

          {/* Card 3: Reset Windows Update */}
          <section
            data-testid="rescue-wu-card"
            className="rounded-xl border border-border bg-card p-5 flex flex-col justify-between gap-4"
          >
            <div className="space-y-3">
              <div className="flex items-center gap-3">
                <div className="h-9 w-9 rounded-lg bg-subtle flex items-center justify-center shrink-0">
                  <Wrench className="h-4 w-4 text-foreground" strokeWidth={1.75} />
                </div>
                <div>
                  <h2 className="text-[15.5px] font-semibold text-foreground">
                    {lang === "ru"
                      ? "Починить Центр обновлений Windows"
                      : "Repair Windows Update Cache"}
                  </h2>
                  <p className="text-[12.5px] text-muted-foreground">
                    {lang === "ru"
                      ? "Безопасная очистка SoftwareDistribution и перезапуск wuauserv / bits"
                      : "Clears SoftwareDistribution cache and restarts wuauserv / bits"}
                  </p>
                </div>
              </div>

              <p className="text-[13px] text-muted-foreground leading-relaxed">
                {lang === "ru"
                  ? "Помогает, если Центр обновлений или установка драйверов / Microsoft Store зависли на загрузке или выдают ошибки кэша."
                  : "Useful when Windows Update, Store downloads, or driver updates stall with corrupted download cache errors."}
              </p>
            </div>

            <div className="pt-2 border-t border-border flex justify-end">
              <Button
                variant="secondary"
                size="md"
                data-testid="rescue-wu-btn"
                disabled={busy}
                onClick={onResetWindowsUpdate}
              >
                {lang === "ru" ? "Сбросить кэш обновлений" : "Reset Update Cache"}
              </Button>
            </div>
          </section>

          {/* Card 4: Reset Network */}
          <section
            data-testid="rescue-network-card"
            className="rounded-xl border border-border bg-card p-5 flex flex-col justify-between gap-4"
          >
            <div className="space-y-3">
              <div className="flex items-center gap-3">
                <div className="h-9 w-9 rounded-lg bg-subtle flex items-center justify-center shrink-0">
                  <Wifi className="h-4 w-4 text-foreground" strokeWidth={1.75} />
                </div>
                <div>
                  <h2 className="text-[15.5px] font-semibold text-foreground">
                    {lang === "ru"
                      ? "Сброс сети и DNS-кэша"
                      : "Reset Network & DNS Cache"}
                  </h2>
                  <p className="text-[12.5px] text-muted-foreground">
                    {lang === "ru"
                      ? "netsh winsock reset + netsh int ip reset + ipconfig /flushdns"
                      : "netsh winsock reset + netsh int ip reset + ipconfig /flushdns"}
                  </p>
                </div>
              </div>

              <p className="text-[13px] text-muted-foreground leading-relaxed">
                {lang === "ru"
                  ? "Очищает повреждённые сетевые сокеты и устаревшие DNS-записи при обрывах интернета или проблемах после VPN."
                  : "Fixes broken Winsock entries and stale DNS records after VPN client glitches or connection drops."}
              </p>
            </div>

            <div className="pt-2 border-t border-border flex justify-end">
              <Button
                variant="secondary"
                size="md"
                data-testid="rescue-network-btn"
                disabled={busy}
                onClick={onResetNetwork}
              >
                {lang === "ru" ? "Сбросить сеть и DNS" : "Reset Network & DNS"}
              </Button>
            </div>
          </section>
        </div>

        <section className="rounded-xl border border-border bg-card p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="h-9 w-9 rounded-lg bg-subtle flex items-center justify-center shrink-0">
              <FolderSync className="h-4 w-4 text-foreground" strokeWidth={1.75} />
            </div>
            <div className="min-w-0">
              <div className="text-[14px] font-semibold text-foreground">
                {lang === "ru"
                  ? "Перезапустить Проводник (explorer.exe)"
                  : "Restart Windows Explorer (explorer.exe)"}
              </div>
              <div className="text-[12.5px] text-muted-foreground">
                {lang === "ru"
                  ? "Мгновенно применяет изменения контекстного меню, расширений файлов и панели задач."
                  : "Immediately applies context menu, hidden file, and taskbar tweaks."}
              </div>
            </div>
          </div>

          <Button
            variant="outline"
            size="md"
            data-testid="rescue-explorer-btn"
            disabled={busy}
            onClick={onRestartExplorer}
            className="shrink-0"
          >
            {lang === "ru" ? "Перезапустить Проводник" : "Restart Explorer"}
          </Button>
        </section>

        <Dialog open={confirmRevertOpen} onOpenChange={setConfirmRevertOpen}>
          <DialogContent>
            <DialogTitle>
              {lang === "ru"
                ? "Откатить все применённые твики?"
                : "Revert all applied tweaks?"}
            </DialogTitle>
            <DialogDescription>
              {lang === "ru"
                ? "Все изменения реестра, служб и настроек, выполненные в sAmavarCHiK, будут возвращены к стандартным значениям Windows."
                : "All registry, service, and usability tweaks modified by sAmavarCHiK will be restored to Windows defaults."}
            </DialogDescription>
            <div className="mt-5 flex justify-end gap-2.5">
              <Button
                variant="outline"
                onClick={() => setConfirmRevertOpen(false)}
              >
                {lang === "ru" ? "Отмена" : "Cancel"}
              </Button>
              <Button
                variant="danger"
                data-testid="confirm-revert-all-btn"
                onClick={() => {
                  setConfirmRevertOpen(false);
                  onRevertAllTweaks();
                }}
              >
                {lang === "ru" ? "Да, откатить всё" : "Yes, revert all"}
              </Button>
            </div>
          </DialogContent>
        </Dialog>
      </div>
    </ScrollArea>
  );
}
