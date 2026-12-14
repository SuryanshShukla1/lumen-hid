# Architecture

`lumen-hid` is structured as a three-crate Rust workspace:

- **`lumen-hid-schema`** — Pure data model and serde definitions for the versioned JSON diagnostic schema (`2.0.0`, backward-compatible with LUMEN `v5.0.1` reports).
- **`lumen-hid-core`** — Reusable passive discovery library:
  - `system`: BIOS `SystemManufacturer` and `SystemProductName` (`HKLM\HARDWARE\DESCRIPTION\System\BIOS`).
  - `enumeration`: `hidapi` device listing, RGB candidate heuristics, and target device lookup (`find_hid_device_paths`).
  - `descriptors`: Windows-isolated `CreateFileW(0)` + `HidD_GetPreparsedData` + `HidP_GetCaps` + manufacturer/product strings.
  - `lamp_array`: Windows `LampArray` enumeration.
  - `identity`: Deterministic device fingerprinting and PnP path sanitization.
  - `discovery` & `reports`: Orchestration and JSON output helpers.
- **`lumen-hid-probe`** — Standalone Windows CLI / double-clickable executable wrapping `lumen-hid-core`.

## Integration with LUMEN

LUMEN consumes `lumen-hid-core` via a pinned Git tag (`v0.2.0`) for shared HID discovery and device path lookup, while keeping all device-control drivers, Tauri IPC, and lighting effects inside the LUMEN repository.
