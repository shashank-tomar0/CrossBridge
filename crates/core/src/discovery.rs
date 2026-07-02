//! Device discovery over local network
//!
//! Uses mDNS + UDP multicast as primary discovery mechanism.

use crate::error::Result;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

const DISCOVERY_PORT: u16 = 53315;
const DISCOVERY_INTERVAL: Duration = Duration::from_secs(3);
const DEVICE_TIMEOUT: Duration = Duration::from_secs(15);
const MULTICAST_ADDR: &str = "239.255.255.253";

/// Represents a discovered peer device
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscoveredDevice {
    pub device_id: String,
    pub device_name: String,
    pub platform: String,
    pub quic_port: u16,
    pub capabilities: Vec<String>,
    pub fingerprint: String,
    pub address: String,
    #[serde(skip)]
    pub last_seen: Option<Instant>,
}

/// Manages local network discovery
pub struct DiscoveryService {
    own_id: String,
    own_port: u16,
    own_name: String,
    own_platform: String,
    own_capabilities: Vec<String>,
    own_fingerprint: String,
    discovered: RwLock<HashMap<String, DiscoveredDevice>>,
}

impl DiscoveryService {
    pub fn new(
        own_id: String,
        own_port: u16,
        own_name: String,
        own_platform: String,
        own_capabilities: Vec<String>,
        own_fingerprint: String,
    ) -> Self {
        Self {
            own_id,
            own_port,
            own_name,
            own_platform,
            own_capabilities,
            own_fingerprint,
            discovered: RwLock::new(HashMap::new()),
        }
    }

    pub async fn start(&self) -> Result<()> {
        // Discovery service starts the multicast listener
        // For now, this is a simplified implementation
        Ok(())
    }

    pub async fn get_discovered(&self) -> Vec<DiscoveredDevice> {
        let devices = self.discovered.read().await;
        devices.values().cloned().collect()
    }

    pub async fn add_device(&self, device: DiscoveredDevice) {
        let mut devices = self.discovered.write().await;
        devices.insert(device.device_id.clone(), device);
    }

    pub async fn cleanup_stale(&self) {
        let mut devices = self.discovered.write().await;
        devices.retain(|_, device| {
            device.last_seen.map_or(false, |t| t.elapsed() < DEVICE_TIMEOUT)
        });
    }
}