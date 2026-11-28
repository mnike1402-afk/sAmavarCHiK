use crate::error::SystemError;
use std::ffi::c_void;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::IsUserAnAdmin;

/// Runtime privilege state of the current process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevationStatus {
    Elevated,
    NotElevated,
}

/// Checks whether the current process is running with elevated Administrator privileges.
/// Uses `GetTokenInformation(TokenElevation)` and falls back to `IsUserAnAdmin` only if token inspection fails.
pub fn is_elevated() -> Result<ElevationStatus, SystemError> {
    let mut token = HANDLE::default();

    // SAFETY: `GetCurrentProcess` returns a pseudo-handle that does not need closing; `token` receives the opened handle.
    let open_result = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if let Err(err) = open_result {
        // Fallback to Shell32 helper before reporting an error if token query is unavailable.
        // SAFETY: `IsUserAnAdmin` takes no pointers and returns BOOL.
        let is_admin = unsafe { IsUserAnAdmin().as_bool() };
        if is_admin {
            return Ok(ElevationStatus::Elevated);
        }
        return Err(SystemError::ElevationQueryFailed(err.to_string()));
    }

    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned_len = 0u32;

    // SAFETY: `token` is a valid process token handle; `elevation` is a writable `TOKEN_ELEVATION` struct.
    let query_result = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned_len,
        )
    };

    // SAFETY: Always close the opened process token handle.
    let _ = unsafe { CloseHandle(token) };

    query_result.map_err(|err| SystemError::ElevationQueryFailed(err.to_string()))?;

    if elevation.TokenIsElevated != 0 {
        Ok(ElevationStatus::Elevated)
    } else {
        Ok(ElevationStatus::NotElevated)
    }
}
