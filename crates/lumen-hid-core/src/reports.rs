//! Diagnostic report formatting and file output helpers.

use std::fs;
use std::io;
use std::path::Path;

use lumen_hid_schema::HidDiagnosticReport;

/// Default filename preserving LUMEN v5.0.1 naming convention.
pub fn default_report_filename(unix_secs: u64) -> String {
    format!("lumen_hid_report_{unix_secs}.json")
}

/// Serializes a diagnostic report to pretty-printed JSON.
pub fn to_pretty_json(report: &HidDiagnosticReport) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report)
}

/// Writes a diagnostic report as pretty-printed JSON to `path`.
pub fn write_report_file(path: &Path, report: &HidDiagnosticReport) -> io::Result<()> {
    let json = to_pretty_json(report).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, json)
}
