use crate::core::i18n::LocalizedText;
use crate::platform::{BuildConstraint, WindowsVersion};
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Safety badge shown on every tweak card instead of cryptic technical warnings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SafetyLevel {
    /// 🟢 Safe for everyone — does not alter expected UX or core workflows.
    Safe,
    /// 🟡 Advanced — changes familiar Windows behavior (e.g. disables hibernation or removes built-in apps).
    Advanced,
}

impl SafetyLevel {
    pub const fn label(self) -> LocalizedText {
        match self {
            Self::Safe => LocalizedText::new("Безопасно", "Safe"),
            Self::Advanced => LocalizedText::new("Продвинутое", "Advanced"),
        }
    }

    pub const fn badge_hint(self) -> LocalizedText {
        match self {
            Self::Safe => LocalizedText::new(
                "Можно смело включать всем — ничего не ломает",
                "Safe for everyone — will not break system features",
            ),
            Self::Advanced => LocalizedText::new(
                "Меняет привычное поведение системы (легко отменить)",
                "Changes familiar system behavior (fully reversible)",
            ),
        }
    }
}

/// User-friendly categories for the Tweaks tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TweakCategory {
    Privacy,
    Performance,
    Usability,
    Cleanup,
}

impl TweakCategory {
    pub const ALL: [Self; 4] = [
        Self::Privacy,
        Self::Performance,
        Self::Usability,
        Self::Cleanup,
    ];

    pub const fn label(self) -> LocalizedText {
        match self {
            Self::Privacy => LocalizedText::new("Приватность", "Privacy"),
            Self::Performance => LocalizedText::new("Скорость", "Performance"),
            Self::Usability => LocalizedText::new("Удобство", "Usability"),
            Self::Cleanup => LocalizedText::new("Очистка мусора", "Cleanup"),
        }
    }
}

/// 1-click presets displayed on the Quick Start screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PresetId {
    /// Removes ads, bloat, and telemetry without breaking anything.
    BasicComfort,
    /// Maximum responsiveness, power plan, background service & overlay cleanup.
    GamingMode,
    /// Lightens visual effects and startup clutter for older/low-spec PCs.
    LowEndPc,
}

impl PresetId {
    pub const ALL: [Self; 3] = [Self::BasicComfort, Self::GamingMode, Self::LowEndPc];

    pub const fn title(self) -> LocalizedText {
        match self {
            Self::BasicComfort => LocalizedText::new("Базовый комфорт", "Basic Comfort"),
            Self::GamingMode => LocalizedText::new("Игровой режим", "Gaming Mode"),
            Self::LowEndPc => LocalizedText::new("Для слабого ПК", "Low-End PC"),
        }
    }

    pub const fn description(self) -> LocalizedText {
        match self {
            Self::BasicComfort => LocalizedText::new(
                "Убирает рекламу, лишний мусор и телеметрию, ничего не ломает.",
                "Removes ads, clutter, and telemetry without breaking anything.",
            ),
            Self::GamingMode => LocalizedText::new(
                "Максимальная отзывчивость, лучшая схема питания и отключение лишних оверлеев.",
                "Maximum responsiveness, high-performance power plan, and fewer overlays.",
            ),
            Self::LowEndPc => LocalizedText::new(
                "Облегчает анимации, отключает лишние фоновые задачи и чистит автозагрузку.",
                "Simplifies visual effects, disables background clutter, and trims startup.",
            ),
        }
    }

