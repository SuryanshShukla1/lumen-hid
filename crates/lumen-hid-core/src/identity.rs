//! Normalized device identity, fingerprinting, and privacy-safe path sanitization.

use lumen_hid_schema::DeviceIdentity;

/// Formats a 16-bit USB/HID ID as uppercase `0xXXXX`.
pub fn format_hex_u16(value: u16) -> String {
    format!("0x{value:04X}")
}

/// Builds a deterministic, privacy-safe device fingerprint from bus-stable fields.
pub fn device_fingerprint(
    vid: u16,
    pid: u16,
    interface_number: i32,
    usage_page: u16,
    usage: u16,
) -> String {
    format!("{vid:04x}:{pid:04x}:if{interface_number}:{usage_page:04x}:{usage:04x}")
}

/// Constructs a normalized [`DeviceIdentity`].
pub fn build_identity(
    vid: u16,
    pid: u16,
    interface_number: i32,
    usage_page: u16,
    usage: u16,
    release_number: u16,
) -> DeviceIdentity {
    DeviceIdentity {
        fingerprint: device_fingerprint(vid, pid, interface_number, usage_page, usage),
        vid: format_hex_u16(vid),
        pid: format_hex_u16(pid),
        vid_num: vid,
        pid_num: pid,
        interface_number,
        usage_page: format_hex_u16(usage_page),
        usage: format_hex_u16(usage),
        usage_page_num: usage_page,
        usage_num: usage,
        release_number,
    }
}

/// Sanitizes a raw OS HID device path before writing it to a shareable report.
///
/// On Windows, paths look like:
/// `\\?\HID#VID_048D&PID_C693&MI_01#7&1234abcd&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}`
/// We strip the `\\?\` prefix, redact the per-machine PnP instance segment,
/// and keep the hardware ID (`HID#VID_...&MI_...`) + device class GUID.
pub fn sanitize_device_path(raw: &str) -> String {
    let trimmed = raw.strip_prefix(r"\\?\").unwrap_or(raw);
    let parts: Vec<&str> = trimmed.split('#').collect();
    if parts.len() >= 4 {
        // parts[0] = "HID", parts[1] = "VID_...&PID_...", parts[2] = instance id, parts[3] = "{class-guid}"
        return format!("{}#{}#<redacted>#{}", parts[0], parts[1], parts[3]);
    }
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_is_deterministic() {
        assert_eq!(
            device_fingerprint(0x048D, 0xC693, 1, 0xFF89, 0x00CC),
            "048d:c693:if1:ff89:00cc"
        );
    }

    #[test]
    fn sanitizes_windows_hid_instance_segment() {
        let raw = r"\\?\HID#VID_048D&PID_C693&MI_01#7&2a91b4c&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        let clean = sanitize_device_path(raw);
        assert_eq!(
            clean,
            "HID#VID_048D&PID_C693&MI_01#<redacted>#{4d1e55b2-f16f-11cf-88cb-001111000030}"
        );
        assert!(!clean.contains("2a91b4c"));
    }
}
