use lumen_hid_core::{discover_hardware, DiscoveryOptions};

fn main() {
    let report = discover_hardware(&DiscoveryOptions {
        probe_version: Some("example".to_string()),
        ..Default::default()
    });

    println!(
        "System: {} {}",
        report.system_manufacturer.as_deref().unwrap_or("Unknown"),
        report.system_product_name.as_deref().unwrap_or("Unknown")
    );
    println!("RGB candidates ({}):", report.rgb_candidates_count);
    for dev in report.hid_devices.iter().filter(|d| d.likely_rgb_candidate) {
        println!(
            "  {} ({}:{} IF{} Page {}) -> {:?}",
            dev.fingerprint.as_deref().unwrap_or("-"),
            dev.vid,
            dev.pid,
            dev.interface_number,
            dev.usage_page,
            dev.report_caps
        );
    }
}
