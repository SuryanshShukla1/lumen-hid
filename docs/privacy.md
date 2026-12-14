# Privacy & Security

`lumen-hid` and `lumen-hid-probe.exe` are **100% local and offline** by default.

## Privacy Guarantees

- **No network transmission:** `lumen-hid-probe` never sends telemetry or uploads reports automatically.
- **No usernames or hostnames:** Windows usernames and `COMPUTERNAME` are never collected (and `LampArray` names matching `COMPUTERNAME` are replaced with `"Internal LampArray Device"`).
- **Serial numbers excluded:** Device serial numbers are omitted (`null`) by default.
- **Sanitized paths:** Per-machine PnP instance segments in Windows HID/LampArray paths are replaced with `<redacted>`.
- **Passive by default:** `lumen-hid-probe` never sends output or feature reports to hardware, never captures keystrokes, and never starts USB packet capture.
