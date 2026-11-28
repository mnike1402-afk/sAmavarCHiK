import type {
  AppBundleDto,
  AppCategoryDto,
  AppDto,
  PresetMetaDto,
  TweakDto,
} from "@/types";

export const MOCK_PRESET_META: PresetMetaDto[] = [
  {
    "id": "basic_comfort",
    "title": {
      "ru": "Базовый комфорт",
      "en": "Basic Comfort"
    },
    "description": {
      "ru": "Убирает рекламу, лишний мусор и телеметрию, ничего не ломает.",
      "en": "Removes ads, clutter, and telemetry without breaking anything."
    },
    "highlights": [
      {
        "ru": "Отключает рекламу, советы и телеметрию",
        "en": "Disables ads, tips, and telemetry"
      },
      {
        "ru": "Убирает навязчивые экраны настройки и виджеты",
        "en": "Removes post-update nagging and feed widgets"
      },
      {
        "ru": "Все привычные функции Windows работают как обычно",
        "en": "All core Windows features stay untouched"
      }
    ],
    "tweakIds": [
      "disable_telemetry",
      "disable_advertising_id",
      "disable_bing_start_search",
      "disable_windows_tips_ads",
      "disable_activity_history",
      "disable_tailored_experiences",
      "disable_delivery_optimization",
      "classic_context_menu_win11",
      "show_file_extensions",
      "disable_sticky_keys",
      "disable_win11_widgets",
      "disable_news_and_interests_win10",
      "disable_copilot_win11",
      "enable_end_task_win11",
      "disable_edge_background_boost",
      "disable_teams_chat_win11",
      "remove_bloat_bing_apps"
    ]
  },
  {
    "id": "gaming_mode",
    "title": {
      "ru": "Игровой режим",
      "en": "Gaming Mode"
    },
    "description": {
      "ru": "Максимальная отзывчивость, лучшая схема питания и отключение лишних оверлеев.",
      "en": "Maximum responsiveness, high-performance power plan, and fewer overlays."
    },
    "highlights": [
      {
        "ru": "Максимум FPS: отключает Xbox DVR и лишние оверлеи",
        "en": "Higher FPS: disables Xbox DVR & background overlays"
      },
      {
        "ru": "Включает схему питания высокой производительности",
        "en": "Activates high-performance power plan"
      },
      {
        "ru": "Убирает фоновый троттлинг сети и игр",
        "en": "Removes background gaming & network throttling"
      }
    ],
    "tweakIds": [
      "disable_telemetry",
      "disable_advertising_id",
      "disable_bing_start_search",
      "disable_wer_reporting",
      "power_plan_high_performance",
      "disable_gamedvr",
      "disable_background_apps",
      "disable_delivery_optimization",
      "show_file_extensions",
      "disable_sticky_keys",
      "disable_edge_background_boost"
    ]
  },
  {
    "id": "low_end_pc",
    "title": {
      "ru": "Для слабого ПК",
      "en": "Low-End PC"
    },
    "description": {
      "ru": "Облегчает анимации, отключает лишние фоновые задачи и чистит автозагрузку.",
      "en": "Simplifies visual effects, disables background clutter, and trims startup."
    },
    "highlights": [
      {
        "ru": "Отключает тяжёлые визуальные эффекты и прозрачность",
        "en": "Disables heavy animations and transparency"
      },
      {
        "ru": "Снижает нагрузку на диск и ОЗУ в фоне",
        "en": "Reduces background disk and memory usage"
      },
      {
        "ru": "Чистит лишние фоновые службы и автозапуск",
        "en": "Trims unnecessary background services and startup"
      }
    ],
    "tweakIds": [
      "disable_telemetry",
      "disable_advertising_id",
      "disable_bing_start_search",
      "disable_windows_tips_ads",
      "disable_wer_reporting",
      "disable_gamedvr",
      "disable_background_apps",
      "disable_hibernation",
      "optimize_visual_effects",
      "disable_delivery_optimization",
      "disable_sysmain_superfetch",
      "disable_win11_widgets",
      "disable_news_and_interests_win10",
      "disable_edge_background_boost",
      "disable_teams_chat_win11",
      "disable_onedrive_autostart",
      "remove_bloat_bing_apps"
    ]
  }
];

