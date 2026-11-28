use crate::error::TweakError;
use std::time::Duration;
use windows::Win32::Foundation::ERROR_SERVICE_DOES_NOT_EXIST;
use windows::Win32::System::Services::{
    ChangeServiceConfigW, CloseServiceHandle, ControlService, ENUM_SERVICE_TYPE, OpenSCManagerW,
    OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfigW, QueryServiceStatusEx, SC_HANDLE,
    SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_AUTO_START, SERVICE_BOOT_START,
    SERVICE_CHANGE_CONFIG, SERVICE_CONTROL_STOP, SERVICE_DEMAND_START, SERVICE_DISABLED,
    SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS,
    SERVICE_RUNNING, SERVICE_START, SERVICE_START_TYPE, SERVICE_STATUS, SERVICE_STATUS_PROCESS,
    SERVICE_STOP, SERVICE_STOPPED, SERVICE_SYSTEM_START, StartServiceW,
};
use windows::core::{HSTRING, PCWSTR};

const ERROR_INSUFFICIENT_BUFFER_HR: i32 = -2147024774; // HRESULT_FROM_WIN32(122)
const ERROR_SERVICE_NOT_ACTIVE_HR: i32 = -2147023834; // HRESULT_FROM_WIN32(1062)
const ERROR_SERVICE_CANNOT_ACCEPT_CTRL_HR: i32 = -2147023835; // HRESULT_FROM_WIN32(1061)
const ERROR_SERVICE_ALREADY_RUNNING_HR: i32 = -2147023840; // HRESULT_FROM_WIN32(1056)

/// Windows Service start configuration mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceStartMode {
    Boot,
    System,
    Auto,
    Demand,
    Disabled,
}

impl ServiceStartMode {
    fn from_win32(val: SERVICE_START_TYPE) -> Option<Self> {
        match val {
            SERVICE_BOOT_START => Some(Self::Boot),
            SERVICE_SYSTEM_START => Some(Self::System),
            SERVICE_AUTO_START => Some(Self::Auto),
            SERVICE_DEMAND_START => Some(Self::Demand),
            SERVICE_DISABLED => Some(Self::Disabled),
            _ => None,
        }
    }

    fn to_win32(self) -> SERVICE_START_TYPE {
        match self {
            Self::Boot => SERVICE_BOOT_START,
            Self::System => SERVICE_SYSTEM_START,
            Self::Auto => SERVICE_AUTO_START,
            Self::Demand => SERVICE_DEMAND_START,
            Self::Disabled => SERVICE_DISABLED,
        }
    }
}

/// Declarative rule for managing a Windows service start mode reversibly via WinAPI SCM.
#[derive(Debug, Clone, Copy)]
pub struct ServiceRule {
    pub name: &'static str,
    pub apply_mode: ServiceStartMode,
    pub revert_mode: ServiceStartMode,
    pub stop_on_disable: bool,
}

impl ServiceRule {
    pub const fn disable(name: &'static str, revert_mode: ServiceStartMode) -> Self {
        Self {
            name,
            apply_mode: ServiceStartMode::Disabled,
            revert_mode,
            stop_on_disable: true,
        }
    }

    /// Returns `Ok(true)` if the service is already in `apply_mode` (or does not exist on this edition).
    pub fn is_applied(&self) -> Result<bool, TweakError> {
        match query_service_start_mode(self.name)? {
            Some(mode) => Ok(mode == self.apply_mode),
            None => Ok(true),
        }
    }

    pub fn apply(&self) -> Result<(), TweakError> {
        set_service_start_mode(self.name, self.apply_mode, self.stop_on_disable)
    }

    pub fn revert(&self) -> Result<(), TweakError> {
        set_service_start_mode(self.name, self.revert_mode, false)
    }
}

struct ScHandleGuard(SC_HANDLE);

impl Drop for ScHandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Handle was opened via OpenSCManagerW / OpenServiceW and is owned solely by this guard.
            let _ = unsafe { CloseServiceHandle(self.0) };
        }
    }
}

fn open_scm() -> Result<ScHandleGuard, TweakError> {
    // SAFETY: Null pointers connect to local machine's active ServicesActive database.
    let scm = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
        .map_err(|e| TweakError::Service {
            service: "<SCM>".to_string(),
            details: e.to_string(),
        })?;
    Ok(ScHandleGuard(scm))
}

