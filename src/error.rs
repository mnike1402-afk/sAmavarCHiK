use thiserror::Error;

/// Core system-level errors returned by OS, elevation, and Windows API helpers.
#[derive(Debug, Error)]
pub enum SystemError {
    #[error("Failed to query Windows version via RtlGetVersion (NTSTATUS: 0x{0:08X})")]
    OsVersionQueryFailed(u32),

    #[error("Failed to query process elevation token: {0}")]
    ElevationQueryFailed(String),

    #[error("Administrator privileges are required to perform this operation")]
    AdministratorRequired,

    #[error("External command `{command}` failed (exit code {code:?}): {stderr}")]
    CommandFailed {
        command: String,
        code: Option<i32>,
        stderr: String,
    },

    #[error("I/O error during `{action}`: {source}")]
    Io {
        action: &'static str,
        #[source]
        source: std::io::Error,
    },
}

/// Errors produced when inspecting, applying, or reverting tweaks.
#[derive(Debug, Error)]
pub enum TweakError {
    #[error("Tweak `{id}` is not supported on Windows build {build}")]
    UnsupportedBuild { id: &'static str, build: u32 },

    #[error("Registry error on `{path}`: {details}")]
    Registry { path: String, details: String },

    #[error("Windows service error on `{service}`: {details}")]
    Service { service: String, details: String },

    #[error("AppX package operation failed for `{package}`: {details}")]
    AppX { package: String, details: String },

    #[error("Power/system configuration failed: {0}")]
    Configuration(String),
}

/// Errors produced by Winget bootstrap, package discovery, or installation.
#[derive(Debug, Error)]
pub enum WingetError {
    #[error("winget.exe is not installed or unavailable on PATH")]
    NotInstalled,

    #[error("Failed to install or repair winget: {0}")]
    BootstrapFailed(String),

    #[error("Failed to install package `{package_id}`: {details}")]
    InstallFailed { package_id: String, details: String },
}
