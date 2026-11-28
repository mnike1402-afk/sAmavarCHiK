export type Language = "ru" | "en";
export type ThemeMode = "dark" | "light";
export type NavTab = "quickstart" | "tweaks" | "apps" | "rescue";

export interface LocalizedText {
  ru: string;
  en: string;
}

export interface ProgressEventPayload {
  taskId: number;
  phase: "started" | "progress" | "finished";
  title: string;
  fraction: number;
  message: string;
  isError: boolean;
  success: boolean;
  needsExplorerRestart: boolean;
  needsReboot: boolean;
}

export interface TweakDto {
  id: string;
  title: LocalizedText;
  description: LocalizedText;
  category: "privacy" | "performance" | "usability" | "cleanup";
  categoryLabel: LocalizedText;
  safety: "safe" | "advanced";
  safetyLabel: LocalizedText;
  presets: string[];
  supported: boolean;
  applied: boolean;
  unsupportedReason: string | null;
  unknownError: string | null;
  requiresExplorerRestart: boolean;
  requiresReboot: boolean;
}

export interface PresetMetaDto {
  id: string;
  title: LocalizedText;
  description: LocalizedText;
  highlights: [LocalizedText, LocalizedText, LocalizedText];
  tweakIds: string[];
}

export interface AppCategoryDto {
  id: string;
  label: LocalizedText;
}

export interface AppBundleDto {
  id: string;
  label: LocalizedText;
}

export interface AppDto {
  wingetId: string;
  name: string;
  description: LocalizedText;
  category: string;
  categoryLabel: LocalizedText;
  recommendedForFreshPc: boolean;
  bundles: string[];
}

export interface WingetStatusDto {
  ready: boolean;
  version: string | null;
  executable: string | null;
  reason: string | null;
}

export interface AppsScanDto {
  wingetStatus: WingetStatusDto;
  installedAppIds: string[];
}

export interface RestorePointInfo {
  sequence_number: number;
  description: string;
  creation_time: string;
  restore_point_type: number;
}

export interface BootstrapPayload {
  appVersion: string;
  osSummary: string;
  osGeneration: string;
  osBuild: number;
  osSupported: boolean;
  elevated: boolean;
  mockMode: boolean;
  tweaks: TweakDto[];
  presetMeta: PresetMetaDto[];
  apps: AppDto[];
  appCategories: AppCategoryDto[];
  appBundles: AppBundleDto[];
  wingetStatus: WingetStatusDto;
  installedAppIds: string[];
  snapshotCount: number;
  restorePoints: RestorePointInfo[];
}

export interface TweaksRefreshDto {
  tweaks: TweakDto[];
  snapshotCount: number;
}

export interface TweakMutationDto {
  tweakId: string;
  applied: boolean;
  supported: boolean;
  unknownError: string | null;
  snapshotCount: number;
  needsExplorerRestart: boolean;
  needsReboot: boolean;
  summary: string;
  success: boolean;
}

export interface PresetExecutionDto {
  tweaks: TweakDto[];
  snapshotCount: number;
  okCount: number;
  errCount: number;
  cancelled: boolean;
  needsExplorerRestart: boolean;
  needsReboot: boolean;
  summary: string;
}

export interface AppsInstallResultDto {
  appsScan: AppsScanDto;
  okCount: number;
  errCount: number;
  cancelled: boolean;
  summary: string;
}

export interface RestorePointCreatedDto {
  description: string;
  protectionWasEnabledAutomatically: boolean;
  restorePoints: RestorePointInfo[];
  summary: string;
}

export interface RecoveryExecutionDto {
  tweaks: TweakDto[] | null;
  snapshotCount: number | null;
  summary: string;
  warnings: string[];
  needsExplorerRestart: boolean;
  needsReboot: boolean;
  success: boolean;
}

export interface LogEntry {
  id: number;
  text: string;
  isError: boolean;
  timestamp: string;
}

export type PendingTweakAction =
  | { type: "tweak"; tweakId: string; apply: boolean }
  | { type: "preset"; presetId: string };
