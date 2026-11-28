use crate::core::{LocalizedText, PresetId, SafetyLevel, Tweak, TweakCategory};
use crate::error::TweakError;
use crate::platform::{
    BuildConstraint, notify_shell_settings_changed, run_hidden,
};
use crate::tweaks::appx::{
    AppxPackageSpec, are_any_appx_installed, remove_appx_packages, restore_appx_packages,
};
use crate::tweaks::registry::{RegHive, RegOp, RegRule, read_dword, read_string};
use crate::tweaks::services::{ServiceRule, ServiceStartMode};
use anyhow::{Context, Result, bail};

const HIGH_PERFORMANCE_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const ULTIMATE_SOURCE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
const SAMAVARCHIK_ULTIMATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb62";
const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

/// Declarative composite tweak backed by registry rules, service rules, and shell notifications.
struct DeclarativeTweak {
    id: &'static str,
    title: LocalizedText,
    description: LocalizedText,
    category: TweakCategory,
    safety: SafetyLevel,
    presets: &'static [PresetId],
    constraint: BuildConstraint,
    reg_rules: &'static [RegRule],
    service_rules: &'static [ServiceRule],
    notify_shell: bool,
    needs_explorer_restart: bool,
    needs_reboot: bool,
}

impl Tweak for DeclarativeTweak {
    fn id(&self) -> &'static str {
        self.id
    }

    fn title(&self) -> LocalizedText {
        self.title
    }

    fn description(&self) -> LocalizedText {
        self.description
    }

    fn category(&self) -> TweakCategory {
        self.category
    }

    fn safety(&self) -> SafetyLevel {
        self.safety
    }

    fn presets(&self) -> &'static [PresetId] {
        self.presets
    }

    fn build_constraint(&self) -> BuildConstraint {
        self.constraint
    }

    fn is_applied(&self) -> Result<bool> {
        for rule in self.reg_rules {
            if !rule.is_applied()? {
                return Ok(false);
            }
        }
        for svc in self.service_rules {
            if !svc.is_applied()? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn apply(&self) -> Result<()> {
        for rule in self.reg_rules {
            rule.apply()?;
        }
        for svc in self.service_rules {
            svc.apply()?;
        }
        if self.notify_shell {
            notify_shell_settings_changed();
        }
        Ok(())
    }

    fn revert(&self) -> Result<()> {
        for svc in self.service_rules.iter().rev() {
            svc.revert()?;
        }
        for rule in self.reg_rules.iter().rev() {
            rule.revert()?;
        }
        if self.notify_shell {
            notify_shell_settings_changed();
        }
        Ok(())
    }

    fn requires_explorer_restart(&self) -> bool {
        self.needs_explorer_restart
    }

    fn requires_reboot(&self) -> bool {
        self.needs_reboot
    }
}

/// Switches Windows power plan to Ultimate / High Performance and cleanly reverts to Balanced.
struct PowerPlanTweak;

impl Tweak for PowerPlanTweak {
    fn id(&self) -> &'static str {
        "power_plan_high_performance"
    }

    fn title(&self) -> LocalizedText {
        LocalizedText::new(
            "Максимальная производительность питания",
            "High / Ultimate Performance Power Plan",
        )
    }

    fn description(&self) -> LocalizedText {
        LocalizedText::new(
            "Не даёт процессору засыпать в играх и тяжёлых задачах, убирая микролаги от экономии энергии.",
            "Keeps CPU responsive under load and prevents power-saving micro-stutters.",
        )
    }

    fn category(&self) -> TweakCategory {
        TweakCategory::Performance
    }

    fn safety(&self) -> SafetyLevel {
        SafetyLevel::Safe
    }

    fn presets(&self) -> &'static [PresetId] {
        &[PresetId::GamingMode]
    }

    fn is_applied(&self) -> Result<bool> {
        if let Some(active) = active_power_scheme_guid() {
            let lower = active.to_ascii_lowercase();
            if lower == HIGH_PERFORMANCE_GUID
                || lower == ULTIMATE_SOURCE_GUID
                || lower == SAMAVARCHIK_ULTIMATE_GUID
            {
                return Ok(true);
            }
            let scheme_key = format!(
                r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes\{lower}"
            );
            if let Ok(Some(friendly)) = read_string(RegHive::Hklm, &scheme_key, "FriendlyName") {
                let f = friendly.to_ascii_lowercase();
                if f.contains("high performance") || f.contains("ultimate performance") {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn apply(&self) -> Result<()> {
        // 1. Try existing Ultimate Performance if already visible.
        if run_hidden("powercfg.exe", &["/setactive", ULTIMATE_SOURCE_GUID])
            .is_ok_and(|o| o.success)
        {
            return Ok(());
        }

        // 2. Try existing deterministic sAmavarCHiK Ultimate scheme, or duplicate from Ultimate template.
        if run_hidden("powercfg.exe", &["/setactive", SAMAVARCHIK_ULTIMATE_GUID])
            .is_ok_and(|o| o.success)
        {
            return Ok(());
        }
        if run_hidden(
            "powercfg.exe",
            &[
                "/duplicatescheme",
                ULTIMATE_SOURCE_GUID,
                SAMAVARCHIK_ULTIMATE_GUID,
            ],
        )
        .is_ok_and(|o| o.success)
            && run_hidden("powercfg.exe", &["/setactive", SAMAVARCHIK_ULTIMATE_GUID])
                .is_ok_and(|o| o.success)
        {
            return Ok(());
        }

        // 3. Fall back to standard High Performance scheme (available on most desktop/laptop builds).
        let out = run_hidden("powercfg.exe", &["/setactive", HIGH_PERFORMANCE_GUID])
            .context("Failed to execute powercfg /setactive")?;
        if !out.success {
            return Err(TweakError::Configuration(format!(
                "powercfg failed: {}",
                out.combined_message()
            ))
            .into());
        }
        Ok(())
    }

    fn revert(&self) -> Result<()> {
        let out = run_hidden("powercfg.exe", &["/setactive", BALANCED_GUID])
            .context("Failed to revert power scheme to Balanced")?;
        if !out.success {
            return Err(TweakError::Configuration(format!(
                "powercfg balanced failed: {}",
                out.combined_message()
            ))
            .into());
        }
        Ok(())
    }
}

fn active_power_scheme_guid() -> Option<String> {
    if let Ok(Some(guid)) = read_string(
        RegHive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes",
        "ActivePowerScheme",
    ) {
        if let Some(parsed) = extract_guid(&guid) {
            return Some(parsed);
        }
    }

    let out = run_hidden("powercfg.exe", &["/getactivescheme"]).ok()?;
    if out.success {
        return extract_guid(&out.stdout);
    }
    None
}

fn extract_guid(text: &str) -> Option<String> {
    for token in text.split(|c: char| !c.is_ascii_hexdigit() && c != '-') {
        if token.len() == 36
            && token.as_bytes()[8] == b'-'
            && token.as_bytes()[13] == b'-'
            && token.as_bytes()[18] == b'-'
            && token.as_bytes()[23] == b'-'
        {
            return Some(token.to_ascii_lowercase());
        }
    }
    None
}

/// Manages Windows Hibernation (`powercfg /hibernate off|on`), inspecting real kernel power state.
struct HibernationTweak;

impl Tweak for HibernationTweak {
    fn id(&self) -> &'static str {
        "disable_hibernation"
    }

    fn title(&self) -> LocalizedText {
        LocalizedText::new(
            "Отключить гибернацию (очистить hiberfil.sys)",
            "Disable Hibernation (Free hiberfil.sys Space)",
        )
    }

    fn description(&self) -> LocalizedText {
        LocalizedText::new(
            "Освобождает несколько гигабайт на системном SSD за счёт удаления скрытого файла сна (не рекомендуется, если вы часто используете гибернацию на ноутбуке).",
            "Frees several gigabytes on your SSD by removing the hibernation file (avoid if you rely on Hibernate on a laptop).",
        )
    }

    fn category(&self) -> TweakCategory {
        TweakCategory::Performance
    }

    fn safety(&self) -> SafetyLevel {
        SafetyLevel::Advanced
    }

    fn presets(&self) -> &'static [PresetId] {
        &[PresetId::LowEndPc]
    }

    fn is_applied(&self) -> Result<bool> {
        let power_path = r"SYSTEM\CurrentControlSet\Control\Power";
        match read_dword(RegHive::Hklm, power_path, "HibernateEnabled")? {
            Some(0) => Ok(true),
            Some(_) => Ok(false),
            None => Ok(read_dword(RegHive::Hklm, power_path, "HibernateEnabledDefault")? == Some(0)),
        }
    }

    fn apply(&self) -> Result<()> {
        let out = run_hidden("powercfg.exe", &["/hibernate", "off"])
            .context("Failed to execute powercfg /hibernate off")?;
        if !out.success {
            bail!(
                "Не удалось отключить гибернацию: {}",
                out.combined_message()
            );
        }
        Ok(())
    }

    fn revert(&self) -> Result<()> {
        let out = run_hidden("powercfg.exe", &["/hibernate", "on"])
            .context("Failed to execute powercfg /hibernate on")?;
        if !out.success {
            bail!("Не удалось включить гибернацию: {}", out.combined_message());
        }
        Ok(())
    }
}

/// Manages OneDrive user startup without deleting the OneDrive installation.
struct OneDriveAutostartTweak;

const ONEDRIVE_DISABLED_BIN: &[u8] = &[
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const ONEDRIVE_ENABLED_BIN: &[u8] = &[
    0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

impl Tweak for OneDriveAutostartTweak {
    fn id(&self) -> &'static str {
        "disable_onedrive_autostart"
    }

    fn title(&self) -> LocalizedText {
        LocalizedText::new(
            "Убрать OneDrive из автозагрузки",
            "Disable OneDrive Startup",
        )
    }

    fn description(&self) -> LocalizedText {
        LocalizedText::new(
            "Запрещает облаку OneDrive запускаться вместе с Windows и тормозить старт системы, не удаляя сам клиент.",
            "Stops OneDrive from launching automatically at boot without uninstalling it.",
        )
    }

    fn category(&self) -> TweakCategory {
        TweakCategory::Cleanup
    }

    fn safety(&self) -> SafetyLevel {
        SafetyLevel::Advanced
    }

    fn presets(&self) -> &'static [PresetId] {
        &[PresetId::LowEndPc]
    }

    fn is_applied(&self) -> Result<bool> {
        // If OneDrive is not in HKCU Run at all, startup is clean unless explicitly disabled.
        let run_entry = read_string(
            RegHive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            "OneDrive",
        )?;
        if run_entry.is_none() {
            return Ok(true);
        }

        let approval = RegRule::set_binary(
            RegHive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "OneDrive",
            ONEDRIVE_DISABLED_BIN,
            ONEDRIVE_ENABLED_BIN,
        );
        Ok(approval.is_applied()?)
    }

    fn apply(&self) -> Result<()> {
        let approval = RegRule::set_binary(
            RegHive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "OneDrive",
            ONEDRIVE_DISABLED_BIN,
            ONEDRIVE_ENABLED_BIN,
        );
        approval.apply()?;
        Ok(())
    }

    fn revert(&self) -> Result<()> {
        let approval = RegRule::set_binary(
            RegHive::Hkcu,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "OneDrive",
            ONEDRIVE_DISABLED_BIN,
            ONEDRIVE_ENABLED_BIN,
        );
        approval.revert()?;
        Ok(())
    }
}

/// Safely removes preinstalled non-essential bloatware AppX apps while keeping Microsoft Store & Xbox Game Bar intact.
struct AppxRemovalTweak {
    id: &'static str,
    title: LocalizedText,
    description: LocalizedText,
    safety: SafetyLevel,
    presets: &'static [PresetId],
    packages: &'static [AppxPackageSpec],
}

impl Tweak for AppxRemovalTweak {
    fn id(&self) -> &'static str {
        self.id
    }

    fn title(&self) -> LocalizedText {
        self.title
    }

    fn description(&self) -> LocalizedText {
        self.description
    }

    fn category(&self) -> TweakCategory {
        TweakCategory::Cleanup
    }

    fn safety(&self) -> SafetyLevel {
        self.safety
    }

    fn presets(&self) -> &'static [PresetId] {
        self.presets
    }

    fn is_applied(&self) -> Result<bool> {
        Ok(!are_any_appx_installed(self.packages)?)
    }

    fn apply(&self) -> Result<()> {
        remove_appx_packages(self.packages)?;
        Ok(())
    }

    fn revert(&self) -> Result<()> {
        restore_appx_packages(self.packages)?;
        Ok(())
    }
}

