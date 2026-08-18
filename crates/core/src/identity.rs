//! Persistent device identity.
//!
//! A CrossBridge device is identified by an ed25519 keypair. The public key is
//! the device's iroh [`EndpointId`] and therefore its network address: every
//! connection is authenticated and encrypted (QUIC/TLS), pinned to this key.
//!
//! The secret key is persisted as a raw 32-byte seed in the application data
//! directory, with locked-down file permissions where the platform supports it.

use std::path::{Path, PathBuf};

use iroh::{EndpointId, SecretKey};

use crate::error::Result;

/// Filename holding the raw 32-byte ed25519 secret seed.
const KEY_FILE: &str = "identity.key";

/// A persistent device identity backed by an ed25519 secret key.
#[derive(Debug, Clone)]
pub struct Identity {
    secret_key: SecretKey,
}

impl Identity {
    /// Load the identity from `dir`, generating and persisting a fresh one if
    /// no key file exists yet.
    pub fn load_or_generate(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir)?;
        let path = key_path(dir);
        if path.exists() {
            let bytes = std::fs::read(&path)?;
            let seed: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
                anyhow::anyhow!("identity key file is corrupt (expected 32 bytes)")
            })?;
            Ok(Self {
                secret_key: SecretKey::from_bytes(&seed),
            })
        } else {
            let mut seed = [0u8; 32];
            getrandom::getrandom(&mut seed)
                .map_err(|e| anyhow::anyhow!("failed to gather randomness: {e}"))?;
            let secret_key = SecretKey::from_bytes(&seed);
            write_key(&path, &seed)?;
            Ok(Self { secret_key })
        }
    }

    /// Build an identity from an existing secret key (used in tests).
    pub fn from_secret_key(secret_key: SecretKey) -> Self {
        Self { secret_key }
    }

    /// The secret key, used to build the iroh endpoint.
    pub fn secret_key(&self) -> SecretKey {
        self.secret_key.clone()
    }

    /// This device's public identifier (its iroh endpoint id).
    pub fn endpoint_id(&self) -> EndpointId {
        self.secret_key.public()
    }

    /// The full hex fingerprint of the public key.
    pub fn fingerprint(&self) -> String {
        hex::encode(self.endpoint_id().as_bytes())
    }

    /// A short, human-verifiable code derived from the public key, formatted as
    /// four groups of four hex chars (e.g. `A1B2 C3D4 E5F6 0718`) for
    /// out-of-band comparison during pairing.
    pub fn short_code(&self) -> String {
        let hex = self.fingerprint().to_uppercase();
        hex.as_bytes()
            .chunks(4)
            .take(4)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn key_path(dir: &Path) -> PathBuf {
    dir.join(KEY_FILE)
}

#[cfg(unix)]
fn write_key(path: &Path, seed: &[u8; 32]) -> Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(seed)?;
    Ok(())
}

#[cfg(not(unix))]
fn write_key(path: &Path, seed: &[u8; 32]) -> Result<()> {
    std::fs::write(path, seed)?;
    Ok(())
}
