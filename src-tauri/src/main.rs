#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
};
use windows::core::HSTRING;

fn main() {
    install_panic_hook();

    if let Err(err) = samavarchik_tauri_lib::run() {
        let msg = format!(
            "Критическая ошибка запуска sAmavarCHiK:\n\n{err:#}\n\nПодробности записаны в лог."
        );
        let log_path = write_error_log(&format!("ERROR: {err:#}"));
        let full_msg = match log_path {
            Some(p) => format!("{msg}\n\nЛог: {}", p.display()),
            None => msg,
        };
        show_error_dialog("sAmavarCHiK — Ошибка запуска", &full_msg);
        std::process::exit(1);
    }
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "<unknown location>".to_string());

        let report = format!(
            "PANIC at {location}\nMessage: {payload}\nBacktrace:\n{}",
            std::backtrace::Backtrace::force_capture()
        );
        eprintln!("{report}");

        let log_path = write_error_log(&report);
        let dialog_text = match log_path {
            Some(p) => format!(
                "В работе sAmavarCHiK произошёл сбой.\n\nПричина: {payload}\nМесто: {location}\n\nЛог сохранён: {}",
                p.display()
            ),
            None => format!(
                "В работе sAmavarCHiK произошёл сбой.\n\nПричина: {payload}\nМесто: {location}"
            ),
        };
        show_error_dialog("sAmavarCHiK — Критический сбой", &dialog_text);
    }));
}

fn write_error_log(text: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let dir = PathBuf::from(local).join("sAmavarCHiK");
        let _ = std::fs::create_dir_all(&dir);
        candidates.push(dir.join("sAmavarCHiK_error.log"));
    }
    candidates.push(std::env::temp_dir().join("sAmavarCHiK_error.log"));

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    for path in candidates {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "=== [unix:{timestamp}] ===\n{text}\n");
            return Some(path);
        }
    }
    None
}

fn show_error_dialog(title: &str, message: &str) {
    let w_title = HSTRING::from(title);
    let w_msg = HSTRING::from(message);
    // SAFETY: Valid NUL-terminated UTF-16 HSTRING references passed to Win32 MessageBoxW.
    unsafe {
        let _ = MessageBoxW(
            HWND::default(),
            &w_msg,
            &w_title,
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}
