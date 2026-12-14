# Contributing to LUMEN HID

Thank you for helping expand hardware discovery and protocol intelligence!

## Contributing a Hardware Report

1. Download and run `lumen-hid-probe.exe`.
2. Review the generated `lumen_hid_report_<timestamp>.json` file (no serial numbers, usernames, or computer hostnames are included by default).
3. Open a GitHub Issue and attach the JSON report along with your laptop model and whether Windows Dynamic Lighting (`LampArray`) appears in Windows Settings → Personalization → Dynamic Lighting.

## Contributing Code

1. Fork the repository and create a feature branch.
2. Run formatting, lints, and tests:
   ```powershell
   cargo fmt --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
3. Never add automatic telemetry, network uploads, or experimental output reports to unknown hardware.
