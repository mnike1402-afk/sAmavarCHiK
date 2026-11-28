use crate::core::LocalizedText;
use serde::{Deserialize, Serialize};

/// Friendly software categories shown in the Apps tab (expanded 50-app curated catalog).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppCategory {
    Browsers,
    FilesAndCleanup,
    MediaAndGraphics,
    GamingAndHardware,
    SystemRuntimes,
    OfficeAndUtilities,
    DevAndStudy,
}

impl AppCategory {
    pub const ALL: [Self; 7] = [
        Self::Browsers,
        Self::FilesAndCleanup,
        Self::MediaAndGraphics,
        Self::GamingAndHardware,
        Self::SystemRuntimes,
        Self::OfficeAndUtilities,
        Self::DevAndStudy,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Browsers => "browsers",
            Self::FilesAndCleanup => "files_cleanup",
            Self::MediaAndGraphics => "media_graphics",
            Self::GamingAndHardware => "gaming_hardware",
            Self::SystemRuntimes => "system_runtimes",
            Self::OfficeAndUtilities => "office_utilities",
            Self::DevAndStudy => "dev_study",
        }
    }

    pub const fn label(self) -> LocalizedText {
        match self {
            Self::Browsers => LocalizedText::new("Браузеры", "Browsers"),
            Self::FilesAndCleanup => LocalizedText::new("Файлы и очистка", "Files & Cleanup"),
            Self::MediaAndGraphics => LocalizedText::new("Медиа и графика", "Media & Graphics"),
            Self::GamingAndHardware => LocalizedText::new("Игры и железо", "Gaming & Hardware"),
            Self::SystemRuntimes => LocalizedText::new("Системные рантаймы", "System Runtimes"),
            Self::OfficeAndUtilities => {
                LocalizedText::new("Офис и удобства Windows", "Office & Windows Utilities")
            }
            Self::DevAndStudy => LocalizedText::new("Разработка и учёба", "Dev & Study"),
        }
    }
}

/// 1-click quick-selection software bundles for fresh Windows installations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppBundle {
    FreshPc,
    Gaming,
    StudyAndOffice,
}

impl AppBundle {
    pub const ALL: [Self; 3] = [Self::FreshPc, Self::Gaming, Self::StudyAndOffice];

    pub const fn id(self) -> &'static str {
        match self {
            Self::FreshPc => "fresh_pc",
            Self::Gaming => "gaming",
            Self::StudyAndOffice => "study_office",
        }
    }

    pub const fn label(self) -> LocalizedText {
        match self {
            Self::FreshPc => LocalizedText::new("База для нового ПК", "Fresh PC Essentials"),
            Self::Gaming => LocalizedText::new("Игровой набор", "Gaming Pack"),
            Self::StudyAndOffice => LocalizedText::new("Учёба и офис", "Study & Office"),
        }
    }
}

/// Curated application entry installable via Winget in 1 click.
#[derive(Debug, Clone)]
pub struct AppEntry {
    pub winget_id: &'static str,
    pub name: &'static str,
    pub description: LocalizedText,
    pub category: AppCategory,
    /// Optional fallback display names / ARP fragments if installed outside Winget.
    pub match_aliases: &'static [&'static str],
    pub recommended_for_fresh_pc: bool,
    pub bundles: &'static [AppBundle],
}

impl AppEntry {
    pub fn in_bundle(&self, bundle: AppBundle) -> bool {
        self.bundles.contains(&bundle)
    }
}

const FRESH: &[AppBundle] = &[AppBundle::FreshPc];
const FRESH_OFFICE: &[AppBundle] = &[AppBundle::FreshPc, AppBundle::StudyAndOffice];
const FRESH_GAME: &[AppBundle] = &[AppBundle::FreshPc, AppBundle::Gaming];
const FRESH_ALL: &[AppBundle] = &[AppBundle::FreshPc, AppBundle::Gaming, AppBundle::StudyAndOffice];
const GAMING_ONLY: &[AppBundle] = &[AppBundle::Gaming];
const OFFICE_ONLY: &[AppBundle] = &[AppBundle::StudyAndOffice];
const NONE: &[AppBundle] = &[];