    pub const fn highlights(self) -> [LocalizedText; 3] {
        match self {
            Self::BasicComfort => [
                LocalizedText::new(
                    "Отключает рекламу, советы и телеметрию",
                    "Disables ads, tips, and telemetry",
                ),
                LocalizedText::new(
                    "Убирает навязчивые экраны настройки и виджеты",
                    "Removes post-update nagging and feed widgets",
                ),
                LocalizedText::new(
                    "Все привычные функции Windows работают как обычно",
                    "All core Windows features stay untouched",
                ),
            ],
            Self::GamingMode => [
                LocalizedText::new(
                    "Максимум FPS: отключает Xbox DVR и лишние оверлеи",
                    "Higher FPS: disables Xbox DVR & background overlays",
                ),
                LocalizedText::new(
                    "Включает схему питания высокой производительности",
                    "Activates high-performance power plan",
                ),
                LocalizedText::new(
                    "Убирает фоновый троттлинг сети и игр",
                    "Removes background gaming & network throttling",
                ),
            ],
            Self::LowEndPc => [
                LocalizedText::new(
                    "Отключает тяжёлые визуальные эффекты и прозрачность",
                    "Disables heavy animations and transparency",
                ),
                LocalizedText::new(
                    "Снижает нагрузку на диск и ОЗУ в фоне",
                    "Reduces background disk and memory usage",
                ),
                LocalizedText::new(
                    "Чистит лишние фоновые службы и автозапуск",
                    "Trims unnecessary background services and startup",
                ),
            ],
        }
    }
}

/// Live inspection state of a tweak on the current Windows machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TweakState {
    Applied,
    NotApplied,
    Unsupported(String),
    Unknown(String),
}

impl TweakState {
    pub fn is_applied(&self) -> bool {
        matches!(self, Self::Applied)
    }

    pub fn is_supported(&self) -> bool {
        !matches!(self, Self::Unsupported(_))
    }
}

/// Outcome summary of applying or reverting a tweak (used by the async UI worker in Stage 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TweakOperationReport {
    pub tweak_id: &'static str,
    pub applied: bool,
    pub needs_explorer_restart: bool,
    pub needs_reboot: bool,
}

/// Unified, 100%-reversible contract implemented by every tweak in sAmavarCHiK.
pub trait Tweak: Send + Sync {
    /// Stable machine identifier (used for logging, undo history, and presets).
    fn id(&self) -> &'static str;

    /// Simple, jargon-free title shown on the UI card.
    fn title(&self) -> LocalizedText;

    /// One-sentence plain explanation answering "Why do I need this?".
    fn description(&self) -> LocalizedText;

    /// Category tab under which the tweak card appears.
    fn category(&self) -> TweakCategory;

    /// Safety indicator badge (Safe / Advanced).
    fn safety(&self) -> SafetyLevel;

    /// Presets that activate this tweak in 1-click Quick Start mode.
    fn presets(&self) -> &'static [PresetId];

    /// Declarative Windows build constraint for this tweak.
    fn build_constraint(&self) -> BuildConstraint {
        BuildConstraint::AllModernWindows
    }

    /// Checks whether this tweak is safe and supported on the given Windows build number.
    fn is_supported(&self, os_build: u32) -> bool {
        self.build_constraint().matches_build(os_build)
    }

    /// Reads the real live system state (registry/service/package) to verify if the tweak is currently active.
    fn is_applied(&self) -> Result<bool>;

    /// Applies the tweak idempotently.
    fn apply(&self) -> Result<()>;

    /// Fully reverts the tweak back to Windows defaults.
    fn revert(&self) -> Result<()>;

    /// Whether toggling this tweak benefits from restarting Windows Explorer.
    fn requires_explorer_restart(&self) -> bool {
        false
    }

    /// Whether toggling this tweak requires a full Windows reboot to take complete effect.
    fn requires_reboot(&self) -> bool {
        false
    }
}

/// Helper that safely probes a tweak against the detected [`WindowsVersion`] without panicking.
pub fn inspect_tweak_state(
    tweak: &dyn Tweak,
    os: &WindowsVersion,
    lang: crate::core::Language,
) -> TweakState {
    if !os.is_supported() || !tweak.is_supported(os.build) {
        let reason = tweak
            .build_constraint()
            .unsupported_reason(os.build, lang)
            .unwrap_or_else(|| {
                LocalizedText::new(
                    "Не поддерживается на этой версии Windows",
                    "Unsupported on this Windows version",
                )
                .get(lang)
                .to_string()
            });
        return TweakState::Unsupported(reason);
    }

    match tweak.is_applied() {
        Ok(true) => TweakState::Applied,
        Ok(false) => TweakState::NotApplied,
        Err(err) => TweakState::Unknown(err.to_string()),
    }
}

