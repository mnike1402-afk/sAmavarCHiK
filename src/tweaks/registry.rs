use crate::error::TweakError;
use std::io;
use winreg::enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::{HKEY, RegKey, RegValue};

/// Windows Registry root hive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegHive {
    Hklm,
    Hkcu,
    Hkcr,
}

impl RegHive {
    pub fn as_hkey(self) -> HKEY {
        match self {
            Self::Hklm => HKEY_LOCAL_MACHINE,
            Self::Hkcu => HKEY_CURRENT_USER,
            Self::Hkcr => HKEY_CLASSES_ROOT,
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Hklm => "HKLM",
            Self::Hkcu => "HKCU",
            Self::Hkcr => "HKCR",
        }
    }
}

/// Strongly typed Windows Registry value payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegData {
    Dword(u32),
    Qword(u64),
    Sz(&'static str),
    Binary(&'static [u8]),
}

/// Declarative apply/revert operation for a single registry value or subkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegOp {
    /// Creates the subkey if missing and writes the given value.
    Set(RegData),
    /// Deletes the named value (no-op if already absent).
    DeleteValue,
    /// Deletes the entire subkey recursively (used for CLSID overrides like Win11 classic menu).
    DeleteKeyTree,
}

/// Single declarative, idempotent registry rule supporting live inspection (`is_applied`), `apply`, and `revert`.
#[derive(Debug, Clone)]
pub struct RegRule {
    pub hive: RegHive,
    pub path: &'static str,
    pub name: &'static str,
    pub apply_op: RegOp,
    pub revert_op: RegOp,
}

impl RegRule {
    pub const fn set_dword(
        hive: RegHive,
        path: &'static str,
        name: &'static str,
        apply_val: u32,
        revert_val: u32,
    ) -> Self {
        Self {
            hive,
            path,
            name,
            apply_op: RegOp::Set(RegData::Dword(apply_val)),
            revert_op: RegOp::Set(RegData::Dword(revert_val)),
        }
    }

    pub const fn policy_dword(
        hive: RegHive,
        path: &'static str,
        name: &'static str,
        apply_val: u32,
    ) -> Self {
        Self {
            hive,
            path,
            name,
            apply_op: RegOp::Set(RegData::Dword(apply_val)),
            revert_op: RegOp::DeleteValue,
        }
    }

    pub const fn set_sz(
        hive: RegHive,
        path: &'static str,
        name: &'static str,
        apply_val: &'static str,
        revert_val: &'static str,
    ) -> Self {
        Self {
            hive,
            path,
            name,
            apply_op: RegOp::Set(RegData::Sz(apply_val)),
            revert_op: RegOp::Set(RegData::Sz(revert_val)),
        }
    }

    pub const fn set_binary(
        hive: RegHive,
        path: &'static str,
        name: &'static str,
        apply_val: &'static [u8],
        revert_val: &'static [u8],
    ) -> Self {
        Self {
            hive,
            path,
            name,
            apply_op: RegOp::Set(RegData::Binary(apply_val)),
            revert_op: RegOp::Set(RegData::Binary(revert_val)),
        }
    }

    fn full_label(&self) -> String {
        if self.name.is_empty() {
            format!("{}\\{}\\(Default)", self.hive.prefix(), self.path)
        } else {
            format!("{}\\{}\\{}", self.hive.prefix(), self.path, self.name)
        }
    }

    /// Checks live registry state against `apply_op`.
    pub fn is_applied(&self) -> Result<bool, TweakError> {
        match &self.apply_op {
            RegOp::Set(expected) => match read_raw_value(self.hive, self.path, self.name) {
                Ok(Some(val)) => Ok(reg_value_matches(&val, expected)),
                Ok(None) => Ok(false),
                Err(err) => Err(TweakError::Registry {
                    path: self.full_label(),
                    details: err.to_string(),
                }),
            },
            RegOp::DeleteValue => match read_raw_value(self.hive, self.path, self.name) {
                Ok(Some(_)) => Ok(false),
                Ok(None) => Ok(true),
                Err(err) => Err(TweakError::Registry {
                    path: self.full_label(),
                    details: err.to_string(),
                }),
            },
            RegOp::DeleteKeyTree => Ok(!key_exists(self.hive, self.path)),
        }
    }

    /// Executes `apply_op` cleanly and idempotently.
    pub fn apply(&self) -> Result<(), TweakError> {
        self.execute_op(&self.apply_op)
    }

    /// Executes `revert_op` cleanly and idempotently.
    pub fn revert(&self) -> Result<(), TweakError> {
        self.execute_op(&self.revert_op)
    }

    fn execute_op(&self, op: &RegOp) -> Result<(), TweakError> {
        match op {
            RegOp::Set(data) => write_data(self.hive, self.path, self.name, data).map_err(|e| {
                TweakError::Registry {
                    path: self.full_label(),
                    details: e.to_string(),
                }
            }),
            RegOp::DeleteValue => delete_value(self.hive, self.path, self.name).map_err(|e| {
                TweakError::Registry {
                    path: self.full_label(),
                    details: e.to_string(),
                }
            }),
            RegOp::DeleteKeyTree => delete_key_tree(self.hive, self.path).map_err(|e| {
                TweakError::Registry {
                    path: self.full_label(),
                    details: e.to_string(),
                }
            }),
        }
    }
}

