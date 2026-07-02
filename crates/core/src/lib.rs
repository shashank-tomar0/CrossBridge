//! CrossBridge Core Protocol & Transport
//!
//! Shared Rust library for the CrossBridge cross-device sharing system.
//! Provides QUIC transport, discovery, pairing, and transfer management.

#![warn(missing_docs)]

pub mod crypto;
pub mod discovery;
pub mod error;
pub mod pairing;
pub mod protocol;
pub mod storage;
pub mod transport;
pub mod transfer;

pub use error::{CrossBridgeError, Result};