//! Persistent storage for CrossBridge
!
//! Uses sled for hot-path data (device cache, transfer queue)
//! and SQLite with FTS5 for history and search.

use crate::error::{CrossBridgeError, Result};
use sled::Db;
use std::path::Path;

/// Storage manager for CrossBridge
pub struct Storage {
    sled: Db,
    sqlite: rusqlite::Connection,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        std::fs::create_dir_all(path).map_err(|e| CrossBridgeError::StorageError(e.to_string()))?;

        let sled = sled::open(path.join("hot"))
            .map_err(|e| CrossBridgeError::StorageError(e.to_string()))?;

        let sqlite = rusqlite::Connection::open(path.join("history.db"))
            .map_err(|e| CrossBridgeError::StorageError(e.to_string()))?;

        sqlite.execute_batch(r#"
            CREATE TABLE IF NOT EXISTS transfers (
                id TEXT PRIMARY KEY,
                transfer_type TEXT,
                sender_id TEXT,
                receiver_id TEXT,
                filename TEXT,
                size INTEGER,
                timestamp TEXT,
                status TEXT
            );
        "#).map_err(|e| CrossBridgeError::StorageError(e.to_string()))?;

        Ok(Self { sled, sqlite })
    }

    pub fn sled(&self) -> &Db {
        &self.sled
    }

    pub fn sqlite(&self) -> &rusqlite::Connection {
        &self.sqlite
    }
}