export const MOCK_TWEAKS: TweakDto[] = [
  {
    "id": "disable_telemetry",
    "title": {
      "ru": "Отключить телеметрию и сбор данных",
      "en": "Disable Windows Telemetry"
    },
    "description": {
      "ru": "Запрещает Windows отправлять фоновую статистику использования и отключает службу сбора диагностики.",
      "en": "Stops Windows from sending background diagnostic telemetry and disables its collector service."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_advertising_id",
    "title": {
      "ru": "Отключить рекламный идентификатор",
      "en": "Disable Advertising ID"
    },
    "description": {
      "ru": "Не даёт приложениям отслеживать ваши интересы для показа персональной рекламы.",
      "en": "Prevents apps from using a system advertising ID to track your interests."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_bing_start_search",
    "title": {
      "ru": "Убрать поиск Bing из меню «Пуск»",
      "en": "Disable Bing Web Search in Start"
    },
    "description": {
      "ru": "Поиск в «Пуск» будет искать только ваши файлы и программы без подгрузки рекламы из интернета.",
      "en": "Makes Start Menu search look only through local files and apps without Bing web clutter."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": true,
    "requiresReboot": false
  },
  {
    "id": "disable_windows_tips_ads",
    "title": {
      "ru": "Убрать советы и рекламу в системе",
      "en": "Disable Windows Tips & Suggestions"
    },
    "description": {
      "ru": "Выключает всплывающие советы, рекламные плитки в «Пуск» и подсказки на экране блокировки.",
      "en": "Turns off Windows tips, Start menu app suggestions, and lock-screen promotional banners."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_activity_history",
    "title": {
      "ru": "Отключить журнал активности",
      "en": "Disable Activity History Upload"
    },
    "description": {
      "ru": "Прекращает запись и отправку в облако истории открытых вами приложений и документов.",
      "en": "Stops Windows from logging and syncing your app and document activity history."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_tailored_experiences",
    "title": {
      "ru": "Отключить персонализированные предложения",
      "en": "Disable Tailored Experiences"
    },
    "description": {
      "ru": "Запрещает использовать диагностические данные для подбора рекомендаций и рекламы Microsoft.",
      "en": "Prevents Windows from using diagnostic data for personalized tips and ads."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_wer_reporting",
    "title": {
      "ru": "Отключить отчёты об ошибках (WER)",
      "en": "Disable Windows Error Reporting"
    },
    "description": {
      "ru": "Убирает фоновую отправку дампов при сбоях программ и отключает службу WerSvc.",
      "en": "Stops sending crash reports to Microsoft and disables the WerSvc background service."
    },
    "category": "privacy",
    "categoryLabel": {
      "ru": "Приватность",
      "en": "Privacy"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "power_plan_high_performance",
    "title": {
      "ru": "Максимальная производительность питания",
      "en": "High / Ultimate Performance Power Plan"
    },
    "description": {
      "ru": "Не даёт процессору засыпать в играх и тяжёлых задачах, убирая микролаги от экономии энергии.",
      "en": "Keeps CPU responsive under load and prevents power-saving micro-stutters."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "gaming_mode"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_gamedvr",
    "title": {
      "ru": "Отключить фоновую запись игр (GameDVR)",
      "en": "Disable GameDVR Background Recording"
    },
    "description": {
      "ru": "Выключает скрытую запись экрана в играх, освобождая ресурсы видеокарты и уменьшая задержку ввода.",
      "en": "Disables background screen capture in games to save GPU overhead and lower input lag."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_background_apps",
    "title": {
      "ru": "Запретить фоновую работу Store-приложений",
      "en": "Disable Background UWP Apps"
    },
    "description": {
      "ru": "Встроенные приложения не будут висеть в памяти и расходовать процессор, когда вы их закрыли.",
      "en": "Prevents Microsoft Store apps from running in the background when closed."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_hibernation",
    "title": {
      "ru": "Отключить гибернацию (очистить hiberfil.sys)",
      "en": "Disable Hibernation (Free hiberfil.sys Space)"
    },
    "description": {
      "ru": "Освобождает несколько гигабайт на системном SSD за счёт удаления скрытого файла сна (не рекомендуется, если вы часто используете гибернацию на ноутбуке).",
      "en": "Frees several gigabytes on your SSD by removing the hibernation file (avoid if you rely on Hibernate on a laptop)."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "optimize_visual_effects",
    "title": {
      "ru": "Упростить анимации и прозрачность",
      "en": "Optimize Visual Effects & Animations"
    },
    "description": {
      "ru": "Отключает лишние плавные анимации окон и прозрачность, делая интерфейс отзывчивее на слабом ПК.",
      "en": "Reduces heavy window animations and transparency for snappier UI on low-spec PCs."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_delivery_optimization",
    "title": {
      "ru": "Запретить P2P-раздачу обновлений Windows",
      "en": "Disable Windows Update P2P Sharing"
    },
    "description": {
      "ru": "Не даёт системе тратить ваш интернет-канал на раздачу обновлений другим компьютерам в сети.",
      "en": "Prevents Windows Update from uploading update files to other PCs over the internet."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_sysmain_superfetch",
    "title": {
      "ru": "Отключить службу SysMain (Superfetch)",
      "en": "Disable SysMain (Superfetch) Service"
    },
    "description": {
      "ru": "Убирает фоновое предзагрузочное кэширование диска, снижая нагрузку на старых HDD и малой ОЗУ.",
      "en": "Stops aggressive background disk preloading to reduce disk usage on older HDDs or low RAM."
    },
    "category": "performance",
    "categoryLabel": {
      "ru": "Скорость",
      "en": "Performance"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "classic_context_menu_win11",
    "title": {
      "ru": "Классическое меню правого клика (Win 11)",
      "en": "Classic Full Right-Click Menu (Win 11)"
    },
    "description": {
      "ru": "Сразу открывает полное меню при правом клике мышкой без лишнего нажатия «Показать дополнительные параметры».",
      "en": "Restores the full classic context menu directly without the extra 'Show more options' step."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": true,
    "requiresReboot": false
  },
  {
    "id": "show_file_extensions",
    "title": {
      "ru": "Показывать расширения файлов (.exe, .txt)",
      "en": "Always Show File Extensions"
    },
    "description": {
      "ru": "Отображает настоящие форматы файлов в Проводнике, чтобы сразу отличать документ от программы.",
      "en": "Shows real file extensions in Explorer so you can easily tell documents apart from executables."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "show_hidden_files",
    "title": {
      "ru": "Показывать скрытые файлы и папки",
      "en": "Show Hidden Files and Folders"
    },
    "description": {
      "ru": "Делает видимыми скрытые системные папки вроде AppData в Проводнике.",
      "en": "Reveals hidden user and system folders such as AppData in File Explorer."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_sticky_keys",
    "title": {
      "ru": "Отключить «Залипание клавиш»",
      "en": "Disable Sticky Keys Popup"
    },
    "description": {
      "ru": "Убирает надоедливое окно при 5 нажатиях Shift подряд — особенно полезно в играх.",
      "en": "Prevents the annoying Sticky Keys dialog when pressing Shift five times in games."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_win11_widgets",
    "title": {
      "ru": "Скрыть панель виджетов и новостей (Win 11)",
      "en": "Hide Widgets Panel on Taskbar (Win 11)"
    },
    "description": {
      "ru": "Убирает кнопку «Виджеты» с панели задач, чтобы не подгружала ленту новостей в фоне.",
      "en": "Removes the Widgets button from the Windows 11 taskbar and stops its background news feed."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_news_and_interests_win10",
    "title": {
      "ru": "Скрыть «Новости и интересы» (Win 10)",
      "en": "Hide News & Interests Widget (Win 10)"
    },
    "description": {
      "ru": "Убирает погоду и новостной виджет с панели задач Windows 10.",
      "en": "Removes the News and Interests weather/news widget from the Windows 10 taskbar."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "low_end_pc"
    ],
    "supported": false,
    "applied": false,
    "unsupportedReason": "Только для Windows 10 (в Windows 11 заменено на Виджеты)",
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_copilot_win11",
    "title": {
      "ru": "Скрыть встроенный Copilot (Win 11)",
      "en": "Disable Built-in Copilot Button (Win 11)"
    },
    "description": {
      "ru": "Убирает кнопку Copilot с панели задач и отключает политику его автозапуска.",
      "en": "Hides the Copilot taskbar icon and disables its automatic policy integration."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "enable_end_task_win11",
    "title": {
      "ru": "Кнопка «Завершить задачу» на панели задач",
      "en": "Enable 'End Task' on Taskbar Right-Click"
    },
    "description": {
      "ru": "Позволяет мгновенно закрывать зависшие программы правым кликом по иконке на панели задач без Диспетчера задач.",
      "en": "Adds an 'End task' option to taskbar right-click menus for closing frozen apps quickly."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "dark_mode_windows",
    "title": {
      "ru": "Включить тёмную тему Windows",
      "en": "Enable Windows Dark Mode"
    },
    "description": {
      "ru": "Переключает систему и встроенные приложения на комфортную для глаз тёмную тему.",
      "en": "Switches Windows shell and built-in apps to the eye-friendly dark theme."
    },
    "category": "usability",
    "categoryLabel": {
      "ru": "Удобство",
      "en": "Usability"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_edge_background_boost",
    "title": {
      "ru": "Запретить фоновый запуск Microsoft Edge",
      "en": "Disable Microsoft Edge Background Boost"
    },
    "description": {
      "ru": "Отключает скрытый фоновый процесс Edge, который продолжает есть память после закрытия браузера.",
      "en": "Stops Microsoft Edge from keeping background processes alive after you close the browser."
    },
    "category": "cleanup",
    "categoryLabel": {
      "ru": "Очистка мусора",
      "en": "Cleanup"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "gaming_mode",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_teams_chat_win11",
    "title": {
      "ru": "Убрать встроенный Чат / Teams с панели (Win 11)",
      "en": "Hide Built-in Chat / Teams Icon (Win 11)"
    },
    "description": {
      "ru": "Скрывает иконку встроенного Чата на панели задач Windows 11.",
      "en": "Removes the built-in Chat icon from the Windows 11 taskbar."
    },
    "category": "cleanup",
    "categoryLabel": {
      "ru": "Очистка мусора",
      "en": "Cleanup"
    },
    "safety": "safe",
    "safetyLabel": {
      "ru": "Безопасно",
      "en": "Safe"
    },
    "presets": [
      "basic_comfort",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "disable_onedrive_autostart",
    "title": {
      "ru": "Убрать OneDrive из автозагрузки",
      "en": "Disable OneDrive Startup"
    },
    "description": {
      "ru": "Запрещает облаку OneDrive запускаться вместе с Windows и тормозить старт системы, не удаляя сам клиент.",
      "en": "Stops OneDrive from launching automatically at boot without uninstalling it."
    },
    "category": "cleanup",
    "categoryLabel": {
      "ru": "Очистка мусора",
      "en": "Cleanup"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "remove_bloat_bing_apps",
    "title": {
      "ru": "Удалить рекламный мусор (Новости, Погода, Clipchamp, Пасьянс)",
      "en": "Remove Built-in Bloat Apps (News, Weather, Clipchamp, Solitaire)"
    },
    "description": {
      "ru": "Безопасно удаляет ненужные встроенные приложения, НЕ трогая Microsoft Store и Xbox Game Bar.",
      "en": "Safely removes preinstalled clutter apps while keeping Microsoft Store and Xbox Game Bar intact."
    },
    "category": "cleanup",
    "categoryLabel": {
      "ru": "Очистка мусора",
      "en": "Cleanup"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [
      "basic_comfort",
      "low_end_pc"
    ],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  },
  {
    "id": "remove_xbox_overlays_optional",
    "title": {
      "ru": "Удалить Xbox App и Game Bar (если не нужны)",
      "en": "Remove Xbox App & Game Bar (Optional)"
    },
    "description": {
      "ru": "Удаляет игровые оверлеи и сервисы Xbox, оставляя Microsoft Store рабочим. Не включайте, если используете Xbox Game Pass.",
      "en": "Removes Xbox overlays and apps while preserving Microsoft Store. Skip if you use Xbox Game Pass."
    },
    "category": "cleanup",
    "categoryLabel": {
      "ru": "Очистка мусора",
      "en": "Cleanup"
    },
    "safety": "advanced",
    "safetyLabel": {
      "ru": "Продвинутое",
      "en": "Advanced"
    },
    "presets": [],
    "supported": true,
    "applied": false,
    "unsupportedReason": null,
    "unknownError": null,
    "requiresExplorerRestart": false,
    "requiresReboot": false
  }
];

export const MOCK_APP_CATEGORIES: AppCategoryDto[] = [
  {
    "id": "browsers",
    "label": {
      "ru": "Браузеры",
      "en": "Browsers"
    }
  },
  {
    "id": "files_cleanup",
    "label": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    }
  },
  {
    "id": "media_graphics",
    "label": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    }
  },
  {
    "id": "gaming_hardware",
    "label": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    }
  },
  {
    "id": "system_runtimes",
    "label": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    }
  },
  {
    "id": "office_utilities",
    "label": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    }
  },
  {
    "id": "dev_study",
    "label": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    }
  }
];

export const MOCK_APP_BUNDLES: AppBundleDto[] = [
  {
    "id": "fresh_pc",
    "label": {
      "ru": "База для нового ПК",
      "en": "Fresh PC Essentials"
    }
  },
  {
    "id": "gaming",
    "label": {
      "ru": "Игровой набор",
      "en": "Gaming Pack"
    }
  },
  {
    "id": "study_office",
    "label": {
      "ru": "Учёба и офис",
      "en": "Study & Office"
    }
  }
];

export const MOCK_APPS: AppDto[] = [
  {
    "wingetId": "Google.Chrome",
    "name": "Google Chrome",
    "description": {
      "ru": "Быстрый популярный браузер с синхронизацией аккаунта Google.",
      "en": "Fast popular web browser with Google account sync."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Mozilla.Firefox",
    "name": "Mozilla Firefox",
    "description": {
      "ru": "Независимый быстрый браузер с акцентом на приватность и открытый код.",
      "en": "Fast independent open-source browser focused on privacy."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Brave.Brave",
    "name": "Brave Browser",
    "description": {
      "ru": "Браузер на базе Chromium со встроенным блокировщиком рекламы и трекеров.",
      "en": "Chromium browser with built-in ad and tracker blocking."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Yandex.Browser",
    "name": "Яндекс Браузер",
    "description": {
      "ru": "Браузер с нейропереводом видео, защитой Protect и сервисами Яндекса.",
      "en": "Browser with neural video translation and Yandex ecosystem sync."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Vivaldi.Vivaldi",
    "name": "Vivaldi",
    "description": {
      "ru": "Гибко настраиваемый браузер с вертикальными вкладками и заметками.",
      "en": "Highly customizable browser with vertical tabs and built-in tools."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Zen-Team.Zen-Browser",
    "name": "Zen Browser",
    "description": {
      "ru": "Современный лёгкий браузер на движке Firefox с компактной боковой панелью.",
      "en": "Modern Firefox-based browser focused on calm productivity and privacy."
    },
    "category": "browsers",
    "categoryLabel": {
      "ru": "Браузеры",
      "en": "Browsers"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "7zip.7zip",
    "name": "7-Zip",
    "description": {
      "ru": "Лёгкий и бесплатный архиватор без рекламы (поддерживает .zip, .rar, .7z).",
      "en": "Lightweight ad-free archiver supporting .zip, .rar, and .7z."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "gaming",
      "study_office"
    ]
  },
  {
    "wingetId": "RARLab.WinRAR",
    "name": "WinRAR",
    "description": {
      "ru": "Классический архиватор для работы с архивами RAR и ZIP.",
      "en": "Classic archiver with full RAR and ZIP support."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "voidtools.Everything",
    "name": "Everything",
    "description": {
      "ru": "Мгновенный поиск любых файлов и папок на дисках ПК за доли секунды.",
      "en": "Instant filename search across all NTFS drives in milliseconds."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "study_office"
    ]
  },
  {
    "wingetId": "AntibodySoftware.WizTree",
    "name": "WizTree",
    "description": {
      "ru": "Сверхбыстрый анализатор места на диске — за секунду покажет, что заняло память.",
      "en": "Ultra-fast disk space analyzer showing large files and folders instantly."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Klocman.BulkCrapUninstaller",
    "name": "Bulk Crap Uninstaller",
    "description": {
      "ru": "Пакетное удаление программ без мусора, хвостов в реестре и скрытых папок.",
      "en": "Open-source bulk uninstaller that cleans leftover files and registry entries."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "CodeSector.TeraCopy",
    "name": "TeraCopy",
    "description": {
      "ru": "Надёжное копирование и перенос больших файлов с проверкой контрольных сумм и паузой.",
      "en": "Fast file copy utility with pause/resume and checksum verification."
    },
    "category": "files_cleanup",
    "categoryLabel": {
      "ru": "Файлы и очистка",
      "en": "Files & Cleanup"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "VideoLAN.VLC",
    "name": "VLC Media Player",
    "description": {
      "ru": "Всеядный видео- и аудиоплеер, открывающий любые форматы без сторонних кодеков.",
      "en": "Universal media player that plays virtually any video or audio format."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc"
    ]
  },
  {
    "wingetId": "Daum.PotPlayer",
    "name": "PotPlayer",
    "description": {
      "ru": "Плавный плеер с аппаратным ускорением, HDR и богатыми настройками субтитров.",
      "en": "Feature-rich hardware-accelerated video player with HDR and subtitle tools."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "shinchiro.mpv",
    "name": "mpv",
    "description": {
      "ru": "Минималистичный и сверхбыстрый видеоплеер без лишнего интерфейса.",
      "en": "Minimalist, ultra-lightweight high-quality media player."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "ShareX.ShareX",
    "name": "ShareX",
    "description": {
      "ru": "Удобный инструмент с открытым кодом для скриншотов, записи экрана и аннотаций.",
      "en": "Open-source tool for screenshots, screen recording, and quick annotations."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc"
    ]
  },
  {
    "wingetId": "dotPDN.PaintDotNet",
    "name": "Paint.NET",
    "description": {
      "ru": "Простой и шустрый графический редактор со слоями для быстрой обработки фото.",
      "en": "Fast and intuitive image editor with layer support."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "GIMP.GIMP.3",
    "name": "GIMP 3",
    "description": {
      "ru": "Мощный бесплатный редактор растровой графики и альтернатива Photoshop.",
      "en": "Full-featured free open-source image manipulation and photo editor."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Audacity.Audacity",
    "name": "Audacity",
    "description": {
      "ru": "Бесплатный аудиоредактор для записи микрофона, нарезки и очистки шума.",
      "en": "Free open-source multi-track audio recorder and editor."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "OBSProject.OBSStudio",
    "name": "OBS Studio",
    "description": {
      "ru": "Бесплатный стандарт для записи видео с экрана и стриминга без водяных знаков.",
      "en": "Free industry-standard software for screen recording and streaming."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "qBittorrent.qBittorrent",
    "name": "qBittorrent",
    "description": {
      "ru": "Чистый торрент-клиент с открытым исходным кодом и без рекламы.",
      "en": "Clean, lightweight open-source BitTorrent client with zero ads."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "IrfanSkiljan.IrfanView",
    "name": "IrfanView",
    "description": {
      "ru": "Мгновенный просмотрщик изображений и конвертер фото с минимальным весом.",
      "en": "Blazing-fast lightweight image viewer and batch converter."
    },
    "category": "media_graphics",
    "categoryLabel": {
      "ru": "Медиа и графика",
      "en": "Media & Graphics"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Valve.Steam",
    "name": "Steam",
    "description": {
      "ru": "Главная игровая платформа для загрузки, обновления и запуска игр.",
      "en": "Leading PC gaming storefront and game launcher."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "EpicGames.EpicGamesLauncher",
    "name": "Epic Games Launcher",
    "description": {
      "ru": "Лаунчер Epic Games с еженедельными раздачами игр и Unreal Engine.",
      "en": "Epic Games storefront launcher with weekly free games."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Playnite.Playnite",
    "name": "Playnite",
    "description": {
      "ru": "Единая библиотека для всех ваших игр (Steam, Epic, GOG и локальных ярлыков).",
      "en": "Unified open-source game library manager across all PC storefronts."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Discord.Discord",
    "name": "Discord",
    "description": {
      "ru": "Голосовой и текстовый чат с экраном для игр, друзей и сообществ.",
      "en": "Voice, screen-share, and text chat for gaming and communities."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "REALiX.HWiNFO",
    "name": "HWiNFO",
    "description": {
      "ru": "Точный мониторинг температур, напряжений, частот процессора и видеокарты.",
      "en": "Comprehensive hardware analysis, sensor monitoring, and temperature diagnostics."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "CPUID.CPU-Z",
    "name": "CPU-Z",
    "description": {
      "ru": "Быстрая информация о процессоре, материнской плате и таймингах памяти.",
      "en": "Detailed system profiler for CPU, motherboard, and RAM specifications."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "TechPowerUp.GPU-Z",
    "name": "GPU-Z",
    "description": {
      "ru": "Лёгкая утилита диагностики видеокарты, видеопамяти и загрузки GPU.",
      "en": "Lightweight diagnostic tool displaying GPU specs and live sensors."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "CrystalDewWorld.CrystalDiskInfo",
    "name": "CrystalDiskInfo",
    "description": {
      "ru": "Проверка здоровья, ресурса износа и температуры SSD / HDD дисков (S.M.A.R.T.).",
      "en": "S.M.A.R.T. health, wear level, and temperature monitor for SSD/HDD drives."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "Guru3D.Afterburner",
    "name": "MSI Afterburner",
    "description": {
      "ru": "Оверлей FPS/температур в играх (RTSS), управление кулерами и андервольтинг GPU.",
      "en": "Popular GPU monitoring, fan curve, and in-game FPS overlay suite."
    },
    "category": "gaming_hardware",
    "categoryLabel": {
      "ru": "Игры и железо",
      "en": "Gaming & Hardware"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "Microsoft.VCRedist.2015+.x64",
    "name": "Visual C++ 2015–2022 (x64)",
    "description": {
      "ru": "Обязательная библиотека для запуска большинства современных игр и программ (64-бит).",
      "en": "Essential runtime library required by most modern 64-bit games and apps."
    },
    "category": "system_runtimes",
    "categoryLabel": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "gaming"
    ]
  },
  {
    "wingetId": "Microsoft.VCRedist.2015+.x86",
    "name": "Visual C++ 2015–2022 (x86)",
    "description": {
      "ru": "32-битная библиотека Visual C++ — нужна многим играм, плагинам и лаунчерам.",
      "en": "32-bit Visual C++ runtime library needed by many games and launchers."
    },
    "category": "system_runtimes",
    "categoryLabel": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "gaming"
    ]
  },
  {
    "wingetId": "Microsoft.DotNet.DesktopRuntime.8",
    "name": ".NET 8 Desktop Runtime",
    "description": {
      "ru": "Современная среда выполнения .NET для настольных программ Windows.",
      "en": "Modern .NET Desktop Runtime required by many Windows utilities."
    },
    "category": "system_runtimes",
    "categoryLabel": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "gaming",
      "study_office"
    ]
  },
  {
    "wingetId": "Microsoft.DirectX",
    "name": "DirectX End-User Runtime",
    "description": {
      "ru": "Классические компоненты DirectX 9/10/11 для запуска игр без ошибок d3dx9.",
      "en": "Legacy DirectX components preventing missing DLL errors in PC games."
    },
    "category": "system_runtimes",
    "categoryLabel": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "EclipseAdoptium.Temurin.21.JRE",
    "name": "Java Temurin 21 (JRE)",
    "description": {
      "ru": "Безопасная открытая Java для программ, лаунчеров и модификаций игр (Minecraft и др.).",
      "en": "Open-source Adoptium Java Runtime needed for Java apps and game mods."
    },
    "category": "system_runtimes",
    "categoryLabel": {
      "ru": "Системные рантаймы",
      "en": "System Runtimes"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Microsoft.PowerToys",
    "name": "Microsoft PowerToys",
    "description": {
      "ru": "Официальный набор полезных утилит Microsoft: FancyZones, поиск по Alt+Space, пипетка и др.",
      "en": "Official Microsoft utility suite: FancyZones, PowerRename, Command Palette, and more."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "study_office"
    ]
  },
  {
    "wingetId": "ONLYOFFICE.DesktopEditors",
    "name": "ONLYOFFICE Desktop",
    "description": {
      "ru": "Современный бесплатный офисный пакет с идеальной совместимостью DOCX / XLSX / PPTX.",
      "en": "Modern free office suite with high Microsoft DOCX/XLSX/PPTX compatibility."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "TheDocumentFoundation.LibreOffice",
    "name": "LibreOffice",
    "description": {
      "ru": "Классический мощный офисный пакет с открытым исходным кодом (текст, таблицы, презентации).",
      "en": "Full-featured free open-source office suite for documents and spreadsheets."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "SumatraPDF.SumatraPDF",
    "name": "SumatraPDF",
    "description": {
      "ru": "Невесомая и молниеносная читалка PDF, EPUB, FB2 и DjVu без рекламы и нагрузок.",
      "en": "Ultra-fast lightweight reader for PDF, EPUB, FB2, and DjVu files."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "study_office"
    ]
  },
  {
    "wingetId": "File-New-Project.EarTrumpet",
    "name": "EarTrumpet",
    "description": {
      "ru": "Удобный микшер громкости в трее для быстрого управления звуком каждой программы.",
      "en": "Clean volume mixer in the Windows tray for per-app audio control."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "gaming"
    ]
  },
  {
    "wingetId": "CharlesMilette.TranslucentTB",
    "name": "TranslucentTB",
    "description": {
      "ru": "Делает панель задач Windows 10/11 аккуратно прозрачной или размытой.",
      "en": "Makes the Windows 10/11 taskbar sleekly translucent or blurred."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": false,
    "bundles": []
  },
  {
    "wingetId": "Notepad++.Notepad++",
    "name": "Notepad++",
    "description": {
      "ru": "Быстрый и удобный текстовый редактор с вкладками, заменами и подсветкой кода.",
      "en": "Fast tabbed text and config editor with syntax highlighting."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": true,
    "bundles": [
      "fresh_pc",
      "study_office"
    ]
  },
  {
    "wingetId": "Telegram.TelegramDesktop",
    "name": "Telegram Desktop",
    "description": {
      "ru": "Быстрый и лёгкий десктопный мессенджер с облачной синхронизацией файлов.",
      "en": "Fast cloud-based desktop messenger."
    },
    "category": "office_utilities",
    "categoryLabel": {
      "ru": "Офис и удобства Windows",
      "en": "Office & Windows Utilities"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "Microsoft.VisualStudioCode",
    "name": "Visual Studio Code",
    "description": {
      "ru": "Популярный редактор кода от Microsoft с расширениями, Git и терминалом.",
      "en": "Extensible modern code editor by Microsoft with debugging and Git."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "Git.Git",
    "name": "Git for Windows",
    "description": {
      "ru": "Система контроля версий Git и утилита Git Bash для работы с репозиториями.",
      "en": "Distributed version control system with Git Bash tools for Windows."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "Python.Python.3.13",
    "name": "Python 3.13",
    "description": {
      "ru": "Актуальный интерпретатор Python 3 для учёбы, скриптов и автоматизации.",
      "en": "Latest Python 3 runtime for scripting, automation, and coursework."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "Microsoft.WindowsTerminal",
    "name": "Windows Terminal",
    "description": {
      "ru": "Современный быстрый терминал Windows с вкладками для PowerShell, CMD и WSL.",
      "en": "Modern tabbed Windows terminal supporting PowerShell, CMD, and WSL."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "Obsidian.Obsidian",
    "name": "Obsidian",
    "description": {
      "ru": "Локальная база знаний и умные заметки в формате Markdown для учёбы и проектов.",
      "en": "Private Markdown knowledge base and note-taking app for study and work."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  },
  {
    "wingetId": "LocalSend.LocalSend",
    "name": "LocalSend",
    "description": {
      "ru": "Мгновенная передача файлов по Wi-Fi между ПК, Android и iPhone без интернета.",
      "en": "Fast offline Wi-Fi file sharing across Windows, Android, and iOS."
    },
    "category": "dev_study",
    "categoryLabel": {
      "ru": "Разработка и учёба",
      "en": "Dev & Study"
    },
    "recommendedForFreshPc": false,
    "bundles": [
      "study_office"
    ]
  }
];