// ============================================================================
// Declarative Rule Arrays
// ============================================================================

static TELEMETRY_REG_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
        "AllowTelemetry",
        0,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
        "DoNotShowFeedbackNotifications",
        1,
    ),
];
static TELEMETRY_SVC_RULES: &[ServiceRule] = &[
    ServiceRule::disable("DiagTrack", ServiceStartMode::Auto),
    ServiceRule::disable("dmwappushservice", ServiceStartMode::Demand),
];

static ADVERTISING_ID_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
        "Enabled",
        0,
        1,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
        "DisabledByGroupPolicy",
        1,
    ),
];

static BING_SEARCH_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hkcu,
        r"Software\Policies\Microsoft\Windows\Explorer",
        "DisableSearchBoxSuggestions",
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Search",
        "BingSearchEnabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Search",
        "CortanaConsent",
        0,
        1,
    ),
];

static TIPS_ADS_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-338389Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-338393Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-353694Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-353696Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SubscribedContent-338388Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SystemPaneSuggestionsEnabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "SoftLandingEnabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
        "RotatingLockScreenOverlayEnabled",
        0,
        1,
    ),
];

static ACTIVITY_HISTORY_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\System",
        "EnableActivityFeed",
        0,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\System",
        "PublishUserActivities",
        0,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\System",
        "UploadUserActivities",
        0,
    ),
];

