//! Error types for the CrossBridge core.

use thiserror::Error;

/// Errors produced by the CrossBridge core.
#[derive(Debug, Error)]
pub enum Error {
    /// Filesystem or I/O failure.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// Transfer-history database failure.
    #[error(transparent)]
    Db(#[from] rusqlite::Error),

    /// The remote peer rejected the transfer offer.
    #[error("transfer rejected by peer")]
    Rejected,

    /// An offer arrived from a peer that is not in the trust store.
    #[error("peer not trusted: {0}")]
    PeerNotTrusted(String),

    /// Received data failed BLAKE3 integrity verification.
    #[error("integrity verification failed")]
    IntegrityFailed,

    /// The peer did not respond to an offer within the allotted time.
    #[error("timed out waiting for a response")]
    Timeout,

    /// A control-protocol message could not be encoded or decoded.
    #[error("protocol error: {0}")]
    Protocol(String),

    /// Any other error (networking, blob store, discovery, …).
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// Convenience result type for the CrossBridge core.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Wrap any displayable error as a protocol error.
    pub fn protocol(msg: impl std::fmt::Display) -> Self {
        Error::Protocol(msg.to_string())
    }
}
