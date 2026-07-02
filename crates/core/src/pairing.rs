//! QR Pairing and device trust management
//!
//! Provides QR code generation for device pairing
//! and trust level management between devices.

use crate::error::Result;
use std::collections::HashMap;

/// Trust levels for paired devices
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustLevel {
    Unknown,
    Paired,
    Trusted,
    Favorite,
}

impl TrustLevel {
    pub fn can_auto_accept(&self, size: u64) -> bool {
        match self {
            TrustLevel::Unknown => false,
            TrustLevel::Paired => size < 1024,
            TrustLevel::Trusted => size < 10 * 1024 * 1024,
            TrustLevel::Favorite => true,
        }
    }
}

/// Manages device pairing and trust relationships
pub struct PairingManager {
    paired_devices: HashMap<String, PairedDevice>,
    device_identity: String,
}

#[derive(Debug, Clone)]
pub struct PairedDevice {
    pub device_id: String,
    pub device_name: String,
    pub fingerprint: String,
    pub trust_level: TrustLevel,
    pub paired_at: std::time::Instant,
}

impl PairingManager {
    pub fn new(device_identity: String) -> Self {
        Self {
            paired_devices: HashMap::new(),
            device_identity,
        }
    }

    /// Generate QR code data for pairing
    pub fn generate_qr_data(&self) -> String {
        format!(
            r#"{{"device_id":"{}","fingerprint":"{}","version":1}}"#,
            self.device_identity,
            self.device_identity
        )
    }

    /// Parse QR code data from another device
    pub fn parse_qr_data(&self, qr_data: &str) -> Result<QRDeviceInfo> {
        let info: QRDeviceInfo = serde_json::from_str(qr_data)
            .map_err(|e| crate::error::CrossBridgeError::ProtocolError(e.to_string()))?;
        Ok(info)
    }

    pub fn add_paired_device(&mut self, device: PairedDevice) {
        self.paired_devices.insert(device.device_id.clone(), device);
    }

    pub fn get_device(&self, device_id: &str) -> Option<&PairedDevice> {
        self.paired_devices.get(device_id)
    }

    pub fn get_all_paired(&self) -> Vec<&PairedDevice> {
        self.paired_devices.values().collect()
    }

    pub fn update_trust_level(&mut self, device_id: &str, level: TrustLevel) -> Result<()> {
        let device = self.paired_devices.get_mut(device_id)
            .ok_or_else(|| crate::error::CrossBridgeError::DeviceNotFound(device_id.to_string()))?;
        device.trust_level = level;
        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QRDeviceInfo {
    pub device_id: String,
    pub fingerprint: String,
    pub version: u32,
}