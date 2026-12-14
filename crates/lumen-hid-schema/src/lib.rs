//! Versioned JSON diagnostic report schema for LUMEN HID.
//!
//! Preserves 100% backward compatibility with LUMEN v5.0.1 `HidDiagnosticReport`
//! while adding `schema_version`, `probe_version`, `collection_timestamp`,
//! normalized device identities, HID report capabilities, `warnings`, and
//! `collection_status`.

use serde::{Deserialize, Serialize};

/// Current schema version produced by `lumen-hid`.
pub const CURRENT_SCHEMA_VERSION: &str = "2.0.0";

/// Schema version assumed when deserializing legacy v5.0.1 reports that omit `schema_version`.
pub const LEGACY_SCHEMA_VERSION: &str = "1.0.0";

fn default_schema_version() -> String {
    LEGACY_SCHEMA_VERSION.to_string()
}

/// Overall outcome of a passive hardware discovery pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CollectionStatus {
    /// All requested subsystems (system info, HID enumeration, capabilities, LampArray) succeeded.
    #[default]
    Complete,
    /// Core enumeration succeeded, but one or more optional inspections produced warnings.
    Partial,
    /// Primary HID enumeration failed (`hid_error` is populated).
    Failed,
}

/// Non-fatal discovery warning recorded during passive inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryWarning {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_fingerprint: Option<String>,
}

/// Normalized system hardware identification (no username or computer hostname).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
}

/// Passive HID report capability metadata retrieved from Windows `HidP_GetCaps`.
///
/// Note: This reflects parsed collection capabilities, **not** raw HID report
/// descriptor bytes (which Windows user-mode HID APIs do not directly expose).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HidReportCapabilities {
    pub input_report_byte_length: u16,
    pub output_report_byte_length: u16,
    pub feature_report_byte_length: u16,
    pub number_link_collection_nodes: u16,
    pub number_input_button_caps: u16,
    pub number_input_value_caps: u16,
    pub number_output_button_caps: u16,
    pub number_output_value_caps: u16,
    pub number_feature_button_caps: u16,
    pub number_feature_value_caps: u16,
}

/// Normalized device identity & fingerprint (serials excluded by default for privacy).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub fingerprint: String,
    pub vid: String,
    pub pid: String,
    pub vid_num: u16,
    pub pid_num: u16,
    pub interface_number: i32,
    pub usage_page: String,
    pub usage: String,
    pub usage_page_num: u16,
    pub usage_num: u16,
    pub release_number: u16,
}

/// Summary of a single enumerated HID interface.
///
/// Retains every field from LUMEN v5.0.1 `HidDeviceSummary` and adds optional
/// `fingerprint` and `report_caps`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HidDeviceSummary {
    pub vid: String,
    pub pid: String,
    pub vid_num: u16,
    pub pid_num: u16,
    pub interface_number: i32,
    pub usage_page: String,
    pub usage: String,
    pub usage_page_num: u16,
    pub usage_num: u16,
    pub release_number: u16,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    /// Excluded (`None`) by default for user privacy.
    #[serde(default)]
    pub serial_number: Option<String>,
    /// Sanitized device path (container/instance GUIDs redacted).
    pub path: String,
    pub likely_rgb_candidate: bool,
    #[serde(default)]
    pub candidate_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_caps: Option<HidReportCapabilities>,
}

/// Summary of a Windows `LampArray` device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LampArraySummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub is_enabled: Option<bool>,
    #[serde(default)]
    pub lamp_count: Option<i32>,
    #[serde(default)]
    pub lamp_array_kind: Option<String>,
    #[serde(default)]
    pub min_update_interval_ms: Option<f64>,
}

/// Versioned HID hardware diagnostic report.
///
/// Backward-compatible with LUMEN v5.0.1 `HidDiagnosticReport`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HidDiagnosticReport {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_timestamp: Option<String>,
    pub generated_at_unix_ms: u64,
    pub os: String,
    pub arch: String,
    #[serde(default)]
    pub system_manufacturer: Option<String>,
    #[serde(default)]
    pub system_product_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<SystemInfo>,
    pub total_hid_devices: usize,
    pub rgb_candidates_count: usize,
    #[serde(default)]
    pub collection_status: CollectionStatus,
    #[serde(default)]
    pub lamp_arrays: Vec<LampArraySummary>,
    #[serde(default)]
    pub hid_devices: Vec<HidDeviceSummary>,
    #[serde(default)]
    pub warnings: Vec<DiscoveryWarning>,
    #[serde(default)]
    pub hid_error: Option<String>,
}