/// Returns the curated catalog of 50 Winget-verified essential Windows programs.
pub fn build_app_catalog() -> Vec<AppEntry> {
    vec![
        // ---------------- 1. БРАУЗЕРЫ (6) ----------------
        AppEntry {
            winget_id: "Google.Chrome",
            name: "Google Chrome",
            description: LocalizedText::new(
                "Быстрый популярный браузер с синхронизацией аккаунта Google.",
                "Fast popular web browser with Google account sync.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["google chrome"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Mozilla.Firefox",
            name: "Mozilla Firefox",
            description: LocalizedText::new(
                "Независимый быстрый браузер с акцентом на приватность и открытый код.",
                "Fast independent open-source browser focused on privacy.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["mozilla firefox"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Brave.Brave",
            name: "Brave Browser",
            description: LocalizedText::new(
                "Браузер на базе Chromium со встроенным блокировщиком рекламы и трекеров.",
                "Chromium browser with built-in ad and tracker blocking.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["brave"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Yandex.Browser",
            name: "Яндекс Браузер",
            description: LocalizedText::new(
                "Браузер с нейропереводом видео, защитой Protect и сервисами Яндекса.",
                "Browser with neural video translation and Yandex ecosystem sync.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["yandex browser", "яндекс браузер"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Vivaldi.Vivaldi",
            name: "Vivaldi",
            description: LocalizedText::new(
                "Гибко настраиваемый браузер с вертикальными вкладками и заметками.",
                "Highly customizable browser with vertical tabs and built-in tools.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["vivaldi"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Zen-Team.Zen-Browser",
            name: "Zen Browser",
            description: LocalizedText::new(
                "Современный лёгкий браузер на движке Firefox с компактной боковой панелью.",
                "Modern Firefox-based browser focused on calm productivity and privacy.",
            ),
            category: AppCategory::Browsers,
            match_aliases: &["zen browser"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        // ---------------- 2. ФАЙЛЫ И ОЧИСТКА (6) ----------------
        AppEntry {
            winget_id: "7zip.7zip",
            name: "7-Zip",
            description: LocalizedText::new(
                "Лёгкий и бесплатный архиватор без рекламы (поддерживает .zip, .rar, .7z).",
                "Lightweight ad-free archiver supporting .zip, .rar, and .7z.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["7-zip"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_ALL,
        },
        AppEntry {
            winget_id: "RARLab.WinRAR",
            name: "WinRAR",
            description: LocalizedText::new(
                "Классический архиватор для работы с архивами RAR и ZIP.",
                "Classic archiver with full RAR and ZIP support.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["winrar"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "voidtools.Everything",
            name: "Everything",
            description: LocalizedText::new(
                "Мгновенный поиск любых файлов и папок на дисках ПК за доли секунды.",
                "Instant filename search across all NTFS drives in milliseconds.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["everything"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_OFFICE,
        },
        AppEntry {
            winget_id: "AntibodySoftware.WizTree",
            name: "WizTree",
            description: LocalizedText::new(
                "Сверхбыстрый анализатор места на диске — за секунду покажет, что заняло память.",
                "Ultra-fast disk space analyzer showing large files and folders instantly.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["wiztree"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Klocman.BulkCrapUninstaller",
            name: "Bulk Crap Uninstaller",
            description: LocalizedText::new(
                "Пакетное удаление программ без мусора, хвостов в реестре и скрытых папок.",
                "Open-source bulk uninstaller that cleans leftover files and registry entries.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["bulk crap uninstaller", "bcuninstaller"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "CodeSector.TeraCopy",
            name: "TeraCopy",
            description: LocalizedText::new(
                "Надёжное копирование и перенос больших файлов с проверкой контрольных сумм и паузой.",
                "Fast file copy utility with pause/resume and checksum verification.",
            ),
            category: AppCategory::FilesAndCleanup,
            match_aliases: &["teracopy"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        // ---------------- 3. МЕДИА И ГРАФИКА (10) ----------------
        AppEntry {
            winget_id: "VideoLAN.VLC",
            name: "VLC Media Player",
            description: LocalizedText::new(
                "Всеядный видео- и аудиоплеер, открывающий любые форматы без сторонних кодеков.",
                "Universal media player that plays virtually any video or audio format.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["vlc media player"],
            recommended_for_fresh_pc: true,
            bundles: FRESH,
        },
        AppEntry {
            winget_id: "Daum.PotPlayer",
            name: "PotPlayer",
            description: LocalizedText::new(
                "Плавный плеер с аппаратным ускорением, HDR и богатыми настройками субтитров.",
                "Feature-rich hardware-accelerated video player with HDR and subtitle tools.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["potplayer"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "shinchiro.mpv",
            name: "mpv",
            description: LocalizedText::new(
                "Минималистичный и сверхбыстрый видеоплеер без лишнего интерфейса.",
                "Minimalist, ultra-lightweight high-quality media player.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["mpv"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "ShareX.ShareX",
            name: "ShareX",
            description: LocalizedText::new(
                "Удобный инструмент с открытым кодом для скриншотов, записи экрана и аннотаций.",
                "Open-source tool for screenshots, screen recording, and quick annotations.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["sharex"],
            recommended_for_fresh_pc: true,
            bundles: FRESH,
        },
        AppEntry {
            winget_id: "dotPDN.PaintDotNet",
            name: "Paint.NET",
            description: LocalizedText::new(
                "Простой и шустрый графический редактор со слоями для быстрой обработки фото.",
                "Fast and intuitive image editor with layer support.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["paint.net"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "GIMP.GIMP.3",
            name: "GIMP 3",
            description: LocalizedText::new(
                "Мощный бесплатный редактор растровой графики и альтернатива Photoshop.",
                "Full-featured free open-source image manipulation and photo editor.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["gimp"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Audacity.Audacity",
            name: "Audacity",
            description: LocalizedText::new(
                "Бесплатный аудиоредактор для записи микрофона, нарезки и очистки шума.",
                "Free open-source multi-track audio recorder and editor.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["audacity"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "OBSProject.OBSStudio",
            name: "OBS Studio",
            description: LocalizedText::new(
                "Бесплатный стандарт для записи видео с экрана и стриминга без водяных знаков.",
                "Free industry-standard software for screen recording and streaming.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["obs studio"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "qBittorrent.qBittorrent",
            name: "qBittorrent",
            description: LocalizedText::new(
                "Чистый торрент-клиент с открытым исходным кодом и без рекламы.",
                "Clean, lightweight open-source BitTorrent client with zero ads.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["qbittorrent"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "IrfanSkiljan.IrfanView",
            name: "IrfanView",
            description: LocalizedText::new(
                "Мгновенный просмотрщик изображений и конвертер фото с минимальным весом.",
                "Blazing-fast lightweight image viewer and batch converter.",
            ),
            category: AppCategory::MediaAndGraphics,
            match_aliases: &["irfanview"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        // ---------------- 4. ИГРЫ И ЖЕЛЕЗО (9) ----------------
        AppEntry {
            winget_id: "Valve.Steam",
            name: "Steam",
            description: LocalizedText::new(
                "Главная игровая платформа для загрузки, обновления и запуска игр.",
                "Leading PC gaming storefront and game launcher.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["steam"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "EpicGames.EpicGamesLauncher",
            name: "Epic Games Launcher",
            description: LocalizedText::new(
                "Лаунчер Epic Games с еженедельными раздачами игр и Unreal Engine.",
                "Epic Games storefront launcher with weekly free games.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["epic games launcher"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Playnite.Playnite",
            name: "Playnite",
            description: LocalizedText::new(
                "Единая библиотека для всех ваших игр (Steam, Epic, GOG и локальных ярлыков).",
                "Unified open-source game library manager across all PC storefronts.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["playnite"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Discord.Discord",
            name: "Discord",
            description: LocalizedText::new(
                "Голосовой и текстовый чат с экраном для игр, друзей и сообществ.",
                "Voice, screen-share, and text chat for gaming and communities.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["discord"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "REALiX.HWiNFO",
            name: "HWiNFO",
            description: LocalizedText::new(
                "Точный мониторинг температур, напряжений, частот процессора и видеокарты.",
                "Comprehensive hardware analysis, sensor monitoring, and temperature diagnostics.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["hwinfo"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "CPUID.CPU-Z",
            name: "CPU-Z",
            description: LocalizedText::new(
                "Быстрая информация о процессоре, материнской плате и таймингах памяти.",
                "Detailed system profiler for CPU, motherboard, and RAM specifications.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["cpuid cpu-z", "cpu-z"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "TechPowerUp.GPU-Z",
            name: "GPU-Z",
            description: LocalizedText::new(
                "Лёгкая утилита диагностики видеокарты, видеопамяти и загрузки GPU.",
                "Lightweight diagnostic tool displaying GPU specs and live sensors.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["techpowerup gpu-z", "gpu-z"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "CrystalDewWorld.CrystalDiskInfo",
            name: "CrystalDiskInfo",
            description: LocalizedText::new(
                "Проверка здоровья, ресурса износа и температуры SSD / HDD дисков (S.M.A.R.T.).",
                "S.M.A.R.T. health, wear level, and temperature monitor for SSD/HDD drives.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["crystaldiskinfo"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "Guru3D.Afterburner",
            name: "MSI Afterburner",
            description: LocalizedText::new(
                "Оверлей FPS/температур в играх (RTSS), управление кулерами и андервольтинг GPU.",
                "Popular GPU monitoring, fan curve, and in-game FPS overlay suite.",
            ),
            category: AppCategory::GamingAndHardware,
            match_aliases: &["msi afterburner"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        // ---------------- 5. СИСТЕМНЫЕ РАНТАЙМЫ (5) ----------------
        AppEntry {
            winget_id: "Microsoft.VCRedist.2015+.x64",
            name: "Visual C++ 2015–2022 (x64)",
            description: LocalizedText::new(
                "Обязательная библиотека для запуска большинства современных игр и программ (64-бит).",
                "Essential runtime library required by most modern 64-bit games and apps.",
            ),
            category: AppCategory::SystemRuntimes,
            match_aliases: &[
                "microsoft visual c++ 2015-2022 redistributable (x64)",
                "microsoft visual c++ v14 redistributable (x64)",
            ],
            recommended_for_fresh_pc: true,
            bundles: FRESH_GAME,
        },
        AppEntry {
            winget_id: "Microsoft.VCRedist.2015+.x86",
            name: "Visual C++ 2015–2022 (x86)",
            description: LocalizedText::new(
                "32-битная библиотека Visual C++ — нужна многим играм, плагинам и лаунчерам.",
                "32-bit Visual C++ runtime library needed by many games and launchers.",
            ),
            category: AppCategory::SystemRuntimes,
            match_aliases: &[
                "microsoft visual c++ 2015-2022 redistributable (x86)",
                "microsoft visual c++ 2015-2019 redistributable (x86)",
            ],
            recommended_for_fresh_pc: true,
            bundles: FRESH_GAME,
        },
        AppEntry {
            winget_id: "Microsoft.DotNet.DesktopRuntime.8",
            name: ".NET 8 Desktop Runtime",
            description: LocalizedText::new(
                "Современная среда выполнения .NET для настольных программ Windows.",
                "Modern .NET Desktop Runtime required by many Windows utilities.",
            ),
            category: AppCategory::SystemRuntimes,
            match_aliases: &["microsoft windows desktop runtime - 8"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_ALL,
        },
        AppEntry {
            winget_id: "Microsoft.DirectX",
            name: "DirectX End-User Runtime",
            description: LocalizedText::new(
                "Классические компоненты DirectX 9/10/11 для запуска игр без ошибок d3dx9.",
                "Legacy DirectX components preventing missing DLL errors in PC games.",
            ),
            category: AppCategory::SystemRuntimes,
            match_aliases: &["directx end-user runtime"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "EclipseAdoptium.Temurin.21.JRE",
            name: "Java Temurin 21 (JRE)",
            description: LocalizedText::new(
                "Безопасная открытая Java для программ, лаунчеров и модификаций игр (Minecraft и др.).",
                "Open-source Adoptium Java Runtime needed for Java apps and game mods.",
            ),
            category: AppCategory::SystemRuntimes,
            match_aliases: &["eclipse temurin jre"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        // ---------------- 6. ОФИС И УДОБСТВА WINDOWS (8) ----------------
        AppEntry {
            winget_id: "Microsoft.PowerToys",
            name: "Microsoft PowerToys",
            description: LocalizedText::new(
                "Официальный набор полезных утилит Microsoft: FancyZones, поиск по Alt+Space, пипетка и др.",
                "Official Microsoft utility suite: FancyZones, PowerRename, Command Palette, and more.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["powertoys"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_OFFICE,
        },
        AppEntry {
            winget_id: "ONLYOFFICE.DesktopEditors",
            name: "ONLYOFFICE Desktop",
            description: LocalizedText::new(
                "Современный бесплатный офисный пакет с идеальной совместимостью DOCX / XLSX / PPTX.",
                "Modern free office suite with high Microsoft DOCX/XLSX/PPTX compatibility.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["onlyoffice desktop editors"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "TheDocumentFoundation.LibreOffice",
            name: "LibreOffice",
            description: LocalizedText::new(
                "Классический мощный офисный пакет с открытым исходным кодом (текст, таблицы, презентации).",
                "Full-featured free open-source office suite for documents and spreadsheets.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["libreoffice"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "SumatraPDF.SumatraPDF",
            name: "SumatraPDF",
            description: LocalizedText::new(
                "Невесомая и молниеносная читалка PDF, EPUB, FB2 и DjVu без рекламы и нагрузок.",
                "Ultra-fast lightweight reader for PDF, EPUB, FB2, and DjVu files.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["sumatrapdf"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_OFFICE,
        },
        AppEntry {
            winget_id: "File-New-Project.EarTrumpet",
            name: "EarTrumpet",
            description: LocalizedText::new(
                "Удобный микшер громкости в трее для быстрого управления звуком каждой программы.",
                "Clean volume mixer in the Windows tray for per-app audio control.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["eartrumpet"],
            recommended_for_fresh_pc: false,
            bundles: GAMING_ONLY,
        },
        AppEntry {
            winget_id: "CharlesMilette.TranslucentTB",
            name: "TranslucentTB",
            description: LocalizedText::new(
                "Делает панель задач Windows 10/11 аккуратно прозрачной или размытой.",
                "Makes the Windows 10/11 taskbar sleekly translucent or blurred.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["translucenttb"],
            recommended_for_fresh_pc: false,
            bundles: NONE,
        },
        AppEntry {
            winget_id: "Notepad++.Notepad++",
            name: "Notepad++",
            description: LocalizedText::new(
                "Быстрый и удобный текстовый редактор с вкладками, заменами и подсветкой кода.",
                "Fast tabbed text and config editor with syntax highlighting.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["notepad++"],
            recommended_for_fresh_pc: true,
            bundles: FRESH_OFFICE,
        },
        AppEntry {
            winget_id: "Telegram.TelegramDesktop",
            name: "Telegram Desktop",
            description: LocalizedText::new(
                "Быстрый и лёгкий десктопный мессенджер с облачной синхронизацией файлов.",
                "Fast cloud-based desktop messenger.",
            ),
            category: AppCategory::OfficeAndUtilities,
            match_aliases: &["telegram desktop"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        // ---------------- 7. РАЗРАБОТКА И УЧЁБА (6) ----------------
        AppEntry {
            winget_id: "Microsoft.VisualStudioCode",
            name: "Visual Studio Code",
            description: LocalizedText::new(
                "Популярный редактор кода от Microsoft с расширениями, Git и терминалом.",
                "Extensible modern code editor by Microsoft with debugging and Git.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["microsoft visual studio code"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "Git.Git",
            name: "Git for Windows",
            description: LocalizedText::new(
                "Система контроля версий Git и утилита Git Bash для работы с репозиториями.",
                "Distributed version control system with Git Bash tools for Windows.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["git"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "Python.Python.3.13",
            name: "Python 3.13",
            description: LocalizedText::new(
                "Актуальный интерпретатор Python 3 для учёбы, скриптов и автоматизации.",
                "Latest Python 3 runtime for scripting, automation, and coursework.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["python 3.13"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "Microsoft.WindowsTerminal",
            name: "Windows Terminal",
            description: LocalizedText::new(
                "Современный быстрый терминал Windows с вкладками для PowerShell, CMD и WSL.",
                "Modern tabbed Windows terminal supporting PowerShell, CMD, and WSL.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["windows terminal"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "Obsidian.Obsidian",
            name: "Obsidian",
            description: LocalizedText::new(
                "Локальная база знаний и умные заметки в формате Markdown для учёбы и проектов.",
                "Private Markdown knowledge base and note-taking app for study and work.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["obsidian"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
        AppEntry {
            winget_id: "LocalSend.LocalSend",
            name: "LocalSend",
            description: LocalizedText::new(
                "Мгновенная передача файлов по Wi-Fi между ПК, Android и iPhone без интернета.",
                "Fast offline Wi-Fi file sharing across Windows, Android, and iOS.",
            ),
            category: AppCategory::DevAndStudy,
            match_aliases: &["localsend"],
            recommended_for_fresh_pc: false,
            bundles: OFFICE_ONLY,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn app_catalog_has_45_to_50_unique_apps_all_categories_and_bundles() {
        let apps = build_app_catalog();
        assert!(
            (45..=50).contains(&apps.len()),
            "Expected 45..=50 curated apps, got {}",
            apps.len()
        );

        let mut ids = HashSet::new();
        let mut categories = HashSet::new();
        for app in &apps {
            assert!(
                ids.insert(app.winget_id),
                "Duplicate winget_id: {}",
                app.winget_id
            );
            assert!(!app.name.trim().is_empty());
            categories.insert(app.category);
            assert!(!app.description.ru.trim().is_empty());
            assert!(!app.description.en.trim().is_empty());
        }
        assert_eq!(categories.len(), AppCategory::ALL.len());

        for bundle in AppBundle::ALL {
            let count = apps.iter().filter(|a| a.in_bundle(bundle)).count();
            assert!(
                count >= 5,
                "Bundle {bundle:?} should include at least 5 apps, got {count}"
            );
        }
    }
}
