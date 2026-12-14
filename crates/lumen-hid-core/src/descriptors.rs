//! Passive HID capability & string inspection via Windows HID APIs.
//!
//! Uses `CreateFileW` with `0` desired access (metadata query only) followed by
//! `HidD_GetPreparsedData`, `HidP_GetCaps`, `HidD_GetManufacturerString`, and
//! `HidD_GetProductString`.
//!
//! # Limitations
//! Windows user-mode HID APIs (`hid.dll`) expose parsed collection capabilities
//! (`HIDP_CAPS`) rather than the raw HID report descriptor byte stream. This
//! module never fabricates raw descriptor bytes or report IDs, and never sends
//! output or feature reports to devices.

use lumen_hid_schema::HidReportCapabilities;

/// Optional extra metadata retrieved directly from the Windows HID driver.
#[derive(Debug, Clone, Default)]
pub struct HidMetadataInspection {
    pub report_caps: Option<HidReportCapabilities>,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub warning: Option<String>,
}

#[cfg(windows)]
pub fn inspect_hid_metadata(device_path: &str) -> HidMetadataInspection {
    use std::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::Devices::HumanInterfaceDevice::{
        HidD_FreePreparsedData, HidD_GetManufacturerString, HidD_GetPreparsedData,
        HidD_GetProductString, HidP_GetCaps, HIDP_CAPS, PHIDP_PREPARSED_DATA,
    };
    use windows::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let wide_path: Vec<u16> = device_path
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // Desired access = 0 queries metadata only, avoiding sharing conflicts with
    // exclusive-use keyboards/mice.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide_path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    };

    let Ok(handle) = handle else {
        return HidMetadataInspection {
            warning: Some("CreateFileW metadata open failed".to_string()),
            ..Default::default()
        };
    };

    if handle == INVALID_HANDLE_VALUE {
        return HidMetadataInspection {
            warning: Some("Invalid handle returned for HID metadata".to_string()),
            ..Default::default()
        };
    }

    let mut result = HidMetadataInspection::default();

    let mut preparsed = PHIDP_PREPARSED_DATA::default();
    let got_preparsed = unsafe { HidD_GetPreparsedData(handle, &mut preparsed) };
    if got_preparsed && preparsed.0 != 0 {
        let mut caps = HIDP_CAPS::default();
        let status = unsafe { HidP_GetCaps(preparsed, &mut caps) };
        if status.is_ok() {
            result.report_caps = Some(HidReportCapabilities {
                input_report_byte_length: caps.InputReportByteLength,
                output_report_byte_length: caps.OutputReportByteLength,
                feature_report_byte_length: caps.FeatureReportByteLength,
                number_link_collection_nodes: caps.NumberLinkCollectionNodes,
                number_input_button_caps: caps.NumberInputButtonCaps,
                number_input_value_caps: caps.NumberInputValueCaps,
                number_output_button_caps: caps.NumberOutputButtonCaps,
                number_output_value_caps: caps.NumberOutputValueCaps,
                number_feature_button_caps: caps.NumberFeatureButtonCaps,
                number_feature_value_caps: caps.NumberFeatureValueCaps,
            });
        }
        unsafe {
            let _ = HidD_FreePreparsedData(preparsed);
        }
    }

    let mut str_buf = [0u16; 128];
    let byte_len = (str_buf.len() * 2) as u32;
    if unsafe { HidD_GetManufacturerString(handle, str_buf.as_mut_ptr() as *mut c_void, byte_len) }
    {
        result.manufacturer = utf16_z_to_string(&str_buf);
    }

    str_buf.fill(0);
    if unsafe { HidD_GetProductString(handle, str_buf.as_mut_ptr() as *mut c_void, byte_len) } {
        result.product = utf16_z_to_string(&str_buf);
    }

    unsafe {
        let _ = CloseHandle(handle);
    }

    result
}

#[cfg(windows)]
fn utf16_z_to_string(buf: &[u16]) -> Option<String> {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let s = String::from_utf16_lossy(&buf[..end]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(not(windows))]
pub fn inspect_hid_metadata(_device_path: &str) -> HidMetadataInspection {
    HidMetadataInspection::default()
}
