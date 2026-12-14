use std::io::{self, Write};
use std::path::Path;

use lumen_hid_schema::HidDiagnosticReport;

pub fn print_summary(report: &HidDiagnosticReport, verbose: bool, saved_path: Option<&Path>) {
    println!("============================================================");
    println!(
        "  LUMEN HID Diagnostic Report (schema v{}, probe v{})",
        report.schema_version,
        report.probe_version.as_deref().unwrap_or("unknown")
    );
    println!("============================================================");
    println!();
    println!(
        "System: {} {} (OS: {}, Arch: {})",
        report.system_manufacturer.as_deref().unwrap_or("Unknown"),
        report.system_product_name.as_deref().unwrap_or("Unknown"),
        report.os,
        report.arch
    );
    println!("Status: {:?}", report.collection_status);
    println!();

    if !report.lamp_arrays.is_empty() {
        println!("LampArray devices ({}):", report.lamp_arrays.len());
        for la in &report.lamp_arrays {
            println!("  - {} (ID: {})", la.name, la.id);
            println!(
                "    Enabled: {:?}, Lamps: {:?}, Kind: {:?}, Min interval: {:?} ms",
                la.is_enabled, la.lamp_count, la.lamp_array_kind, la.min_update_interval_ms
            );
        }
        println!();
    } else {
        println!("LampArray devices: none found");
        println!();
    }

    let rgb_candidates: Vec<_> = report
        .hid_devices
        .iter()
        .filter(|d| d.likely_rgb_candidate)
        .collect();

    if !rgb_candidates.is_empty() {
        println!("RGB Candidate HID devices ({}):", rgb_candidates.len());
        for dev in rgb_candidates {
            print_device_line(dev);
        }
        println!();
    } else {
        println!("RGB Candidate HID devices: none found");
        println!();
    }

    if verbose {
        println!("All HID devices ({}):", report.hid_devices.len());
        for dev in &report.hid_devices {
            print_device_line(dev);
        }
        println!();
    }

    println!("Total HID devices enumerated: {}", report.total_hid_devices);
    if !report.warnings.is_empty() {
        println!("Discovery warnings: {}", report.warnings.len());
        if verbose {
            for w in &report.warnings {
                println!("  [{}] {}", w.code, w.message);
            }
        }
    }
    if let Some(err) = &report.hid_error {
        println!("HID enumeration error: {err}");
    }
    if let Some(path) = saved_path {
        println!();
        println!("JSON report written to: {}", path.display());
    }
}

fn print_device_line(dev: &lumen_hid_schema::HidDeviceSummary) {
    println!(
        "  - VID:{} PID:{} IF:{} UsagePage:{} Usage:{}",
        dev.vid, dev.pid, dev.interface_number, dev.usage_page, dev.usage
    );
    println!(
        "    Product: {:?}, Manufacturer: {:?}",
        dev.product, dev.manufacturer
    );
    if let Some(reason) = &dev.candidate_reason {
        println!("    Reason: {reason}");
    }
    if let Some(caps) = &dev.report_caps {
        println!(
            "    Report byte lengths: in={} out={} feature={}",
            caps.input_report_byte_length,
            caps.output_report_byte_length,
            caps.feature_report_byte_length
        );
    }
}

pub fn wait_for_enter() {
    println!();
    print!("Press Enter to exit...");
    io::stdout().flush().ok();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok();
}