static TAILORED_EXPERIENCE_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Privacy",
        "TailoredExperiencesWithDiagnosticDataEnabled",
        0,
        1,
    ),
    RegRule::policy_dword(
        RegHive::Hkcu,
        r"Software\Policies\Microsoft\Windows\CloudContent",
        "DisableTailoredExperiencesWithDiagnosticData",
        1,
    ),
];

static WER_RULES: &[RegRule] = &[RegRule::policy_dword(
    RegHive::Hklm,
    r"SOFTWARE\Policies\Microsoft\Windows\Windows Error Reporting",
    "Disabled",
    1,
)];
static WER_SVC_RULES: &[ServiceRule] = &[ServiceRule::disable("WerSvc", ServiceStartMode::Demand)];

static GAMEDVR_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"System\GameConfigStore",
        "GameDVR_Enabled",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
        0,
        1,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
        "AllowGameDVR",
        0,
    ),
];

static BACKGROUND_APPS_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
        1,
        0,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
        "LetAppsRunInBackground",
        2,
    ),
];

static VISUAL_EFFECTS_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
        "VisualFXSetting",
        2,
        0,
    ),
    RegRule::set_sz(
        RegHive::Hkcu,
        r"Control Panel\Desktop\WindowMetrics",
        "MinAnimate",
        "0",
        "1",
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        0,
        1,
    ),
];