pub fn key_exists(hive: RegHive, path: &str) -> bool {
    RegKey::predef(hive.as_hkey())
        .open_subkey_with_flags(path, KEY_READ)
        .is_ok()
}

pub fn read_dword(hive: RegHive, path: &str, name: &str) -> io::Result<Option<u32>> {
    let root = RegKey::predef(hive.as_hkey());
    let key = match root.open_subkey_with_flags(path, KEY_READ) {
        Ok(k) => k,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match key.get_value::<u32, _>(name) {
        Ok(val) => Ok(Some(val)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn read_string(hive: RegHive, path: &str, name: &str) -> io::Result<Option<String>> {
    let root = RegKey::predef(hive.as_hkey());
    let key = match root.open_subkey_with_flags(path, KEY_READ) {
        Ok(k) => k,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match key.get_value::<String, _>(name) {
        Ok(val) => Ok(Some(val)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write_dword(hive: RegHive, path: &str, name: &str, value: u32) -> io::Result<()> {
    let (key, _) = RegKey::predef(hive.as_hkey()).create_subkey_with_flags(path, KEY_WRITE)?;
    key.set_value(name, &value)
}

pub fn delete_value(hive: RegHive, path: &str, name: &str) -> io::Result<()> {
    let root = RegKey::predef(hive.as_hkey());
    let key = match root.open_subkey_with_flags(path, KEY_WRITE) {
        Ok(k) => k,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

pub fn delete_key_tree(hive: RegHive, path: &str) -> io::Result<()> {
    let root = RegKey::predef(hive.as_hkey());
    match root.delete_subkey_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn read_raw_value(hive: RegHive, path: &str, name: &str) -> io::Result<Option<RegValue>> {
    let root = RegKey::predef(hive.as_hkey());
    let key = match root.open_subkey_with_flags(path, KEY_READ) {
        Ok(k) => k,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match key.get_raw_value(name) {
        Ok(val) => Ok(Some(val)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn write_data(hive: RegHive, path: &str, name: &str, data: &RegData) -> io::Result<()> {
    let (key, _) = RegKey::predef(hive.as_hkey()).create_subkey_with_flags(path, KEY_WRITE)?;
    match data {
        RegData::Dword(v) => key.set_value(name, v),
        RegData::Qword(v) => key.set_value(name, v),
        RegData::Sz(v) => key.set_value(name, v),
        RegData::Binary(bytes) => {
            let val = RegValue {
                vtype: winreg::enums::REG_BINARY,
                bytes: bytes.to_vec(),
            };
            key.set_raw_value(name, &val)
        }
    }
}

fn reg_value_matches(actual: &RegValue, expected: &RegData) -> bool {
    match expected {
        RegData::Dword(v) => {
            actual.bytes.len() == 4
                && u32::from_le_bytes([
                    actual.bytes[0],
                    actual.bytes[1],
                    actual.bytes[2],
                    actual.bytes[3],
                ]) == *v
        }
        RegData::Qword(v) => {
            actual.bytes.len() == 8
                && u64::from_le_bytes([
                    actual.bytes[0],
                    actual.bytes[1],
                    actual.bytes[2],
                    actual.bytes[3],
                    actual.bytes[4],
                    actual.bytes[5],
                    actual.bytes[6],
                    actual.bytes[7],
                ]) == *v
        }
        RegData::Sz(expected_str) => {
            decode_utf16_reg_sz(&actual.bytes).as_deref() == Some(*expected_str)
        }
        RegData::Binary(expected_bytes) => actual.bytes.as_slice() == *expected_bytes,
    }
}

fn decode_utf16_reg_sz(bytes: &[u8]) -> Option<String> {
    if bytes.len() % 2 != 0 {
        return None;
    }
    let mut units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    while units.last() == Some(&0) {
        units.pop();
    }
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reg_value_matching_handles_dword_sz_and_binary() {
        let dword = RegValue {
            vtype: winreg::enums::REG_DWORD,
            bytes: 1u32.to_le_bytes().to_vec(),
        };
        assert!(reg_value_matches(&dword, &RegData::Dword(1)));
        assert!(!reg_value_matches(&dword, &RegData::Dword(0)));

        let mut wide = "506".encode_utf16().collect::<Vec<u16>>();
        wide.push(0);
        let sz_bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();
        let sz = RegValue {
            vtype: winreg::enums::REG_SZ,
            bytes: sz_bytes,
        };
        assert!(reg_value_matches(&sz, &RegData::Sz("506")));
        assert!(!reg_value_matches(&sz, &RegData::Sz("510")));

        let bin = RegValue {
            vtype: winreg::enums::REG_BINARY,
            bytes: vec![0x03, 0x00, 0x00, 0x00],
        };
        assert!(reg_value_matches(&bin, &RegData::Binary(&[0x03, 0x00, 0x00, 0x00])));
    }
}
