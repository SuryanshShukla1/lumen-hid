//! Shared Windows HID hardware discovery, capability inspection, and LampArray toolkit.

pub mod descriptors;
pub mod discovery;
pub mod enumeration;
pub mod identity;
pub mod lamp_array;
pub mod reports;
pub mod system;

pub use discovery::{discover_hardware, DiscoveryOptions};
pub use enumeration::{classify_rgb_candidate, enumerate_hid_devices, find_hid_device_paths};
pub use identity::{build_identity, device_fingerprint, sanitize_device_path};
pub use lumen_hid_schema as schema;
pub use reports::{default_report_filename, to_pretty_json, write_report_file};
