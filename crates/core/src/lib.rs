//! CrossBridge core: device identity, iroh-based P2P networking, and
//! BLAKE3-verified file transfer.
//!
//! This crate is UI-agnostic. It is consumed by the CrossBridge Tauri app
//! (desktop + mobile) and by the CLI examples in `examples/`.

pub mod error;
pub mod identity;
pub mod protocol;

pub use error::{Error, Result};
pub use identity::Identity;