fn open_service(
    scm: &ScHandleGuard,
    service_name: &str,
    access: u32,
) -> Result<Option<ScHandleGuard>, TweakError> {
    let wide_name = HSTRING::from(service_name);
    // SAFETY: `scm.0` is a valid SCM handle and `wide_name` is a null-terminated UTF-16 string.
    match unsafe { OpenServiceW(scm.0, &wide_name, access) } {
        Ok(handle) => Ok(Some(ScHandleGuard(handle))),
        Err(err) if err.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => Ok(None),
        Err(err) => Err(TweakError::Service {
            service: service_name.to_string(),
            details: err.to_string(),
        }),
    }
}

/// Checks whether a service is registered in Windows Service Control Manager.
pub fn service_exists(service_name: &str) -> Result<bool, TweakError> {
    let scm = open_scm()?;
    Ok(open_service(&scm, service_name, SERVICE_QUERY_STATUS)?.is_some())
}

/// Queries the current startup mode of a Windows service via WinAPI (`QueryServiceConfigW`).
/// Returns `Ok(None)` if the service does not exist on this edition/build.
pub fn query_service_start_mode(service_name: &str) -> Result<Option<ServiceStartMode>, TweakError> {
    let scm = open_scm()?;
    let Some(svc) = open_service(&scm, service_name, SERVICE_QUERY_CONFIG)? else {
        return Ok(None);
    };

    let mut needed = 0u32;
    // SAFETY: Query required buffer size first (`None`, `0`).
    let first = unsafe { QueryServiceConfigW(svc.0, None, 0, &mut needed) };
    if let Err(err) = first {
        if err.code().0 != ERROR_INSUFFICIENT_BUFFER_HR || needed == 0 {
            return Err(TweakError::Service {
                service: service_name.to_string(),
                details: err.to_string(),
            });
        }
    }

    let words = (needed as usize).div_ceil(std::mem::size_of::<u64>());
    let mut aligned_buf = vec![0u64; words];
    let byte_len = (aligned_buf.len() * std::mem::size_of::<u64>()) as u32;

    // SAFETY: `aligned_buf` is 8-byte aligned and sized >= `needed` bytes.
    unsafe {
        QueryServiceConfigW(
            svc.0,
            Some(aligned_buf.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>()),
            byte_len,
            &mut needed,
        )
    }
    .map_err(|e| TweakError::Service {
        service: service_name.to_string(),
        details: e.to_string(),
    })?;

    // SAFETY: `QueryServiceConfigW` succeeded and initialized `QUERY_SERVICE_CONFIGW` at the start of `aligned_buf`.
    let config = unsafe { &*(aligned_buf.as_ptr().cast::<QUERY_SERVICE_CONFIGW>()) };
    Ok(ServiceStartMode::from_win32(config.dwStartType))
}