static DELIVERY_OPT_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
        "DODownloadMode",
        0,
    ),
    RegRule::set_dword(
        RegHive::Hklm,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Config",
        "DODownloadMode",
        0,
        1,
    ),
];

static SYSMAIN_SVC_RULES: &[ServiceRule] =
    &[ServiceRule::disable("SysMain", ServiceStartMode::Auto)];

static CLASSIC_CONTEXT_MENU_RULES: &[RegRule] = &[RegRule {
    hive: RegHive::Hkcu,
    path: r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
    name: "",
    apply_op: RegOp::Set(crate::tweaks::registry::RegData::Sz("")),
    revert_op: RegOp::DeleteKeyTree,
}];

static FILE_EXTENSIONS_RULES: &[RegRule] = &[RegRule::set_dword(
    RegHive::Hkcu,
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
    "HideFileExt",
    0,
    1,
)];

static HIDDEN_FILES_RULES: &[RegRule] = &[RegRule::set_dword(
    RegHive::Hkcu,
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
    "Hidden",
    1,
    2,
)];

static STICKY_KEYS_RULES: &[RegRule] = &[
    RegRule::set_sz(
        RegHive::Hkcu,
        r"Control Panel\Accessibility\StickyKeys",
        "Flags",
        "506",
        "510",
    ),
    RegRule::set_sz(
        RegHive::Hkcu,
        r"Control Panel\Accessibility\Keyboard Response",
        "Flags",
        "122",
        "126",
    ),
    RegRule::set_sz(
        RegHive::Hkcu,
        r"Control Panel\Accessibility\ToggleKeys",
        "Flags",
        "58",
        "62",
    ),
];

static WIN11_WIDGETS_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "TaskbarDa",
        0,
        1,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Dsh",
        "AllowNewsAndInterests",
        0,
    ),
];

static WIN10_NEWS_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\Windows Feeds",
        "EnableFeeds",
        0,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Feeds",
        "ShellFeedsTaskbarViewMode",
        2,
        0,
    ),
];

static WIN11_COPILOT_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hkcu,
        r"Software\Policies\Microsoft\Windows\WindowsCopilot",
        "TurnOffWindowsCopilot",
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "ShowCopilotButton",
        0,
        1,
    ),
];

static WIN11_END_TASK_RULES: &[RegRule] = &[RegRule::set_dword(
    RegHive::Hkcu,
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings",
    "TaskbarEndTask",
    1,
    0,
)];

static DARK_MODE_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
        0,
        1,
    ),
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "SystemUsesLightTheme",
        0,
        1,
    ),
];

static EDGE_BOOST_RULES: &[RegRule] = &[
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Edge",
        "StartupBoostEnabled",
        0,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Edge",
        "BackgroundModeEnabled",
        0,
    ),
];

