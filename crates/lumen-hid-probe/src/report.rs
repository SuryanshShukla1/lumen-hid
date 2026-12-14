use std::path::PathBuf;

use lumen_hid_core::{
    default_report_filename, discover_hardware, write_report_file, DiscoveryOptions,
};
use lumen_hid_schema::HidDiagnosticReport;

pub fn collect_probe_report() -> HidDiagnosticReport {
    let options = DiscoveryOptions {
        probe_version: Some(env!("CARGO_PKG_VERSION").to_string()),
        inspect_capabilities: true,
        include_serials: false,
        include_lamp_arrays: true,
    };
    discover_hardware(&options)
}

pub fn resolve_output_path(custom: Option<PathBuf>, generated_at_unix_ms: u64) -> PathBuf {
    if let Some(path) = custom {
        return path;
    }
    let filename = default_report_filename(generated_at_unix_ms / 1000);
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(&filename)))
        .unwrap_or_else(|| PathBuf::from(&filename))
}

pub fn save_probe_report(
    custom_output: Option<PathBuf>,
    report: &HidDiagnosticReport,
) -> Result<PathBuf, String> {
    let path = resolve_output_path(custom_output, report.generated_at_unix_ms);
    write_report_file(&path, report)
        .map_err(|e| format!("Failed to write report to {}: {e}", path.display()))?;
    Ok(path)
}
