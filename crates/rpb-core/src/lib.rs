use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Config parse error: {0}")]
    Config(#[from] toml::de::Error),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StorageMode {
    Portable,
    Local,
}

/// Resolves all application directories relative to executable (Portable) or `%LOCALAPPDATA%` (Local).
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub mode: StorageMode,
    pub root: PathBuf,
    pub data_dir: PathBuf,
    pub database_dir: PathBuf,
    pub profiles_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub config_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub logs_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve(exe_dir: &Path, force_portable: bool) -> Self {
        let is_portable = force_portable || exe_dir.join("portable.marker").exists();
        let (mode, base) = if is_portable {
            (StorageMode::Portable, exe_dir.to_path_buf())
        } else if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            (
                StorageMode::Local,
                PathBuf::from(local_app_data).join("RustPortableBrowser"),
            )
        } else {
            (StorageMode::Portable, exe_dir.to_path_buf())
        };

        let data_dir = base.join("data");
        Self {
            mode,
            root: base.clone(),
            database_dir: data_dir.join("database"),
            profiles_dir: data_dir.join("profiles"),
            cache_dir: data_dir.join("cache"),
            downloads_dir: data_dir.join("downloads"),
            logs_dir: data_dir.join("logs"),
            data_dir,
            config_dir: base.join("config"),
            backups_dir: base.join("backups"),
        }
    }

    pub fn ensure_dirs(&self) -> Result<(), CoreError> {
        for dir in [
            &self.data_dir,
            &self.database_dir,
            &self.profiles_dir,
            &self.cache_dir,
            &self.downloads_dir,
            &self.config_dir,
            &self.backups_dir,
            &self.logs_dir,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

/// Core application configuration (`config/app.toml`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub default_search_engine: String,
    pub home_url: String,
    pub cache_quota_mb: u64,
    pub offline_mode: bool,
    pub telemetry_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_search_engine: "https://duckduckgo.com/?q=".to_string(),
            home_url: "rpb://dashboard".to_string(),
            cache_quota_mb: 1024,
            offline_mode: false,
            telemetry_enabled: false,
        }
    }
}

impl AppConfig {
    pub fn load_or_default(path: &Path) -> Result<Self, CoreError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }
}

/// Structured internal Event Bus (`RPB-DOC-03 §9`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusEvent {
    pub event_type: String,
    pub source_module: String,
    pub payload: serde_json::Value,
}

type Subscriber = Arc<dyn Fn(&BusEvent) + Send + Sync>;

#[derive(Default, Clone)]
pub struct EventBus {
    subscribers: Arc<RwLock<HashMap<String, Vec<Subscriber>>>>,
}

impl EventBus {
    pub fn subscribe(&self, event_type: &str, handler: Subscriber) {
        if let Ok(mut map) = self.subscribers.write() {
            map.entry(event_type.to_string()).or_default().push(handler);
        }
    }

    pub fn publish(&self, event: &BusEvent) {
        if let Ok(map) = self.subscribers.read() {
            if let Some(handlers) = map.get(&event.event_type) {
                for h in handlers {
                    h(event);
                }
            }
        }
    }
}

/// Central Permission Service (`RPB-DOC-06 §6.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionDecision {
    Allow,
    Deny,
}

#[derive(Default, Clone)]
pub struct PermissionService {
    grants: Arc<RwLock<HashMap<String, PermissionDecision>>>,
}

impl PermissionService {
    pub fn set_permission(&self, key: &str, decision: PermissionDecision) {
        if let Ok(mut map) = self.grants.write() {
            map.insert(key.to_string(), decision);
        }
    }

    pub fn check(&self, key: &str) -> PermissionDecision {
        self.grants
            .read()
            .ok()
            .and_then(|m| m.get(key).copied())
            .unwrap_or(PermissionDecision::Deny)
    }
}

/// Redacts secrets from log strings (`RPB-DOC-06 §17`).
pub fn redact_secret(input: &str) -> String {
    if input.len() <= 6 {
        "***".to_string()
    } else {
        format!("{}***{}", &input[..2], &input[input.len() - 2..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn paths_resolve_portable_and_local() {
        let exe = PathBuf::from(r"D:\Bro-mce");
        let p = AppPaths::resolve(&exe, true);
        assert_eq!(p.mode, StorageMode::Portable);
        assert_eq!(p.database_dir, PathBuf::from(r"D:\Bro-mce\data\database"));
    }

    #[test]
    fn event_bus_and_permissions_work() {
        let bus = EventBus::default();
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_clone = hits.clone();
        bus.subscribe(
            "browser.navigation.completed",
            Arc::new(move |_| {
                hits_clone.fetch_add(1, Ordering::SeqCst);
            }),
        );
        bus.publish(&BusEvent {
            event_type: "browser.navigation.completed".into(),
            source_module: "RB-01".into(),
            payload: serde_json::json!({ "tab_id": 1 }),
        });
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        let perms = PermissionService::default();
        assert_eq!(perms.check("vault.read"), PermissionDecision::Deny);
        perms.set_permission("vault.read", PermissionDecision::Allow);
        assert_eq!(perms.check("vault.read"), PermissionDecision::Allow);
        assert_eq!(redact_secret("sk-1234567890"), "sk***90");
    }
}

