use thiserror::Error;

#[derive(Error, Debug)]
pub enum CrossBridgeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("QUIC connection failed: {0}")]
    QuicConnectionFailed(String),

    #[error("Pairing failed: {0}")]
    PairingFailed(String),

    #[error("Transfer rejected")]
    TransferRejected,

    #[error("Invalid checksum: expected {expected}, got {got}")]
    InvalidChecksum { expected: String, got: String },

    #[error("Device not found: {0}")]
    DeviceNotFound(String),

    #[error("Trust level insufficient: {required} required, got {current}")]
    InsufficientTrust { required: String, current: String },

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Protocol error: {0}")]
    ProtocolError(String),

    #[error("Discovery timeout")]
    DiscoveryTimeout,
}

pub type Result<T> = std::result::Result<T, CrossBridgeError>;