/// Persistent session/baseline snapshot so "Revert all my tweaks" can restore prior states safely.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweakSessionSnapshot {
    pub os_build: u32,
    pub applied_ids: Vec<String>,
}

impl TweakSessionSnapshot {
    pub fn record_applied(&mut self, tweak_id: &str) {
        if !self.applied_ids.iter().any(|id| id == tweak_id) {
            self.applied_ids.push(tweak_id.to_string());
        }
    }

    pub fn remove_reverted(&mut self, tweak_id: &str) {
        self.applied_ids.retain(|id| id != tweak_id);
    }

    pub fn to_json_pretty(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_json(raw: &str) -> Result<Self> {
        Ok(serde_json::from_str(raw)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::i18n::Language;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct SampleWin11Tweak {
        active: AtomicBool,
    }

    impl Tweak for SampleWin11Tweak {
        fn id(&self) -> &'static str {
            "sample_win11_context_menu"
        }

        fn title(&self) -> LocalizedText {
            LocalizedText::new("Классическое меню ПКМ", "Classic Right-Click Menu")
        }

        fn description(&self) -> LocalizedText {
            LocalizedText::new(
                "Возвращает привычное полное меню без лишнего клика «Показать дополнительные параметры».",
                "Restores the full classic context menu without an extra click.",
            )
        }

        fn category(&self) -> TweakCategory {
            TweakCategory::Usability
        }

        fn safety(&self) -> SafetyLevel {
            SafetyLevel::Safe
        }

        fn presets(&self) -> &'static [PresetId] {
            &[PresetId::BasicComfort]
        }

        fn build_constraint(&self) -> BuildConstraint {
            BuildConstraint::Windows11Only
        }

        fn is_applied(&self) -> Result<bool> {
            Ok(self.active.load(Ordering::SeqCst))
        }

        fn apply(&self) -> Result<()> {
            self.active.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn revert(&self) -> Result<()> {
            self.active.store(false, Ordering::SeqCst);
            Ok(())
        }
    }

    #[test]
    fn tweak_lifecycle_and_os_gating_work() {
        let tweak = SampleWin11Tweak {
            active: AtomicBool::new(false),
        };
        let win10 = WindowsVersion::from_parts(10, 0, 19045, 0, "22H2", "Pro");
        let win11 = WindowsVersion::from_parts(10, 0, 22631, 0, "23H2", "Pro");

        let state_win10 = inspect_tweak_state(&tweak, &win10, Language::Ru);
        assert!(matches!(state_win10, TweakState::Unsupported(_)));

        let state_win11 = inspect_tweak_state(&tweak, &win11, Language::Ru);
        assert_eq!(state_win11, TweakState::NotApplied);

        tweak.apply().unwrap();
        assert_eq!(
            inspect_tweak_state(&tweak, &win11, Language::En),
            TweakState::Applied
        );

        tweak.revert().unwrap();
        assert_eq!(
            inspect_tweak_state(&tweak, &win11, Language::En),
            TweakState::NotApplied
        );
    }

    #[test]
    fn snapshot_serializes_and_tracks_applied_tweaks() {
        let mut snap = TweakSessionSnapshot {
            os_build: 26100,
            applied_ids: Vec::new(),
        };
        snap.record_applied("disable_telemetry");
        snap.record_applied("disable_telemetry");
        snap.record_applied("classic_context_menu");
        assert_eq!(snap.applied_ids.len(), 2);

        let json = snap.to_json_pretty().unwrap();
        let restored = TweakSessionSnapshot::from_json(&json).unwrap();
        assert_eq!(restored, snap);

        snap.remove_reverted("disable_telemetry");
        assert_eq!(snap.applied_ids, vec!["classic_context_menu"]);
    }
}
