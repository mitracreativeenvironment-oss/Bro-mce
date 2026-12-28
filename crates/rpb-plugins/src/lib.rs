use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use thiserror::Error;

pub const SUPPORTED_API_VERSION: &str = "1";
pub const DEFAULT_MEMORY_LIMIT_MB: u64 = 64;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("Unsupported plugin API version: {0}")]
    UnsupportedApiVersion(String),
    #[error("Invalid plugin id: {0}")]
    InvalidId(String),
    #[error("Invalid entrypoint: {0}")]
    InvalidEntrypoint(String),
    #[error("Forbidden permission requested: {0}")]
    ForbiddenPermission(String),
    #[error("Checksum mismatch for plugin wasm binary")]
    ChecksumMismatch,
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Plugin is disabled or quarantined: {0}")]
    Inactive(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PluginState {
    Discovered,
    AwaitingApproval,
    Active,
    Disabled,
    Quarantined,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: String,
    pub entrypoint: String,
    pub permissions: Vec<String>,
    pub checksum_sha256: String,
}

const FORBIDDEN_PERMISSIONS: &[&str] = &[
    "vault.read",
    "vault.write",
    "security.policy.write",
    "profile.cross_access",
    "private_session.read",
];

/// Validates plugin manifest fields, API compatibility, and forbidden capabilities (`RPB-DOC-11`).
pub fn validate_manifest(manifest: &PluginManifest) -> Result<(), PluginError> {
    if manifest.id.trim().is_empty() || manifest.id.contains("..") || manifest.id.contains('/') {
        return Err(PluginError::InvalidId(manifest.id.clone()));
    }
    if manifest.api_version != SUPPORTED_API_VERSION {
        return Err(PluginError::UnsupportedApiVersion(manifest.api_version.clone()));
    }
    if !manifest.entrypoint.ends_with(".wasm") || manifest.entrypoint.contains("..") {
        return Err(PluginError::InvalidEntrypoint(manifest.entrypoint.clone()));
    }
    for perm in &manifest.permissions {
        if FORBIDDEN_PERMISSIONS.contains(&perm.as_str()) {
            return Err(PluginError::ForbiddenPermission(perm.clone()));
        }
    }
    Ok(())
}

/// Verifies SHA-256 integrity of a plugin `.wasm` binary before activation.
pub fn verify_wasm_checksum(wasm_bytes: &[u8], expected_hex: &str) -> Result<(), PluginError> {
    let mut hasher = Sha256::new();
    hasher.update(wasm_bytes);
    let actual = format!("{:x}", hasher.finalize());
    if actual != expected_hex.to_ascii_lowercase() {
        return Err(PluginError::ChecksumMismatch);
    }
    Ok(())
}

/// Tracks plugin lifecycle and enforces capability-based permission checks (`RB-18`).
#[derive(Debug, Clone)]
pub struct PluginInstance {
    pub manifest: PluginManifest,
    pub state: PluginState,
    pub memory_limit_mb: u64,
    granted: HashSet<String>,
}

impl PluginInstance {
    pub fn discover(manifest: PluginManifest) -> Result<Self, PluginError> {
        validate_manifest(&manifest)?;
        Ok(Self {
            manifest,
            state: PluginState::AwaitingApproval,
            memory_limit_mb: DEFAULT_MEMORY_LIMIT_MB,
            granted: HashSet::new(),
        })
    }

    pub fn approve_and_activate(&mut self, approved_permissions: Vec<String>) {
        self.granted = approved_permissions
            .into_iter()
            .filter(|p| self.manifest.permissions.contains(p))
            .collect();
        self.state = PluginState::Active;
    }

    pub fn check_capability(&self, capability: &str) -> Result<(), PluginError> {
        if self.state != PluginState::Active {
            return Err(PluginError::Inactive(self.manifest.id.clone()));
        }
        if !self.granted.contains(capability) {
            return Err(PluginError::PermissionDenied(capability.to_string()));
        }
        Ok(())
    }

    pub fn quarantine(&mut self) {
        self.state = PluginState::Quarantined;
        self.granted.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> PluginManifest {
        PluginManifest {
            id: "demo.word-count".into(),
            name: "Word Count".into(),
            version: "1.0.0".into(),
            api_version: "1".into(),
            entrypoint: "plugin.wasm".into(),
            permissions: vec!["browser.read_current_tab".into()],
            checksum_sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into(),
        }
    }

    #[test]
    fn manifest_validation_blocks_forbidden_and_traversal() {
        let mut m = sample_manifest();
        assert!(validate_manifest(&m).is_ok());

        m.permissions.push("vault.read".into());
        assert!(matches!(
            validate_manifest(&m),
            Err(PluginError::ForbiddenPermission(_))
        ));

        let mut m2 = sample_manifest();
        m2.entrypoint = "../evil.wasm".into();
        assert!(matches!(
            validate_manifest(&m2),
            Err(PluginError::InvalidEntrypoint(_))
        ));
    }

    #[test]
    fn plugin_lifecycle_and_checksum_work() {
        let m = sample_manifest();
        assert!(verify_wasm_checksum(b"", &m.checksum_sha256).is_ok());
        assert!(matches!(
            verify_wasm_checksum(b"tampered", &m.checksum_sha256),
            Err(PluginError::ChecksumMismatch)
        ));

        let mut inst = PluginInstance::discover(m).unwrap();
        assert_eq!(inst.state, PluginState::AwaitingApproval);
        assert!(inst.check_capability("browser.read_current_tab").is_err());

        inst.approve_and_activate(vec!["browser.read_current_tab".into()]);
        assert!(inst.check_capability("browser.read_current_tab").is_ok());
        assert!(inst.check_capability("workspace.notes.write").is_err());

        inst.quarantine();
        assert_eq!(inst.state, PluginState::Quarantined);
        assert!(inst.check_capability("browser.read_current_tab").is_err());
    }
}

