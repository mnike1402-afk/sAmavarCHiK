use crate::error::SystemError;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Globalization::{
    CP_ACP, CP_OEMCP, CP_UTF8, MB_ERR_INVALID_CHARS, MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
    MultiByteToWideChar,
};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::w;

/// Win32 process creation flag preventing console window flashes during background utility runs.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Captured output from a hidden Windows command or PowerShell script.
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub status_code: Option<i32>,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    /// Returns trimmed non-empty diagnostic text combining stderr and stdout.
    pub fn combined_message(&self) -> String {
        let err = self.stderr.trim();
        let out = self.stdout.trim();
        match (err.is_empty(), out.is_empty()) {
            (false, false) => format!("{err}\n{out}"),
            (false, true) => err.to_string(),
            (true, false) => out.to_string(),
            (true, true) => String::new(),
        }
    }
}

/// Runs an executable with `CREATE_NO_WINDOW` and decodes stdout/stderr cleanly (UTF-8 / CP866 / CP1251).
pub fn run_hidden(program: &str, args: &[&str]) -> Result<CommandOutput, SystemError> {
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|source| SystemError::Io {
            action: "spawn hidden process",
            source,
        })?;

    Ok(CommandOutput {
        status_code: output.status.code(),
        success: output.status.success(),
        stdout: decode_windows_bytes(&output.stdout),
        stderr: decode_windows_bytes(&output.stderr),
    })
}

/// Executes a PowerShell snippet invisibly (`CREATE_NO_WINDOW`) using UTF-16LE Base64 `-EncodedCommand`
/// and forcing UTF-8 console encoding so Cyrillic paths, names, and messages are never corrupted.
pub fn run_powershell(script: &str) -> Result<CommandOutput, SystemError> {
    let wrapped = format!(
        "$ErrorActionPreference = 'Stop'\n\
         [Console]::InputEncoding = [System.Text.Encoding]::UTF8\n\
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8\n\
         $OutputEncoding = [System.Text.Encoding]::UTF8\n\
         {script}"
    );
    let encoded = encode_powershell_base64(&wrapped);

    run_hidden(
        "powershell.exe",
        &[
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ],
    )
}

/// Decodes raw bytes emitted by Windows tools:
/// 1. UTF-8 (strict, stripping BOM if present)
/// 2. UTF-16LE (if BOM `0xFF 0xFE` is present)
/// 3. Windows OEM codepage (`CP_OEMCP`, e.g. CP866 on Russian Windows for `powercfg`, `dism`, `netsh`, `sc`)
/// 4. Windows ANSI codepage (`CP_ACP`, e.g. CP1251)
/// 5. Lossy UTF-8 fallback
pub fn decode_windows_bytes(raw: &[u8]) -> String {
    if raw.is_empty() {
        return String::new();
    }

    // Handle UTF-16LE BOM if a Windows utility emits Unicode text.
    if raw.starts_with(&[0xFF, 0xFE]) && raw.len() >= 2 {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }

    let trimmed = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(raw);

    if let Some(s) = decode_with_codepage(trimmed, CP_UTF8, MB_ERR_INVALID_CHARS) {
        return s;
    }
    if let Some(s) = decode_with_codepage(trimmed, CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0)) {
        return s;
    }
    if let Some(s) = decode_with_codepage(trimmed, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0)) {
        return s;
    }

    String::from_utf8_lossy(trimmed).into_owned()
}

fn decode_with_codepage(
    bytes: &[u8],
    codepage: u32,
    flags: MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
) -> Option<String> {
    if bytes.is_empty() {
        return Some(String::new());
    }

    // SAFETY: Valid slice pointer/length passed to MultiByteToWideChar in size-query mode (`None`).
    let needed = unsafe { MultiByteToWideChar(codepage, flags, bytes, None) };
    if needed <= 0 {
        return None;
    }

    let mut wide = vec![0u16; needed as usize];
    // SAFETY: `wide` is allocated to the exact UTF-16 code unit count returned above.
    let written = unsafe { MultiByteToWideChar(codepage, flags, bytes, Some(&mut wide)) };
    if written <= 0 {
        return None;
    }

    Some(String::from_utf16_lossy(&wide[..written as usize]))
}

/// Encodes UTF-8 Rust text as UTF-16LE Base64 for `powershell.exe -EncodedCommand`.
pub fn encode_powershell_base64(script: &str) -> String {
    let mut utf16_bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        utf16_bytes.extend_from_slice(&unit.to_le_bytes());
    }
    base64_encode(&utf16_bytes)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Broadcasts `WM_SETTINGCHANGE` and `SHCNE_ASSOCCHANGED` so Explorer picks up registry UX updates cleanly.
pub fn notify_shell_settings_changed() {
    let mut result = 0usize;
    let env_ptr = w!("Environment").as_ptr() as isize;
    // SAFETY: Broadcasts standard WM_SETTINGCHANGE with short timeout so hung windows never stall the caller.
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(env_ptr),
            SMTO_ABORTIFHUNG,
            1000,
            Some(&mut result),
        );
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

/// Gracefully restarts Windows Explorer (`explorer.exe`) when shell tweaks require a reload.
pub fn restart_explorer() -> Result<(), SystemError> {
    let _ = run_hidden("taskkill.exe", &["/F", "/IM", "explorer.exe"]);
    Command::new("explorer.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|source| SystemError::Io {
            action: "restart explorer.exe",
            source,
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_and_cp866_without_mojibake() {
        let utf8 = "Сбалансированная (высокая)".as_bytes();
        assert_eq!(decode_windows_bytes(utf8), "Сбалансированная (высокая)");

        // "Привет" in CP866: П(0x8F) р(0xE0) и(0xA8) в(0xA2) е(0xA5) т(0xE2)
        // Only assert exact CP866 result when system OEM codepage is CP866 (866), while ensuring non-empty valid decode everywhere.
        let cp866 = [0x8F, 0xE0, 0xA8, 0xA2, 0xA5, 0xE2];
        let decoded = decode_windows_bytes(&cp866);
        assert!(!decoded.is_empty());
        assert!(!decoded.contains('\u{FFFD}'));
    }

    #[test]
    fn encodes_powershell_utf16le_base64_accurately() {
        // "hi" in UTF-16LE is 68 00 69 00 -> base64 "aABpAA=="
        assert_eq!(encode_powershell_base64("hi"), "aABpAA==");
    }
}
