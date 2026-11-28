<div align="center">

# sAmavarCHiK

**Лёгкий, быстрый и полностью обратимый твикер и установщик софта для свежей Windows 10 и Windows 11**

![Rust](https://img.shields.io/badge/Rust-2024%20Edition-000000?style=flat-square&logo=rust)
![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19%20%2B%20TypeScript-61DAFB?style=flat-square&logo=react&logoColor=black)
![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?style=flat-square&logo=windows11&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-F59E0B?style=flat-square)

</div>

---

## Зачем sAmavarCHiK?

**sAmavarCHiK** вдохновлён идеей `christitustech/winutil`, но переосмыслен с нуля как нативное десктопное приложение на **Rust + Tauri v2 + React**:

- **Работает на чистой Windows 10/11 «из коробки»:** не требует заранее установленного `.NET`, `Python` или `VC++ Redistributable` (при необходимости NSIS-установщик автоматически доустанавливает `WebView2` через встроенный `embedBootstrapper`).
- **Понятный язык без системного жаргона:** каждый из 28 твиков снабжён уровнем безопасности (`Безопасно` / `Продвинутое`), кратким объяснением «Зачем это нужно» и мгновенным переключением или откатом.
- **Ничего не ломает:** все изменения реестра, служб и встроенных AppX-пакетов полностью обратимы, перед первой правкой система предлагает создать Точку восстановления Windows, а сессия сохраняется в `%ProgramData%\sAmavarCHiK\snapshot.json`.
- **Чистый интерфейс без мигающих консолей:** современный UI в духе Windows 11 Settings / Linear с тёмной и светлой темой, переключением `RU / EN` на лету и фоновым выполнением команд без всплывающих окон `cmd.exe` / `powershell.exe`.

---

## Скриншоты интерфейса

> Все скриншоты сняты автоматически в изоляции поверх `BrowserMockRuntime` (`1440×900`).

<table>
  <tr>
    <td align="center">
      <img src="docs/screenshots/quickstart-dark.png" alt="Быстрый старт — Тёмная тема" width="100%" />
      <br />
      <sub><b>Быстрый старт</b> · 3 готовых профиля в 1 клик (Dark)</sub>
    </td>
    <td align="center">
      <img src="docs/screenshots/tweaks-dark.png" alt="Твики системы — Тёмная тема" width="100%" />
      <br />
      <sub><b>Твики системы</b> · Категории, поиск и безопасные тумблеры (Dark)</sub>
    </td>
  </tr>
  <tr>
    <td align="center">
      <img src="docs/screenshots/apps-dark.png" alt="Установка программ — Тёмная тема" width="100%" />
      <br />
      <sub><b>Программы (Winget)</b> · 50 приложений и наборы «для нового ПК» (Dark)</sub>
    </td>
    <td align="center">
      <img src="docs/screenshots/rescue-light.png" alt="Спасение и восстановление — Светлая тема" width="100%" />
      <br />
      <sub><b>Спасение</b> · Точки отката, сброс сети и кэша обновлений (Light)</sub>
    </td>
  </tr>
</table>

---

## Ключевые технические решения

| Компонент | Реализация |
| :--- | :--- |
| **Определение ОС** | Прямой вызов `ntdll.dll!RtlGetVersion` (обходит compatibility shim `GetVersionExW`) и декларативные `BuildConstraint` правила (разделение твиков Win 10 vs Win 11 `22000` / `22631+`). |
| **Управление службами** | Нативный Win32 Service Control Manager (`OpenSCManagerW` / `ChangeServiceConfigW` / `ControlService`) и WinAPI-реестр вместо вызова внешней утилиты `sc.exe`. |
| **Скрытый запуск CLI** | Запуск `powershell`, `powercfg`, `winget`, `netsh`, `dism` строго с флагом `CREATE_NO_WINDOW` (`0x08000000`) и авто-декодированием вывода из UTF-8 / OEM CP866 / ANSI CP1251 без кракозябр. |
| **Надёжный Winget** | Поиск `winget.exe` в `PATH`, `WindowsApps` и `DesktopAppInstaller_*`; авто-настройка Winget на свежей Windows, неблокирующая установка и кооперативная отмена через `AtomicBool`. |
| **Безопасность UAC + WebView2** | Запрос прав администратора через `app.manifest` + принудительное размещение профиля WebView2 в `%LOCALAPPDATA%\sAmavarCHiK\WebView2`, исключающее ошибки доступа из `C:\Program Files`. |
| **Дистрибуция** | Конфигурируемый NSIS-установщик (`Russian` / `English`, `perMachine`, встроенный `WebView2` bootstrapper, автоматическая упаковка `WebView2Loader.dll` под `gnullvm`) и портативный архив. |
| **Безопасное тестирование** | Абстракция `AppBackend` / `MockBackend` в Rust, `BrowserMockRuntime` в TypeScript и автотесты Playwright (Microsoft Edge) с проверкой геометрии `getBoundingClientRect()` на `1280×720`, `1366×768` и `1920×1080` без прикосновения к реальной ОС. |

---

## Структура проекта

```text
sAmavarCHiK/
├── src/                  # Ядро на Rust (WinAPI, реестр, службы, 28 твиков, 50 программ, Winget, восстановление)
├── src-tauri/            # Мост Tauri v2, async IPC-команды, поток прогресса, конфиг NSIS и билд-манифест
├── frontend/             # UI на Vite + React + TypeScript + Tailwind CSS + shadcn/ui + lucide-react
│   ├── src/              # Компоненты экранов, TitleBar, Sidebar и in-memory BrowserMockRuntime
│   └── tests/            # Геометрические и E2E автотесты Playwright (Microsoft Edge)
├── docs/screenshots/     # Скриншоты интерфейса для документации
├── assets/               # Иконка приложения (app.ico)
├── build_release.ps1     # Скрипт полной сборки (Frontend + Rust tests + Playwright + NSIS + Portable)
├── sandbox_test.wsb      # Шаблон конфигурации для проверки в Windows Sandbox
└── LICENSE               # Лицензия MIT
```

---

## Сборка и тестирование

### Предварительные требования
- **Rust** (`rustup`, таргет `x86_64-pc-windows-msvc` или `x86_64-pc-windows-gnullvm` + `LLVM-MinGW`)
- **Node.js 20+** и **npm**
- **Microsoft Edge / WebView2** (встроен в Windows 11 и актуальные сборки Windows 10)

### Полная сборка релиза (установщик + портативка + тесты)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\build_release.ps1
```

Скрипт автоматически:
1. Выполняет `tsc --noEmit` и `vite build` в `frontend/`.
2. Запускает юнит- и IPC-тесты Rust (`cargo test --workspace` + проверку встроенных ассетов `--features custom-protocol`).
3. Запускает Playwright UI-тесты в headless Microsoft Edge поверх `BrowserMockRuntime`.
4. Компилирует релизный `sAmavarCHiK.exe` и проверяет наличие JS-бандла внутри бинарника.
5. Формирует артефакты в `dist/`:
   - `dist\sAmavarCHiK_Setup.exe` — NSIS-установщик для Windows 10/11;
   - `dist\sAmavarCHiK_Portable\` и `dist\sAmavarCHiK_Portable.zip` (для `gnullvm`) или `dist\sAmavarCHiK_Portable.exe` (для `msvc`).

Полезные опции:
- `-Toolchain Gnullvm` или `-Toolchain Msvc` — явный выбор компилятора;
- `-SkipTests` — пропустить прогон тестов при быстрой пересборке.

### Локальная разработка и UI-тесты без прав администратора

```powershell
# Установка зависимостей фронтенда (без скачивания лишнего Chromium)
$env:PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = "1"
npm.cmd --prefix frontend install

# Режим предпросмотра в браузере на BrowserMockRuntime (безопасно для вашей ОС)
npm.cmd --prefix frontend run dev

# Прогон геометрических и E2E-тестов Playwright в Edge
npm.cmd --prefix frontend run test:ui
```

### Проверка в Windows Sandbox

1. Выполните сборку через `build_release.ps1`.
2. Подставьте путь к корню репозитория в шаблон [`sandbox_test.wsb`](sandbox_test.wsb) и запустите песочницу:

```powershell
(Get-Content .\sandbox_test.wsb) -replace '&lt;PATH_TO_PROJECT&gt;|<PATH_TO_PROJECT>', $PWD.Path | Set-Content .\sandbox_local.wsb
Start-Process .\sandbox_local.wsb
```

На рабочем столе Windows Sandbox появится смонтированная (`ReadOnly`) папка `sAmavarCHiK` с готовыми `sAmavarCHiK_Setup.exe` и `sAmavarCHiK_Portable\`.

---

## Лицензия

Проект распространяется под лицензией [MIT](LICENSE).
