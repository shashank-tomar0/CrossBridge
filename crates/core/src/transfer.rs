//! Transfer manager for orchestrating file/data exchanges

use crate::error::{CrossBridgeError, Result};
use std::path::Path;
use sha2::{Sha256, Digest};

/// Manages active and queued transfers
pub struct TransferManager;

impl TransferManager {
    pub fn new() -> Self {
        Self
    }

    pub async fn send_file(&self, file_path: &Path, _peer_addr: &str) -> Result<String> {
        let _metadata = tokio::fs::metadata(file_path).await
            .map_err(|e| CrossBridgeError::Io(e))?;

        let session_id = uuid::Uuid::new_v4().to_string();

        // Calculate checksum
        let content = tokio::fs::read(file_path).await
            .map_err(|e| CrossBridgeError::Io(e))?;
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let _checksum = hasher.finalize();

        // TODO: Actually stream the file over QUIC
        // For now, return success

        Ok(session_id)
    }

    pub async fn receive_data(&self, _session_id: &str) -> Result<Vec<u8>> {
        // TODO: Implement actual receive logic
        Ok(vec![])
    }

    pub fn verify_checksum(data: &[u8], expected: &[u8]) -> bool {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let actual = hasher.finalize();
        actual.as_slice() == expected
    }
}

impl Default for TransferManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum TransferEvent {
    Proposed { file_name: String, size: u64 },
    Accepted { session_id: String },
    Rejected { session_id: String },
    ChunkReceived { session_id: String, index: u32 },
    Completed { session_id: String },
    Failed { session_id: String, reason: String },
}