# Supported Devices & Discovery Scope

> **Important:** Discovering a HID interface or `LampArray` entry does **not** mean LUMEN can control its lighting. Discovery only identifies candidate hardware.

## Known Working in LUMEN

- **Lenovo LOQ 15AHP10 (and compatible ITE 8258/8910 24-zone models)**
  - VID: `0x048D`, PID: `0xC693`, Interface: `1` (direct vendor HID reports in LUMEN `rust-backend`).

## Discovery Heuristics in `lumen-hid-core`

`lumen-hid-probe` flags interfaces as `likely_rgb_candidate` when any of the following match:
- Usage Page `0x0059` (HID Lighting & Illumination / `LampArray`)
- Known laptop/RGB vendor IDs (`0x048D` ITE, `0x17EF` Lenovo, `0x1462` MSI, `0x1038` SteelSeries, `0x04F2` Chicony, `0x0D62` Darfon)
- Product strings containing `rgb`, `mystic`, `ite`, `backlight`, or `lamp`
