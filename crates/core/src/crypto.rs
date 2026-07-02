//! Cryptographic primitives for CrossBridge
//!
//! - Device identity: Ed25519 keypairs (persistent)
//! - Pairing: Simplified key exchange for demo

use ed25519_dalek::{SigningKey, VerifyingKey};
use sha2::{Sha256, Digest};
use std::path::Path;
use rand::rngs::OsRng;

/// Persistent device identity
pub struct DeviceIdentity {
    signing_key: SigningKey,
}

impl DeviceIdentity {
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        Self { signing_key }
    }

    pub fn from_file(path: &Path) -> Result<Self, std::io::Error> {
        let bytes = std::fs::read(path)?;
        let key_bytes: [u8; 32] = bytes[..32].try_into()
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid key length"))?;
        let signing_key = SigningKey::from_bytes(&key_bytes);
        Ok(Self { signing_key })
    }

    pub fn public_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }

    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.public_key().as_bytes());
        hex::encode(hasher.finalize())[..16].to_string()
    }

    pub fn sign(&self, data: &[u8]) -> Vec<u8> {
        use ed25519_dalek::Signer;
        self.signing_key.sign(data).to_bytes().to_vec()
    }

    pub fn save(&self, path: &Path) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("")))?;
        std::fs::write(path, self.signing_key.to_bytes())
    }
}

/// Simplified pairing session for demonstration
pub struct PairingSession {
    pub pin: String,
    pub completed: bool,
}

impl PairingSession {
    pub fn new(pin: String) -> Self {
        Self { pin, completed: false }
    }

    pub fn verify_pin(&mut self, attempt: &str) -> bool {
        if self.pin == attempt {
            self.completed = true;
            true
        } else {
            false
        }
    }
}