impl HidDiagnosticReport {
    /// Returns `true` if `schema_version` has major version `1` or `2`.
    pub fn is_supported_schema_version(&self) -> bool {
        matches!(self.schema_version.split('.').next(), Some("1") | Some("2"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_legacy_v501_report() {
        let legacy_json = r#"{
            "generated_at_unix_ms": 1765690000000,
            "os": "windows",
            "arch": "x86_64",
            "system_manufacturer": "LENOVO",
            "system_product_name": "83JG",
            "total_hid_devices": 1,
            "rgb_candidates_count": 1,
            "lamp_arrays": [],
            "hid_devices": [
                {
                    "vid": "0x048D",
                    "pid": "0xC693",
                    "vid_num": 1165,
                    "pid_num": 50835,
                    "interface_number": 1,
                    "usage_page": "0xFF89",
                    "usage": "0x00CC",
                    "usage_page_num": 65417,
                    "usage_num": 204,
                    "release_number": 256,
                    "manufacturer": "ITE Tech. Inc.",
                    "product": "ITE Device(8910)",
                    "serial_number": null,
                    "path": "\\\\?\\hid#vid_048d&pid_c693&mi_01",
                    "likely_rgb_candidate": true,
                    "candidate_reason": "ITE Tech (Lenovo LOQ/Legion RGB) vendor-defined HID page (0xFF89)"
                }
            ],
            "hid_error": null
        }"#;

        let parsed: HidDiagnosticReport =
            serde_json::from_str(legacy_json).expect("legacy report should parse");
        assert_eq!(parsed.schema_version, LEGACY_SCHEMA_VERSION);
        assert_eq!(parsed.collection_status, CollectionStatus::Complete);
        assert!(parsed.is_supported_schema_version());
        assert_eq!(parsed.hid_devices.len(), 1);
        assert_eq!(parsed.hid_devices[0].vid, "0x048D");
        assert!(parsed.hid_devices[0].report_caps.is_none());
        assert!(parsed.warnings.is_empty());
    }

    #[test]
    fn round_trips_v2_report_with_capabilities() {
        let report = HidDiagnosticReport {
            schema_version: CURRENT_SCHEMA_VERSION.to_string(),
            probe_version: Some("0.2.0".to_string()),
            collection_timestamp: Some("2026-12-14T08:00:00Z".to_string()),
            generated_at_unix_ms: 1765699200000,
            os: "windows".to_string(),
            arch: "x86_64".to_string(),
            system_manufacturer: Some("LENOVO".to_string()),
            system_product_name: Some("LOQ 15AHP10".to_string()),
            system: Some(SystemInfo {
                os: "windows".to_string(),
                arch: "x86_64".to_string(),
                manufacturer: Some("LENOVO".to_string()),
                product_name: Some("LOQ 15AHP10".to_string()),
            }),
            total_hid_devices: 1,
            rgb_candidates_count: 1,
            collection_status: CollectionStatus::Partial,
            lamp_arrays: vec![],
            hid_devices: vec![HidDeviceSummary {
                vid: "0x048D".to_string(),
                pid: "0xC693".to_string(),
                vid_num: 0x048D,
                pid_num: 0xC693,
                interface_number: 1,
                usage_page: "0xFF89".to_string(),
                usage: "0x00CC".to_string(),
                usage_page_num: 0xFF89,
                usage_num: 0x00CC,
                release_number: 0x0100,
                manufacturer: None,
                product: Some("ITE Device".to_string()),
                serial_number: None,
                path: "hid#vid_048d&pid_c693&mi_01".to_string(),
                likely_rgb_candidate: true,
                candidate_reason: Some("ITE Tech".to_string()),
                fingerprint: Some("048d:c693:if1:ff89:00cc".to_string()),
                report_caps: Some(HidReportCapabilities {
                    input_report_byte_length: 0,
                    output_report_byte_length: 65,
                    feature_report_byte_length: 65,
                    ..Default::default()
                }),
            }],
            warnings: vec![DiscoveryWarning {
                code: "CAPS_UNAVAILABLE".to_string(),
                message: "Could not open non-RGB interface".to_string(),
                device_fingerprint: None,
            }],
            hid_error: None,
        };

        let json = serde_json::to_string_pretty(&report).expect("serialize");
        let back: HidDiagnosticReport = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, report);
        assert!(back.is_supported_schema_version());
    }

    #[test]
    fn handles_missing_optional_fields_and_unknown_schema_version() {
        let minimal = r#"{
            "schema_version": "9.0.0",
            "generated_at_unix_ms": 0,
            "os": "windows",
            "arch": "x86_64",
            "total_hid_devices": 0,
            "rgb_candidates_count": 0
        }"#;
        let parsed: HidDiagnosticReport = serde_json::from_str(minimal).expect("minimal json");
        assert!(!parsed.is_supported_schema_version());
        assert_eq!(parsed.system_manufacturer, None);
        assert_eq!(parsed.hid_error, None);
        assert!(parsed.hid_devices.is_empty());
    }

    #[test]
    fn rejects_invalid_device_metadata() {
        let bad = r#"{
            "generated_at_unix_ms": "not_a_number",
            "os": "windows",
            "arch": "x86_64",
            "total_hid_devices": 0,
            "rgb_candidates_count": 0
        }"#;
        assert!(serde_json::from_str::<HidDiagnosticReport>(bad).is_err());
    }
}