/// Updates a Windows service startup mode via `ChangeServiceConfigW` and optionally stops it cleanly.
/// If the service does not exist on this edition/build, returns `Ok(())` without crashing.
pub fn set_service_start_mode(
    service_name: &str,
    mode: ServiceStartMode,
    stop_if_disabled: bool,
) -> Result<(), TweakError> {
    let scm = open_scm()?;
    let access = if stop_if_disabled && mode == ServiceStartMode::Disabled {
        SERVICE_QUERY_CONFIG | SERVICE_CHANGE_CONFIG | SERVICE_QUERY_STATUS | SERVICE_STOP
    } else {
        SERVICE_QUERY_CONFIG | SERVICE_CHANGE_CONFIG
    };

    let Some(svc) = open_service(&scm, service_name, access)? else {
        return Ok(());
    };

    // SAFETY: `SERVICE_NO_CHANGE` leaves all unrelated fields untouched while updating `dwStartType`.
    unsafe {
        ChangeServiceConfigW(
            svc.0,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            mode.to_win32(),
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
    }
    .map_err(|e| TweakError::Service {
        service: service_name.to_string(),
        details: e.to_string(),
    })?;

    if stop_if_disabled && mode == ServiceStartMode::Disabled {
        stop_service_best_effort(&svc, service_name);
    }

    Ok(())
}

fn stop_service_best_effort(svc: &ScHandleGuard, service_name: &str) {
    let mut status_proc = SERVICE_STATUS_PROCESS::default();
    let mut needed = 0u32;
    // SAFETY: `status_proc` is plain-old-data with exact size passed in slice.
    let status_slice = unsafe {
        std::slice::from_raw_parts_mut(
            (&mut status_proc as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
            std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
        )
    };

    // SAFETY: Valid `svc.0` handle with `SERVICE_QUERY_STATUS`.
    if unsafe { QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, Some(status_slice), &mut needed) }
        .is_ok()
        && status_proc.dwCurrentState == SERVICE_STOPPED
    {
        return;
    }

    let mut ctrl_status = SERVICE_STATUS::default();
    // SAFETY: Valid `svc.0` handle with `SERVICE_STOP`.
    if let Err(err) = unsafe { ControlService(svc.0, SERVICE_CONTROL_STOP, &mut ctrl_status) } {
        let code = err.code().0;
        if code == ERROR_SERVICE_NOT_ACTIVE_HR || code == ERROR_SERVICE_CANNOT_ACCEPT_CTRL_HR {
            return;
        }
        // Non-fatal: startup mode is already Disabled; service will not start on next boot.
        let _ = service_name;
        return;
    }

    // Briefly wait up to ~3 seconds for graceful stop so subsequent tweaks do not race.
    for _ in 0..30 {
        let mut cur = SERVICE_STATUS_PROCESS::default();
        let cur_slice = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut cur as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
            )
        };
        if unsafe { QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, Some(cur_slice), &mut needed) }
            .is_err()
            || cur.dwCurrentState == SERVICE_STOPPED
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Checks whether a service is currently running. Returns `Ok(false)` if stopped or absent.
pub fn is_service_running(service_name: &str) -> Result<bool, TweakError> {
    let scm = open_scm()?;
    let Some(svc) = open_service(&scm, service_name, SERVICE_QUERY_STATUS)? else {
        return Ok(false);
    };
    let mut status = SERVICE_STATUS_PROCESS::default();
    let mut needed = 0u32;
    let slice = unsafe {
        std::slice::from_raw_parts_mut(
            (&mut status as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
            std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
        )
    };
    unsafe { QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, Some(slice), &mut needed) }
        .map_err(|e| TweakError::Service {
            service: service_name.to_string(),
            details: e.to_string(),
        })?;
    Ok(status.dwCurrentState == SERVICE_RUNNING)
}

/// Stops a running Windows service via WinAPI SCM and waits briefly for `SERVICE_STOPPED`.
/// Returns `Ok(true)` if the service was running before stopping, `Ok(false)` if already stopped or missing.
pub fn stop_service(service_name: &str) -> Result<bool, TweakError> {
    let scm = open_scm()?;
    let Some(svc) = open_service(&scm, service_name, SERVICE_QUERY_STATUS | SERVICE_STOP)? else {
        return Ok(false);
    };

    let mut status = SERVICE_STATUS_PROCESS::default();
    let mut needed = 0u32;
    let slice = unsafe {
        std::slice::from_raw_parts_mut(
            (&mut status as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
            std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
        )
    };
    if unsafe { QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, Some(slice), &mut needed) }
        .is_ok()
        && status.dwCurrentState == SERVICE_STOPPED
    {
        return Ok(false);
    }

    let mut ctrl_status = SERVICE_STATUS::default();
    match unsafe { ControlService(svc.0, SERVICE_CONTROL_STOP, &mut ctrl_status) } {
        Ok(()) => {}
        Err(err)
            if err.code().0 == ERROR_SERVICE_NOT_ACTIVE_HR
                || err.code().0 == ERROR_SERVICE_CANNOT_ACCEPT_CTRL_HR =>
        {
            return Ok(false);
        }
        Err(err) => {
            return Err(TweakError::Service {
                service: service_name.to_string(),
                details: err.to_string(),
            });
        }
    }

    for _ in 0..80 {
        let mut cur = SERVICE_STATUS_PROCESS::default();
        let cur_slice = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut cur as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
            )
        };
        if unsafe { QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, Some(cur_slice), &mut needed) }
            .is_err()
            || cur.dwCurrentState == SERVICE_STOPPED
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    Ok(true)
}

/// Starts a Windows service via WinAPI SCM (no-op if already running or missing).
pub fn start_service(service_name: &str) -> Result<(), TweakError> {
    let scm = open_scm()?;
    let Some(svc) = open_service(&scm, service_name, SERVICE_QUERY_STATUS | SERVICE_START)? else {
        return Ok(());
    };

    match unsafe { StartServiceW(svc.0, None) } {
        Ok(()) => Ok(()),
        Err(err) if err.code().0 == ERROR_SERVICE_ALREADY_RUNNING_HR => Ok(()),
        Err(err) => Err(TweakError::Service {
            service: service_name.to_string(),
            details: err.to_string(),
        }),
    }
}
