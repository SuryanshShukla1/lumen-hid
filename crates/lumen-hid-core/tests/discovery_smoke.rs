use lumen_hid_core::{discover_hardware, DiscoveryOptions};

#[test]
fn passive_discovery_returns_valid_v2_report() {
    let report = discover_hardware(&DiscoveryOptions {
        probe_version: Some("test".to_string()),
        inspect_capabilities: true,
        include_serials: false,
        include_lamp_arrays: false,
    });

    assert_eq!(report.schema_version, "2.0.0");
    assert!(report.is_supported_schema_version());
    assert!(report.collection_timestamp.is_some());
    assert_eq!(report.total_hid_devices, report.hid_devices.len());
    assert_eq!(
        report.rgb_candidates_count,
        report
            .hid_devices
            .iter()
            .filter(|d| d.likely_rgb_candidate)
            .count()
    );
    // Privacy: serial numbers excluded by default
    assert!(report.hid_devices.iter().all(|d| d.serial_number.is_none()));
}
