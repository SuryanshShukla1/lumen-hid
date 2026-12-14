//! HID enumeration, RGB candidate classification, and target device lookup.

use std::ffi::CString;

use hidapi::HidApi;
use lumen_hid_schema::{DiscoveryWarning, HidDeviceSummary};

use crate::descriptors::inspect_hid_metadata;
use crate::identity::{device_fingerprint, format_hex_u16, sanitize_device_path};

/// Result of enumerating all HID interfaces on the host.
#[derive(Debug, Default)]
pub struct EnumerationOutput {
    pub devices: Vec<HidDeviceSummary>,
    pub warnings: Vec<DiscoveryWarning>,
    pub error: Option<String>,
}

/// Classifies whether an enumerated HID interface is a likely RGB lighting target.
pub fn classify_rgb_candidate(
    vid: u16,
    usage_page: u16,
    product: Option<&str>,
) -> (bool, Option<String>) {
    if usage_page == 0x0059 {
        return (
            true,
            Some("HID Lighting & Illumination (LampArray / 0x0059)".into()),
        );
    }

    let vendor_tag = match vid {
        0x048D => Some("ITE Tech (Lenovo LOQ/Legion RGB)"),
        0x17EF => Some("Lenovo"),
        0x1462 => Some("MSI"),
        0x1038 => Some("SteelSeries (MSI laptop keyboards)"),
        0x04F2 => Some("Chicony (OEM laptop keyboard)"),
        0x0D62 => Some("Darfon (OEM laptop keyboard)"),
        _ => None,
    };

    if let Some(vname) = vendor_tag {
        if usage_page >= 0xFF00 {
            return (
                true,
                Some(format!(
                    "{vname} vendor-defined HID page (0x{usage_page:04X})"
                )),
            );
        }
        return (
            true,
            Some(format!(
                "{vname} HID interface (usage page 0x{usage_page:04X})"
            )),
        );
    }

    if let Some(p) = product {
        let low = p.to_lowercase();
        if low.contains("rgb")
            || low.contains("mystic")
            || low.contains("ite")
            || low.contains("backlight")
            || low.contains("lamp")
        {
            return (true, Some(format!("Product name match: {p}")));
        }
    }

    (false, None)
}

/// Enumerates all HID interfaces passively, sanitizes paths, and optionally
/// inspects parsed Windows HID report capabilities (`HidP_GetCaps`).
pub fn enumerate_hid_devices(
    inspect_capabilities: bool,
    include_serials: bool,
) -> EnumerationOutput {
    let mut out = EnumerationOutput::default();

    let api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            out.error = Some(e.to_string());
            return out;
        }
    };

    for dev in api.device_list() {
        let vid_num = dev.vendor_id();
        let pid_num = dev.product_id();
        let interface_number = dev.interface_number();
        let usage_page_num = dev.usage_page();
        let usage_num = dev.usage();
        let raw_path = dev.path().to_string_lossy();
        let fingerprint = device_fingerprint(
            vid_num,
            pid_num,
            interface_number,
            usage_page_num,
            usage_num,
        );

        let mut manufacturer = dev.manufacturer_string().map(|s| s.to_string());
        let mut product = dev.product_string().map(|s| s.to_string());
        let mut report_caps = None;

        if inspect_capabilities {
            let meta = inspect_hid_metadata(&raw_path);
            if manufacturer.is_none() {
                manufacturer = meta.manufacturer;
            }
            if product.is_none() {
                product = meta.product;
            }
            report_caps = meta.report_caps;
            if let Some(msg) = meta.warning {
                out.warnings.push(DiscoveryWarning {
                    code: "HID_METADATA_PARTIAL".to_string(),
                    message: msg,
                    device_fingerprint: Some(fingerprint.clone()),
                });
            }
        }

        let (likely_rgb_candidate, candidate_reason) =
            classify_rgb_candidate(vid_num, usage_page_num, product.as_deref());

        let serial_number = if include_serials {
            dev.serial_number().map(|s| s.to_string())
        } else {
            None
        };

        out.devices.push(HidDeviceSummary {
            vid: format_hex_u16(vid_num),
            pid: format_hex_u16(pid_num),
            vid_num,
            pid_num,
            interface_number,
            usage_page: format_hex_u16(usage_page_num),
            usage: format_hex_u16(usage_num),
            usage_page_num,
            usage_num,
            release_number: dev.release_number(),
            manufacturer,
            product,
            serial_number,
            path: sanitize_device_path(&raw_path),
            likely_rgb_candidate,
            candidate_reason,
            fingerprint: Some(fingerprint),
            report_caps,
        });
    }

    // Sort likely RGB candidates first, then by VID/PID/interface
    out.devices.sort_by(|a, b| {
        b.likely_rgb_candidate
            .cmp(&a.likely_rgb_candidate)
            .then_with(|| a.vid_num.cmp(&b.vid_num))
            .then_with(|| a.pid_num.cmp(&b.pid_num))
            .then_with(|| a.interface_number.cmp(&b.interface_number))
    });

    out
}

/// Returns raw OS HID device paths matching `(vid, pid)` and an optional
/// `interface_number`, for application-layer drivers opening a known device.
pub fn find_hid_device_paths(
    vid: u16,
    pid: u16,
    interface_number: Option<i32>,
) -> Result<Vec<CString>, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let paths = api
        .device_list()
        .filter(|info| {
            info.vendor_id() == vid
                && info.product_id() == pid
                && interface_number.map_or(true, |iface| info.interface_number() == iface)
        })
        .map(|info| info.path().to_owned())
        .collect();
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_lamp_array_usage_page() {
        let (ok, reason) = classify_rgb_candidate(0x1234, 0x0059, None);
        assert!(ok);
        assert!(reason.unwrap().contains("0x0059"));
    }

    #[test]
    fn classifies_ite_vendor_page() {
        let (ok, reason) = classify_rgb_candidate(0x048D, 0xFF89, None);
        assert!(ok);
        assert!(reason.unwrap().contains("ITE Tech"));
    }

    #[test]
    fn ignores_standard_mouse() {
        let (ok, reason) = classify_rgb_candidate(0x046D, 0x0001, Some("USB Optical Mouse"));
        assert!(!ok);
        assert!(reason.is_none());
    }
}
