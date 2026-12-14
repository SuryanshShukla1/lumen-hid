//! High-level passive hardware discovery orchestrator.

use std::time::{SystemTime, UNIX_EPOCH};

use lumen_hid_schema::{CollectionStatus, HidDiagnosticReport, SystemInfo, CURRENT_SCHEMA_VERSION};

use crate::enumeration::enumerate_hid_devices;
use crate::lamp_array::collect_lamp_arrays;
use crate::system::read_system_bios_info;

/// Options controlling a passive hardware discovery pass.
#[derive(Debug, Clone)]
pub struct DiscoveryOptions {
    pub probe_version: Option<String>,
    /// Query Windows HID collection capabilities (`HidP_GetCaps`).
    pub inspect_capabilities: bool,
    /// Include device serial numbers (`false` by default for privacy).
    pub include_serials: bool,
    /// Enumerate Windows `LampArray` devices.
    pub include_lamp_arrays: bool,
}

impl Default for DiscoveryOptions {
    fn default() -> Self {
        Self {
            probe_version: None,
            inspect_capabilities: true,
            include_serials: false,
            include_lamp_arrays: true,
        }
    }
}

/// Runs a passive hardware discovery pass and returns a versioned [`HidDiagnosticReport`].
pub fn discover_hardware(options: &DiscoveryOptions) -> HidDiagnosticReport {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let generated_at_unix_ms = since_epoch.as_millis() as u64;
    let collection_timestamp = Some(format_utc_iso8601(since_epoch.as_secs()));

    let (system_manufacturer, system_product_name) = read_system_bios_info();
    let lamp_arrays = if options.include_lamp_arrays {
        collect_lamp_arrays()
    } else {
        Vec::new()
    };

    let enum_out = enumerate_hid_devices(options.inspect_capabilities, options.include_serials);
    let total_hid_devices = enum_out.devices.len();
    let rgb_candidates_count = enum_out
        .devices
        .iter()
        .filter(|d| d.likely_rgb_candidate)
        .count();

    let collection_status = if enum_out.error.is_some() {
        CollectionStatus::Failed
    } else if !enum_out.warnings.is_empty() {
        CollectionStatus::Partial
    } else {
        CollectionStatus::Complete
    };

    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();

    HidDiagnosticReport {
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        probe_version: options.probe_version.clone(),
        collection_timestamp,
        generated_at_unix_ms,
        os: os.clone(),
        arch: arch.clone(),
        system_manufacturer: system_manufacturer.clone(),
        system_product_name: system_product_name.clone(),
        system: Some(SystemInfo {
            os,
            arch,
            manufacturer: system_manufacturer,
            product_name: system_product_name,
        }),
        total_hid_devices,
        rgb_candidates_count,
        collection_status,
        lamp_arrays,
        hid_devices: enum_out.devices,
        warnings: enum_out.warnings,
        hid_error: enum_out.error,
    }
}

/// Formats Unix seconds as `YYYY-MM-DDTHH:MM:SSZ` without external date crates.
pub fn format_utc_iso8601(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Howard Hinnant's civil_from_days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_known_utc_timestamps() {
        assert_eq!(format_utc_iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc_iso8601(1_700_000_000), "2023-11-14T22:13:20Z");
    }
}
