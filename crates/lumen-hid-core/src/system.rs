//! System hardware identification (BIOS manufacturer and product name).
//!
//! Intentionally excludes Windows usernames and computer hostnames.

#[cfg(windows)]
pub fn read_system_bios_info() -> (Option<String>, Option<String>) {
    (
        read_hklm_string(r"HARDWARE\DESCRIPTION\System\BIOS", "SystemManufacturer"),
        read_hklm_string(r"HARDWARE\DESCRIPTION\System\BIOS", "SystemProductName"),
    )
}

#[cfg(windows)]
fn read_hklm_string(subkey: &str, value: &str) -> Option<String> {
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ,
    };

    let subkey_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value_w: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            windows::core::PCWSTR(subkey_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
    };
    if status.is_err() {
        return None;
    }

    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    let mut reg_type = REG_SZ;
    let res = unsafe {
        RegQueryValueExW(
            hkey,
            windows::core::PCWSTR(value_w.as_ptr()),
            None,
            Some(&mut reg_type as *mut _),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut size),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }

    if res.is_err() || size < 2 {
        return None;
    }
    let len = (size as usize / 2).min(buf.len());
    let s = String::from_utf16_lossy(&buf[..len]);
    let trimmed = s.trim_end_matches('\0').trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(not(windows))]
pub fn read_system_bios_info() -> (Option<String>, Option<String>) {
    (None, None)
}
