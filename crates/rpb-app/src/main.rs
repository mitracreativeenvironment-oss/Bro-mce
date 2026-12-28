mod ipc;

use ipc::parse_ipc_message;
use rpb_core::{AppConfig, AppPaths, EventBus, PermissionService};
use rpb_engine::{EngineCapabilities, TabManager};
use rpb_storage::StorageManager;

fn main() {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap());

    let paths = AppPaths::resolve(&exe_dir, false);
    let _config = AppConfig::load_or_default(&paths.config_dir.join("app.toml"))
        .expect("Failed to load app config");
    let storage = StorageManager::open(&paths).expect("Failed to initialize storage");
    storage
        .create_profile("default", "Default", true)
        .expect("Failed to create default profile");

    let _bus = EventBus::default();
    let _permissions = PermissionService::default();
    let mut tabs = TabManager::default();
    let _initial_tab = tabs.open_tab("default", "https://example.com");
    let caps = EngineCapabilities::default();

    // Smoke-check IPC parser contract at startup in debug logs.
    let _ = parse_ipc_message("rpb://chrome", r#"{"request_id":"boot","command":"system.ping"}"#);

    println!(
        "Rust Portable Browser (rpb-app) initialized in {:?} mode | engine={} | root={}",
        paths.mode,
        caps.engine_name,
        paths.root.display()
    );
}
