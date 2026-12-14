# LUMEN HID

Open-source Windows HID Hardware Discovery and Intelligence Toolkit.

`lumen-hid` provides a reusable Rust core (`lumen-hid-core`), a versioned diagnostic report schema (`lumen-hid-schema`), and a standalone zero-install Windows diagnostic executable (`lumen-hid-probe.exe`).

> **Discovery ≠ Lighting Control:** A discovered HID interface or `LampArray` entry means the hardware is visible to Windows — it does **not** automatically mean a lighting-control driver exists for that device yet.

## Workspace Crates

- `crates/lumen-hid-schema` — Versioned JSON diagnostic schema (`2.0.0`, backward-compatible with LUMEN `v5.0.1` reports).
- `crates/lumen-hid-core` — Shared passive discovery library: BIOS identification, `hidapi` enumeration, RGB candidate classification, Windows `HidP_GetCaps` capability inspection, `LampArray` discovery, and device fingerprinting.
- `crates/lumen-hid-probe` — Standalone Windows CLI / double-clickable diagnostic executable (`lumen-hid-probe.exe`).

## Quick Start

### Run the standalone probe (Windows users)

1. Download `lumen-hid-probe.exe` from [GitHub Releases](https://github.com/SuryanshShukla1/lumen-hid/releases).
2. Double-click `lumen-hid-probe.exe` (or run it from PowerShell).
3. It prints a hardware summary and writes `lumen_hid_report_<timestamp>.json` in the same folder.

CLI options:
- `-o, --output <path>` — Write the JSON report to a custom path
- `--json` — Print the JSON report to stdout (implies `--no-pause`)
- `-v, --verbose` — List all HID devices, capabilities, and warnings
- `--no-pause` — Exit without waiting for Enter
- `-V, --version` — Print probe version

### Build & test from source

```powershell
cargo test --workspace
cargo build --release --bin lumen-hid-probe
```

## Using `lumen-hid-core` in LUMEN

```toml
[dependencies]
lumen-hid-core = { git = "https://github.com/SuryanshShukla1/lumen-hid", tag = "v0.2.0" }
```

## Documentation

- [Architecture](docs/architecture.md)
- [Supported Devices](docs/supported-devices.md)
- [Protocol Research Guide](docs/protocol-research.md)
- [Privacy & Security](docs/privacy.md)
- [Contributing](CONTRIBUTING.md)

## License

MIT — see [LICENSE](LICENSE).
