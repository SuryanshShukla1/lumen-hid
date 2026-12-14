//! Windows `LampArray` discovery (isolated to `cfg(windows)`).

use lumen_hid_schema::LampArraySummary;

use crate::identity::sanitize_device_path;

fn sanitize_lamp_array_name(name: String) -> String {
    if let Ok(host) = std::env::var("COMPUTERNAME") {
        if !host.is_empty() && name.eq_ignore_ascii_case(&host) {
            return "Internal LampArray Device".to_string();
        }
    }
    name
}

#[cfg(windows)]
pub fn collect_lamp_arrays() -> Vec<LampArraySummary> {
    use windows::Devices::Enumeration::DeviceInformation;
    use windows::Devices::Lights::LampArray;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let mut out = Vec::new();
    let Ok(selector) = LampArray::GetDeviceSelector() else {
        return out;
    };
    let Ok(op) = DeviceInformation::FindAllAsyncAqsFilter(&selector) else {
        return out;
    };
    let Ok(col) = op.join() else {
        return out;
    };

    let count = col.Size().unwrap_or(0);
    for i in 0..count {
        if let Ok(info) = col.GetAt(i) {
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            let name = info.Name().map(|s| s.to_string()).unwrap_or_default();
            let (is_enabled, lamp_count, lamp_array_kind, min_update_interval_ms) =
                if let Ok(id_h) = info.Id() {
                    if let Ok(la) = LampArray::FromIdAsync(&id_h).and_then(|f| f.join()) {
                        let enabled = la.IsEnabled().ok();
                        let count = la.LampCount().ok();
                        let kind = la.LampArrayKind().ok().map(|k| format!("{k:?}"));
                        let interval = la
                            .MinUpdateInterval()
                            .ok()
                            .map(|ts| ts.Duration as f64 / 10_000.0);
                        (enabled, count, kind, interval)
                    } else {
                        (None, None, None, None)
                    }
                } else {
                    (None, None, None, None)
                };

            out.push(LampArraySummary {
                id: sanitize_device_path(&id),
                name: sanitize_lamp_array_name(name),
                is_enabled,
                lamp_count,
                lamp_array_kind,
                min_update_interval_ms,
            });
        }
    }

    out
}

#[cfg(not(windows))]
pub fn collect_lamp_arrays() -> Vec<LampArraySummary> {
    Vec::new()
}
