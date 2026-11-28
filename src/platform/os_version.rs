use crate::core::i18n::{Language, LocalizedText};
use crate::error::SystemError;
use serde::{Deserialize, Serialize};
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use winreg::RegKey;
use winreg::enums::HKEY_LOCAL_MACHINE;

/// Minimum supported Windows 10 build (1507 / RTM).
pub const WIN10_MIN_BUILD: u32 = 10240;
/// Minimum Windows 11 build (21H2).
pub const WIN11_MIN_BUILD: u32 = 22000;
/// Windows 11 24H2 build threshold.
pub const WIN11_24H2_BUILD: u32 = 26100;

const CURRENT_VERSION_REG_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

/// High-level Windows generation detected by true kernel version and build number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OsGeneration {
    /// Windows 7, 8, 8.1, or pre-RTM builds where modern tweaks are softly disabled.
    LegacyUnsupported,
    /// Windows 10 (builds 10240..21999).
    Windows10,
    /// Windows 11 (builds >= 22000, major == 10).
    Windows11,
    /// Hypothetical future Windows major version (> 10).
    FutureWindows,
}

impl OsGeneration {
    /// Returns true when the OS is Windows 10, Windows 11, or a newer future generation.
    pub fn is_supported_os(self) -> bool {
        !matches!(self, Self::LegacyUnsupported)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::LegacyUnsupported => "Legacy Windows (Unsupported)",
            Self::Windows10 => "Windows 10",
            Self::Windows11 => "Windows 11",
            Self::FutureWindows => "Windows (Future)",
        }
    }
}

/// Accurate Windows OS metadata retrieved via `ntdll!RtlGetVersion` and the registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsVersion {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub ubr: u32,
    pub display_version: String,
    pub edition: String,
    pub generation: OsGeneration,
}

impl WindowsVersion {
    /// Queries the live operating system using `RtlGetVersion` (never spoofed by compatibility shims)
    /// and enriches it with `DisplayVersion`, `EditionID`, and `UBR` from the registry.
    pub fn detect() -> Result<Self, SystemError> {
        let mut info = OSVERSIONINFOW {
            dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };

        // SAFETY: `info` has `dwOSVersionInfoSize` initialized to the exact struct size and points to valid stack memory.
        let status = unsafe { RtlGetVersion(&mut info) };
        if status.0 < 0 {
            return Err(SystemError::OsVersionQueryFailed(status.0 as u32));
        }

        let (ubr, display_version, edition) = read_registry_version_metadata();
        Ok(Self::from_parts(
            info.dwMajorVersion,
            info.dwMinorVersion,
            info.dwBuildNumber,
            ubr,
            display_version,
            edition,
        ))
    }

    /// Constructs a [`WindowsVersion`] deterministically from raw parts (useful for testing and diagnostics).
    pub fn from_parts(
        major: u32,
        minor: u32,
        build: u32,
        ubr: u32,
        display_version: impl Into<String>,
        edition: impl Into<String>,
    ) -> Self {
        let generation = classify_generation(major, minor, build);
        Self {
            major,
            minor,
            build,
            ubr,
            display_version: display_version.into(),
            edition: edition.into(),
            generation,
        }
    }

    /// Returns true if the OS is Windows 10 or Windows 11 (or newer).
    pub fn is_supported(&self) -> bool {
        self.generation.is_supported_os()
    }

    /// Returns true specifically for Windows 11 (build >= 22000) or newer major versions.
    pub fn is_windows_11_or_newer(&self) -> bool {
        matches!(self.generation, OsGeneration::Windows11 | OsGeneration::FutureWindows)
    }

    /// Human-readable OS summary, e.g. `"Windows 11 Pro 24H2 (Build 26100.2033)"`.
    pub fn summary(&self) -> String {
        let mut parts = vec![self.generation.display_name().to_string()];
        if !self.edition.is_empty() {
            parts.push(self.edition.clone());
        }
        if !self.display_version.is_empty() {
            parts.push(self.display_version.clone());
        }
        if self.ubr > 0 {
            format!("{} (Build {}.{})", parts.join(" "), self.build, self.ubr)
        } else {
            format!("{} (Build {})", parts.join(" "), self.build)
        }
    }
}

fn classify_generation(major: u32, minor: u32, build: u32) -> OsGeneration {
    if major > 10 {
        OsGeneration::FutureWindows
    } else if major == 10 && minor == 0 {
        if build >= WIN11_MIN_BUILD {
            OsGeneration::Windows11
        } else if build >= WIN10_MIN_BUILD {
            OsGeneration::Windows10
        } else {
            OsGeneration::LegacyUnsupported
        }
    } else {
        OsGeneration::LegacyUnsupported
    }
}

fn read_registry_version_metadata() -> (u32, String, String) {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey(CURRENT_VERSION_REG_PATH) else {
        return (0, String::new(), String::new());
    };

    let ubr: u32 = key.get_value("UBR").unwrap_or(0);
    let display_version: String = key
        .get_value::<String, _>("DisplayVersion")
        .or_else(|_| key.get_value("ReleaseId"))
        .unwrap_or_default();
    let edition: String = key.get_value("EditionID").unwrap_or_default();

    (ubr, display_version, edition)
}

