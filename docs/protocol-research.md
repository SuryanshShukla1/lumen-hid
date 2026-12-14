# Protocol Research & Limitations

## What `lumen-hid-probe` Collects

- System BIOS manufacturer and product name.
- Windows `LampArray` devices (`is_enabled`, `lamp_count`, `lamp_array_kind`, `min_update_interval_ms`).
- All enumerated HID interfaces (`vid`, `pid`, `interface_number`, `usage_page`, `usage`, `release_number`, manufacturer/product strings, sanitized path, fingerprint).
- Windows `HidP_GetCaps` report byte lengths (`input_report_byte_length`, `output_report_byte_length`, `feature_report_byte_length`) and button/value cap counts.

## What `lumen-hid-probe` Cannot Determine

1. **Raw HID Report Descriptor bytes:** Windows user-mode `hid.dll` exposes parsed `HIDP_CAPS` via `HidD_GetPreparsedData` + `HidP_GetCaps`, not the raw USB HID report descriptor stream. `lumen-hid` never fabricates raw descriptor bytes or report IDs.
2. **Vendor packet semantics:** For non-`LampArray` devices, `lumen-hid-probe` identifies *which* interface and report lengths exist, but a USBPcap / Wireshark capture (while changing colors in the OEM app) is still required to decode command bytes, headers, and zone order.