static TEAMS_CHAT_WIN11_RULES: &[RegRule] = &[
    RegRule::set_dword(
        RegHive::Hkcu,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "TaskbarMn",
        0,
        1,
    ),
    RegRule::policy_dword(
        RegHive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\Windows Chat",
        "ChatIcon",
        3,
    ),
];

static BLOAT_BING_PACKAGES: &[AppxPackageSpec] = &[
    AppxPackageSpec {
        name_pattern: "Microsoft.BingNews",
        msstore_winget_id: Some("9WZDNCRFHVFW"),
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.BingWeather",
        msstore_winget_id: Some("9WZDNCRFJ3Q2"),
    },
    AppxPackageSpec {
        name_pattern: "Clipchamp.Clipchamp",
        msstore_winget_id: Some("9P1J8S7CCWWT"),
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.MicrosoftSolitaireCollection",
        msstore_winget_id: Some("9WZDNCRFHWD2"),
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.Getstarted",
        msstore_winget_id: None,
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.WindowsFeedbackHub",
        msstore_winget_id: Some("9NBLGGH4R32N"),
    },
];

static XBOX_OPTIONAL_PACKAGES: &[AppxPackageSpec] = &[
    AppxPackageSpec {
        name_pattern: "Microsoft.XboxGamingOverlay",
        msstore_winget_id: Some("9NZKPSTSNW4P"),
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.XboxApp",
        msstore_winget_id: None,
    },
    AppxPackageSpec {
        name_pattern: "Microsoft.GamingApp",
        msstore_winget_id: Some("9MV0B5HZVK9Z"),
    },
];