/// Build compatibility rule for tweaks so Windows 11-only tweaks never break Windows 10
/// and legacy OS versions (7 / 8.1) disable unsupported tweaks smoothly without crashing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildConstraint {
    /// Supported on all modern Windows 10 & Windows 11 builds (`>= 10240`).
    AllModernWindows,
    /// Supported only on Windows 10 builds (`10240..22000`).
    Windows10Only,
    /// Supported only on Windows 11 (`>= 22000`).
    Windows11Only,
    /// Supported on a custom inclusive build range (`min..=max`).
    Range {
        min_build: u32,
        max_build: Option<u32>,
    },
}

impl BuildConstraint {
    /// Evaluates whether the constraint is satisfied for a raw build number.
    pub fn matches_build(self, os_build: u32) -> bool {
        if os_build < WIN10_MIN_BUILD {
            return false;
        }
        match self {
            Self::AllModernWindows => os_build >= WIN10_MIN_BUILD,
            Self::Windows10Only => (WIN10_MIN_BUILD..WIN11_MIN_BUILD).contains(&os_build),
            Self::Windows11Only => os_build >= WIN11_MIN_BUILD,
            Self::Range {
                min_build,
                max_build,
            } => {
                os_build >= min_build && max_build.is_none_or(|max| os_build <= max)
            }
        }
    }

    /// Evaluates against a full [`WindowsVersion`], checking both major/minor generation and build number.
    pub fn matches_os(self, os: &WindowsVersion) -> bool {
        os.is_supported() && self.matches_build(os.build)
    }

    /// Returns a friendly localized reason when the constraint is not met.
    pub fn unsupported_reason(self, os_build: u32, lang: Language) -> Option<String> {
        if self.matches_build(os_build) {
            return None;
        }
        if os_build < WIN10_MIN_BUILD {
            return Some(
                LocalizedText::new(
                    "Требуется Windows 10 или Windows 11",
                    "Requires Windows 10 or Windows 11",
                )
                .get(lang)
                .to_string(),
            );
        }
        match self {
            Self::Windows11Only => Some(
                LocalizedText::new(
                    "Доступно только в Windows 11 (сборка 22000+)",
                    "Only available on Windows 11 (build 22000+)",
                )
                .get(lang)
                .to_string(),
            ),
            Self::Windows10Only => Some(
                LocalizedText::new(
                    "Доступно только в Windows 10",
                    "Only available on Windows 10",
                )
                .get(lang)
                .to_string(),
            ),
            Self::AllModernWindows => Some(
                LocalizedText::new(
                    "Не поддерживается на этой версии Windows",
                    "Unsupported on this Windows version",
                )
                .get(lang)
                .to_string(),
            ),
            Self::Range {
                min_build,
                max_build,
            } => Some(match (lang, max_build) {
                (Language::Ru, Some(max)) => {
                    format!("Требуется сборка Windows {min_build}–{max}")
                }
                (Language::Ru, None) => format!("Требуется сборка Windows {min_build}+"),
                (Language::En, Some(max)) => format!("Requires Windows build {min_build}–{max}"),
                (Language::En, None) => format!("Requires Windows build {min_build}+"),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_windows_generations_accurately() {
        let win7 = WindowsVersion::from_parts(6, 1, 7601, 0, "", "Ultimate");
        assert_eq!(win7.generation, OsGeneration::LegacyUnsupported);
        assert!(!win7.is_supported());

        let win81 = WindowsVersion::from_parts(6, 3, 9600, 0, "", "Professional");
        assert_eq!(win81.generation, OsGeneration::LegacyUnsupported);
        assert!(!win81.is_supported());

        let win10 = WindowsVersion::from_parts(10, 0, 19045, 5011, "22H2", "Professional");
        assert_eq!(win10.generation, OsGeneration::Windows10);
        assert!(win10.is_supported());
        assert!(!win10.is_windows_11_or_newer());

        let win11 = WindowsVersion::from_parts(10, 0, 26100, 2033, "24H2", "Professional");
        assert_eq!(win11.generation, OsGeneration::Windows11);
        assert!(win11.is_supported());
        assert!(win11.is_windows_11_or_newer());
    }

    #[test]
    fn build_constraints_gate_win10_win11_and_legacy_softly() {
        assert!(!BuildConstraint::AllModernWindows.matches_build(7601));
        assert!(BuildConstraint::AllModernWindows.matches_build(19045));
        assert!(BuildConstraint::AllModernWindows.matches_build(22631));

        assert!(!BuildConstraint::Windows11Only.matches_build(19045));
        assert!(BuildConstraint::Windows11Only.matches_build(22000));
        assert!(BuildConstraint::Windows11Only.matches_build(26100));

        assert!(BuildConstraint::Windows10Only.matches_build(19045));
        assert!(!BuildConstraint::Windows10Only.matches_build(22000));

        let custom = BuildConstraint::Range {
            min_build: 22621,
            max_build: Some(26100),
        };
        assert!(!custom.matches_build(22000));
        assert!(custom.matches_build(22631));
        assert!(custom.matches_build(26100));
        assert!(!custom.matches_build(26200));
    }
}
