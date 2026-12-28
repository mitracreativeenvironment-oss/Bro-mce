use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("Vault is locked")]
    Locked,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Invalid vault format or unsupported version")]
    InvalidFormat,
    #[error("Decryption failed (wrong password or corrupted vault)")]
    CryptoFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultEntry {
    pub id: String,
    pub label: String,
    pub username: Option<String>,
    pub secret: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct SealedVaultFile {
    version: u8,
    salt: [u8; 16],
    nonce: [u8; 24],
    ciphertext: Vec<u8>,
}

/// Portable encrypted password/API-key vault (`vault.rpbvault`, `ADR-004`, `RB-05-006`).
/// Uses Argon2id + XChaCha20-Poly1305 so it moves safely across Windows PCs via USB.
pub struct PortableVault {
    unlocked_entries: Option<Vec<VaultEntry>>,
}

impl Default for PortableVault {
    fn default() -> Self {
        Self::new()
    }
}

impl PortableVault {
    pub fn new() -> Self {
        Self {
            unlocked_entries: None,
        }
    }

    pub fn is_unlocked(&self) -> bool {
        self.unlocked_entries.is_some()
    }

    pub fn lock(&mut self) {
        self.unlocked_entries = None;
    }

    pub fn unlock_new(&mut self) {
        self.unlocked_entries = Some(Vec::new());
    }

    pub fn add_entry(&mut self, entry: VaultEntry) -> Result<(), VaultError> {
        let entries = self.unlocked_entries.as_mut().ok_or(VaultError::Locked)?;
        entries.retain(|e| e.id != entry.id);
        entries.push(entry);
        Ok(())
    }

    pub fn list_entries(&self) -> Result<&[VaultEntry], VaultError> {
        self.unlocked_entries
            .as_deref()
            .ok_or(VaultError::Locked)
    }

    pub fn save_to_file(&self, path: &Path, master_password: &str) -> Result<(), VaultError> {
        let entries = self.unlocked_entries.as_ref().ok_or(VaultError::Locked)?;
        let mut salt = [0u8; 16];
        let mut nonce = [0u8; 24];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut nonce);

        let key = derive_key(master_password, &salt)?;
        let cipher = XChaCha20Poly1305::new((&key).into());
        let plaintext = serde_json::to_vec(entries)?;
        let ciphertext = cipher
            .encrypt(XNonce::from_slice(&nonce), plaintext.as_slice())
            .map_err(|_| VaultError::CryptoFailed)?;

        let sealed = SealedVaultFile {
            version: 1,
            salt,
            nonce,
            ciphertext,
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_vec(&sealed)?)?;
        Ok(())
    }

    pub fn unlock_from_file(&mut self, path: &Path, master_password: &str) -> Result<(), VaultError> {
        let raw = std::fs::read(path)?;
        let sealed: SealedVaultFile =
            serde_json::from_slice(&raw).map_err(|_| VaultError::InvalidFormat)?;
        if sealed.version != 1 {
            return Err(VaultError::InvalidFormat);
        }
        let key = derive_key(master_password, &sealed.salt)?;
        let cipher = XChaCha20Poly1305::new((&key).into());
        let plaintext = cipher
            .decrypt(XNonce::from_slice(&sealed.nonce), sealed.ciphertext.as_slice())
            .map_err(|_| VaultError::CryptoFailed)?;
        let entries: Vec<VaultEntry> = serde_json::from_slice(&plaintext)?;
        self.unlocked_entries = Some(entries);
        Ok(())
    }
}

fn derive_key(master_password: &str, salt: &[u8; 16]) -> Result<[u8; 32], VaultError> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(master_password.as_bytes(), salt, &mut key)
        .map_err(|_| VaultError::CryptoFailed)?;
    Ok(key)
}