/// Builds the complete catalog of verified, non-placebo, strictly reversible tweaks.
pub fn build_tweak_catalog() -> Vec<Box<dyn Tweak>> {
    vec![
        // ---------------- ПРИВАТНОСТЬ (PRIVACY) ----------------
        Box::new(DeclarativeTweak {
            id: "disable_telemetry",
            title: LocalizedText::new(
                "Отключить телеметрию и сбор данных",
                "Disable Windows Telemetry",
            ),
            description: LocalizedText::new(
                "Запрещает Windows отправлять фоновую статистику использования и отключает службу сбора диагностики.",
                "Stops Windows from sending background diagnostic telemetry and disables its collector service.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: TELEMETRY_REG_RULES,
            service_rules: TELEMETRY_SVC_RULES,
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_advertising_id",
            title: LocalizedText::new(
                "Отключить рекламный идентификатор",
                "Disable Advertising ID",
            ),
            description: LocalizedText::new(
                "Не даёт приложениям отслеживать ваши интересы для показа персональной рекламы.",
                "Prevents apps from using a system advertising ID to track your interests.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: ADVERTISING_ID_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_bing_start_search",
            title: LocalizedText::new(
                "Убрать поиск Bing из меню «Пуск»",
                "Disable Bing Web Search in Start",
            ),
            description: LocalizedText::new(
                "Поиск в «Пуск» будет искать только ваши файлы и программы без подгрузки рекламы из интернета.",
                "Makes Start Menu search look only through local files and apps without Bing web clutter.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: BING_SEARCH_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: true,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_windows_tips_ads",
            title: LocalizedText::new(
                "Убрать советы и рекламу в системе",
                "Disable Windows Tips & Suggestions",
            ),
            description: LocalizedText::new(
                "Выключает всплывающие советы, рекламные плитки в «Пуск» и подсказки на экране блокировки.",
                "Turns off Windows tips, Start menu app suggestions, and lock-screen promotional banners.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: TIPS_ADS_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_activity_history",
            title: LocalizedText::new(
                "Отключить журнал активности",
                "Disable Activity History Upload",
            ),
            description: LocalizedText::new(
                "Прекращает запись и отправку в облако истории открытых вами приложений и документов.",
                "Stops Windows from logging and syncing your app and document activity history.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: ACTIVITY_HISTORY_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_tailored_experiences",
            title: LocalizedText::new(
                "Отключить персонализированные предложения",
                "Disable Tailored Experiences",
            ),
            description: LocalizedText::new(
                "Запрещает использовать диагностические данные для подбора рекомендаций и рекламы Microsoft.",
                "Prevents Windows from using diagnostic data for personalized tips and ads.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: TAILORED_EXPERIENCE_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_wer_reporting",
            title: LocalizedText::new(
                "Отключить отчёты об ошибках (WER)",
                "Disable Windows Error Reporting",
            ),
            description: LocalizedText::new(
                "Убирает фоновую отправку дампов при сбоях программ и отключает службу WerSvc.",
                "Stops sending crash reports to Microsoft and disables the WerSvc background service.",
            ),
            category: TweakCategory::Privacy,
            safety: SafetyLevel::Advanced,
            presets: &[PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: WER_RULES,
            service_rules: WER_SVC_RULES,
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        // ---------------- СКОРОСТЬ (PERFORMANCE) ----------------
        Box::new(PowerPlanTweak),
        Box::new(DeclarativeTweak {
            id: "disable_gamedvr",
            title: LocalizedText::new(
                "Отключить фоновую запись игр (GameDVR)",
                "Disable GameDVR Background Recording",
            ),
            description: LocalizedText::new(
                "Выключает скрытую запись экрана в играх, освобождая ресурсы видеокарты и уменьшая задержку ввода.",
                "Disables background screen capture in games to save GPU overhead and lower input lag.",
            ),
            category: TweakCategory::Performance,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: GAMEDVR_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_background_apps",
            title: LocalizedText::new(
                "Запретить фоновую работу Store-приложений",
                "Disable Background UWP Apps",
            ),
            description: LocalizedText::new(
                "Встроенные приложения не будут висеть в памяти и расходовать процессор, когда вы их закрыли.",
                "Prevents Microsoft Store apps from running in the background when closed.",
            ),
            category: TweakCategory::Performance,
            safety: SafetyLevel::Advanced,
            presets: &[PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: BACKGROUND_APPS_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(HibernationTweak),
        Box::new(DeclarativeTweak {
            id: "optimize_visual_effects",
            title: LocalizedText::new(
                "Упростить анимации и прозрачность",
                "Optimize Visual Effects & Animations",
            ),
            description: LocalizedText::new(
                "Отключает лишние плавные анимации окон и прозрачность, делая интерфейс отзывчивее на слабом ПК.",
                "Reduces heavy window animations and transparency for snappier UI on low-spec PCs.",
            ),
            category: TweakCategory::Performance,
            safety: SafetyLevel::Advanced,
            presets: &[PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: VISUAL_EFFECTS_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_delivery_optimization",
            title: LocalizedText::new(
                "Запретить P2P-раздачу обновлений Windows",
                "Disable Windows Update P2P Sharing",
            ),
            description: LocalizedText::new(
                "Не даёт системе тратить ваш интернет-канал на раздачу обновлений другим компьютерам в сети.",
                "Prevents Windows Update from uploading update files to other PCs over the internet.",
            ),
            category: TweakCategory::Performance,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: DELIVERY_OPT_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_sysmain_superfetch",
            title: LocalizedText::new(
                "Отключить службу SysMain (Superfetch)",
                "Disable SysMain (Superfetch) Service",
            ),
            description: LocalizedText::new(
                "Убирает фоновое предзагрузочное кэширование диска, снижая нагрузку на старых HDD и малой ОЗУ.",
                "Stops aggressive background disk preloading to reduce disk usage on older HDDs or low RAM.",
            ),
            category: TweakCategory::Performance,
            safety: SafetyLevel::Advanced,
            presets: &[PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: &[],
            service_rules: SYSMAIN_SVC_RULES,
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        // ---------------- УДОБСТВО (USABILITY) ----------------
        Box::new(DeclarativeTweak {
            id: "classic_context_menu_win11",
            title: LocalizedText::new(
                "Классическое меню правого клика (Win 11)",
                "Classic Full Right-Click Menu (Win 11)",
            ),
            description: LocalizedText::new(
                "Сразу открывает полное меню при правом клике мышкой без лишнего нажатия «Показать дополнительные параметры».",
                "Restores the full classic context menu directly without the extra 'Show more options' step.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort],
            constraint: BuildConstraint::Windows11Only,
            reg_rules: CLASSIC_CONTEXT_MENU_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: true,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "show_file_extensions",
            title: LocalizedText::new(
                "Показывать расширения файлов (.exe, .txt)",
                "Always Show File Extensions",
            ),
            description: LocalizedText::new(
                "Отображает настоящие форматы файлов в Проводнике, чтобы сразу отличать документ от программы.",
                "Shows real file extensions in Explorer so you can easily tell documents apart from executables.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: FILE_EXTENSIONS_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "show_hidden_files",
            title: LocalizedText::new(
                "Показывать скрытые файлы и папки",
                "Show Hidden Files and Folders",
            ),
            description: LocalizedText::new(
                "Делает видимыми скрытые системные папки вроде AppData в Проводнике.",
                "Reveals hidden user and system folders such as AppData in File Explorer.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Advanced,
            presets: &[],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: HIDDEN_FILES_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_sticky_keys",
            title: LocalizedText::new(
                "Отключить «Залипание клавиш»",
                "Disable Sticky Keys Popup",
            ),
            description: LocalizedText::new(
                "Убирает надоедливое окно при 5 нажатиях Shift подряд — особенно полезно в играх.",
                "Prevents the annoying Sticky Keys dialog when pressing Shift five times in games.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: STICKY_KEYS_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_win11_widgets",
            title: LocalizedText::new(
                "Скрыть панель виджетов и новостей (Win 11)",
                "Hide Widgets Panel on Taskbar (Win 11)",
            ),
            description: LocalizedText::new(
                "Убирает кнопку «Виджеты» с панели задач, чтобы не подгружала ленту новостей в фоне.",
                "Removes the Widgets button from the Windows 11 taskbar and stops its background news feed.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::LowEndPc],
            constraint: BuildConstraint::Windows11Only,
            reg_rules: WIN11_WIDGETS_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_news_and_interests_win10",
            title: LocalizedText::new(
                "Скрыть «Новости и интересы» (Win 10)",
                "Hide News & Interests Widget (Win 10)",
            ),
            description: LocalizedText::new(
                "Убирает погоду и новостной виджет с панели задач Windows 10.",
                "Removes the News and Interests weather/news widget from the Windows 10 taskbar.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::LowEndPc],
            constraint: BuildConstraint::Windows10Only,
            reg_rules: WIN10_NEWS_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_copilot_win11",
            title: LocalizedText::new(
                "Скрыть встроенный Copilot (Win 11)",
                "Disable Built-in Copilot Button (Win 11)",
            ),
            description: LocalizedText::new(
                "Убирает кнопку Copilot с панели задач и отключает политику его автозапуска.",
                "Hides the Copilot taskbar icon and disables its automatic policy integration.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort],
            constraint: BuildConstraint::Range {
                min_build: 22621,
                max_build: None,
            },
            reg_rules: WIN11_COPILOT_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "enable_end_task_win11",
            title: LocalizedText::new(
                "Кнопка «Завершить задачу» на панели задач",
                "Enable 'End Task' on Taskbar Right-Click",
            ),
            description: LocalizedText::new(
                "Позволяет мгновенно закрывать зависшие программы правым кликом по иконке на панели задач без Диспетчера задач.",
                "Adds an 'End task' option to taskbar right-click menus for closing frozen apps quickly.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort],
            constraint: BuildConstraint::Range {
                min_build: 22631,
                max_build: None,
            },
            reg_rules: WIN11_END_TASK_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "dark_mode_windows",
            title: LocalizedText::new(
                "Включить тёмную тему Windows",
                "Enable Windows Dark Mode",
            ),
            description: LocalizedText::new(
                "Переключает систему и встроенные приложения на комфортную для глаз тёмную тему.",
                "Switches Windows shell and built-in apps to the eye-friendly dark theme.",
            ),
            category: TweakCategory::Usability,
            safety: SafetyLevel::Safe,
            presets: &[],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: DARK_MODE_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        // ---------------- ОЧИСТКА МУСОРА (CLEANUP) ----------------
        Box::new(DeclarativeTweak {
            id: "disable_edge_background_boost",
            title: LocalizedText::new(
                "Запретить фоновый запуск Microsoft Edge",
                "Disable Microsoft Edge Background Boost",
            ),
            description: LocalizedText::new(
                "Отключает скрытый фоновый процесс Edge, который продолжает есть память после закрытия браузера.",
                "Stops Microsoft Edge from keeping background processes alive after you close the browser.",
            ),
            category: TweakCategory::Cleanup,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::GamingMode, PresetId::LowEndPc],
            constraint: BuildConstraint::AllModernWindows,
            reg_rules: EDGE_BOOST_RULES,
            service_rules: &[],
            notify_shell: false,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(DeclarativeTweak {
            id: "disable_teams_chat_win11",
            title: LocalizedText::new(
                "Убрать встроенный Чат / Teams с панели (Win 11)",
                "Hide Built-in Chat / Teams Icon (Win 11)",
            ),
            description: LocalizedText::new(
                "Скрывает иконку встроенного Чата на панели задач Windows 11.",
                "Removes the built-in Chat icon from the Windows 11 taskbar.",
            ),
            category: TweakCategory::Cleanup,
            safety: SafetyLevel::Safe,
            presets: &[PresetId::BasicComfort, PresetId::LowEndPc],
            constraint: BuildConstraint::Windows11Only,
            reg_rules: TEAMS_CHAT_WIN11_RULES,
            service_rules: &[],
            notify_shell: true,
            needs_explorer_restart: false,
            needs_reboot: false,
        }),
        Box::new(OneDriveAutostartTweak),
        Box::new(AppxRemovalTweak {
            id: "remove_bloat_bing_apps",
            title: LocalizedText::new(
                "Удалить рекламный мусор (Новости, Погода, Clipchamp, Пасьянс)",
                "Remove Built-in Bloat Apps (News, Weather, Clipchamp, Solitaire)",
            ),
            description: LocalizedText::new(
                "Безопасно удаляет ненужные встроенные приложения, НЕ трогая Microsoft Store и Xbox Game Bar.",
                "Safely removes preinstalled clutter apps while keeping Microsoft Store and Xbox Game Bar intact.",
            ),
            safety: SafetyLevel::Advanced,
            presets: &[PresetId::BasicComfort, PresetId::LowEndPc],
            packages: BLOAT_BING_PACKAGES,
        }),
        Box::new(AppxRemovalTweak {
            id: "remove_xbox_overlays_optional",
            title: LocalizedText::new(
                "Удалить Xbox App и Game Bar (если не нужны)",
                "Remove Xbox App & Game Bar (Optional)",
            ),
            description: LocalizedText::new(
                "Удаляет игровые оверлеи и сервисы Xbox, оставляя Microsoft Store рабочим. Не включайте, если используете Xbox Game Pass.",
                "Removes Xbox overlays and apps while preserving Microsoft Store. Skip if you use Xbox Game Pass.",
            ),
            safety: SafetyLevel::Advanced,
            presets: &[],
            packages: XBOX_OPTIONAL_PACKAGES,
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::WindowsVersion;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_unique_ids_and_valid_localized_copy() {
        let tweaks = build_tweak_catalog();
        assert!(tweaks.len() >= 20);

        let mut seen = HashSet::new();
        for tweak in &tweaks {
            assert!(
                seen.insert(tweak.id()),
                "Duplicate tweak id detected: {}",
                tweak.id()
            );
            assert!(!tweak.title().ru.trim().is_empty());
            assert!(!tweak.title().en.trim().is_empty());
            assert!(!tweak.description().ru.trim().is_empty());
            assert!(!tweak.description().en.trim().is_empty());
        }
    }

    #[test]
    fn catalog_respects_win10_win11_and_legacy_os_boundaries() {
        let tweaks = build_tweak_catalog();
        let win7 = WindowsVersion::from_parts(6, 1, 7601, 0, "", "Ultimate");
        let win10 = WindowsVersion::from_parts(10, 0, 19045, 0, "22H2", "Pro");
        let win11 = WindowsVersion::from_parts(10, 0, 22631, 0, "23H2", "Pro");

        for tweak in &tweaks {
            assert!(
                !tweak.is_supported(win7.build),
                "Win7 must softly disable modern tweak {}",
                tweak.id()
            );
        }

        let by_id = |id: &str| -> &dyn Tweak {
            tweaks
                .iter()
                .find(|t| t.id() == id)
                .expect("expected tweak in catalog")
                .as_ref()
        };

        assert!(!by_id("classic_context_menu_win11").is_supported(win10.build));
        assert!(by_id("classic_context_menu_win11").is_supported(win11.build));

        assert!(by_id("disable_news_and_interests_win10").is_supported(win10.build));
        assert!(!by_id("disable_news_and_interests_win10").is_supported(win11.build));

        assert!(!by_id("enable_end_task_win11").is_supported(22000));
        assert!(by_id("enable_end_task_win11").is_supported(22631));
    }

    #[test]
    fn basic_comfort_preset_excludes_risky_or_optional_xbox_removal() {
        let tweaks = build_tweak_catalog();
        let xbox = tweaks
            .iter()
            .find(|t| t.id() == "remove_xbox_overlays_optional")
            .unwrap();
        assert!(xbox.presets().is_empty());

        let hibernate = tweaks
            .iter()
            .find(|t| t.id() == "disable_hibernation")
            .unwrap();
        assert!(!hibernate.presets().contains(&PresetId::BasicComfort));
    }

    #[test]
    fn extracts_power_scheme_guids_from_localized_output() {
        let ru = "GUID схемы питания: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (Высокая производительность)";
        assert_eq!(
            extract_guid(ru).as_deref(),
            Some("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c")
        );

        let en = "Power Scheme GUID: 381B4222-F694-41F0-9685-FF5BB260DF2E  (Balanced)";
        assert_eq!(
            extract_guid(en).as_deref(),
            Some("381b4222-f694-41f0-9685-ff5bb260df2e")
        );
    }
}
