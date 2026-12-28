use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Crypto error")]
    Crypto,
    #[error("Invalid vault format")]
    InvalidVault,
    #[error("Database integrity check failed: {0}")]
    Integrity(String),
}

/// Initializes `browser.db` with WAL mode, foreign keys, integrity check, and baseline schema.
pub fn open_browser_db(path: &Path) -> Result<Connection, StorageError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| StorageError::InvalidVault)?;
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;

    let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::Integrity(check));
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS profiles (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            is_default INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS bookmarks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            url TEXT NOT NULL,
            created_at TEXT NOT NULL
        );",
    )?;

    Ok(conn)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultEntry {
    pub id: String,
    pub label: String,
    pub secret: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct VaultFile {
    version: u8,
    salt: [u8; 16],
    nonce: [u8; 24],
    ciphertext: Vec<u8>,
}

fn derive_key(master_password: &str, salt: &[u8; 16]) -> Result<[u8; 32], StorageError> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(master_password.as_bytes(), salt, &mut key)
        .map_err(|_| StorageError::Crypto)?;
    Ok(key)
}

/// Encrypts vault entries into a portable `.rpbvault` byte payload (Argon2id + XChaCha20-Poly1305).
pub fn seal_vault(entries: &[VaultEntry], master_password: &str) -> Result<Vec<u8>, StorageError> {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let key = derive_key(master_password, &salt)?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let plaintext = serde_json::to_vec(entries)?;
    let ciphertext = cipher
        .encrypt(XNonce::from_slice(&nonce_bytes), plaintext.as_slice())
        .map_err(|_| StorageError::Crypto)?;

    let file = VaultFile {
        version: 1,
        salt,
        nonce: nonce_bytes,
        ciphertext,
    };
    Ok(serde_json::to_vec(&file)?)
}

/// Decrypts a portable `.rpbvault` payload using the Master Password (machine-independent).
pub fn open_vault(raw: &[u8], master_password: &str) -> Result<Vec<VaultEntry>, StorageError> {
    let file: VaultFile = serde_json::from_slice(raw).map_err(|_| StorageError::InvalidVault)?;
    if file.version != 1 {
        return Err(StorageError::InvalidVault);
    }

    let key = derive_key(master_password, &file.salt)?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let plaintext = cipher
        .decrypt(XNonce::from_slice(&file.nonce), file.ciphertext.as_slice())
        .map_err(|_| StorageError::Crypto)?;

    Ok(serde_json::from_slice(&plaintext)?)
}

pub fn insert_profile_and_bookmark(
    conn: &Connection,
    profile_id: &str,
    profile_name: &str,
    title: &str,
    url: &str,
) -> Result<(), StorageError> {
    conn.execute(
        "INSERT INTO profiles (id, name, is_default, created_at) VALUES (?1, ?2, 1, '2026-12-28T00:00:00Z')",
        params![profile_id, profile_name],
    )?;
    conn.execute(
        "INSERT INTO bookmarks (profile_id, title, url, created_at) VALUES (?1, ?2, ?3, '2026-12-28T00:00:00Z')",
        params![profile_id, title, url],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn sqlite_wal_persistence_and_isolation() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("browser.db");

        {
            let conn = open_browser_db(&db_path).unwrap();
            insert_profile_and_bookmark(
                &conn,
                "prof-work",
                "Work",
                "Rust Lang",
                "https://www.rust-lang.org",
            )
            .unwrap();
        }

        // Re-open to verify persistence across restarts
        let conn = open_browser_db(&db_path).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM bookmarks WHERE profile_id = ?1",
                params!["prof-work"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);

        let other_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM bookmarks WHERE profile_id = ?1",
                params!["prof-personal"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(other_count, 0);
    }

    #[test]
    fn portable_vault_roundtrip_and_wrong_password_rejected() {
        let entries = vec![
            VaultEntry {
                id: "api-1".into(),
                label: "OpenAI Key".into(),
                secret: "sk-test-1234567890".into(),
            },
            VaultEntry {
                id: "site-1".into(),
                label: "Portal Minsel".into(),
                secret: "super-secret-pass".into(),
            },
        ];

        let sealed = seal_vault(&entries, "Correct-Master-Pass!2026").unwrap();

        // Plaintext secret must never appear in sealed bytes
        let sealed_str = String::from_utf8_lossy(&sealed);
        assert!(!sealed_str.contains("sk-test-1234567890"));
        assert!(!sealed_str.contains("super-secret-pass"));

        // Correct password decrypts identically
        let opened = open_vault(&sealed, "Correct-Master-Pass!2026").unwrap();
        assert_eq!(opened, entries);

        // Wrong password fails cleanly
        assert!(open_vault(&sealed, "Wrong-Password").is_err());
    }
}

