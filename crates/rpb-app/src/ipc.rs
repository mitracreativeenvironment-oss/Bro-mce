use serde::{Deserialize, Serialize};

/// Maximum accepted IPC payload size (64 KB) per `RPB-DOC-03 §8.3`.
pub const MAX_IPC_PAYLOAD_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "command", content = "payload", rename_all = "snake_case")]
pub enum IpcCommand {
    #[serde(rename = "browser.navigate")]
    BrowserNavigate { tab_id: u64, url: String },
    #[serde(rename = "browser.new_tab")]
    BrowserNewTab { url: Option<String> },
    #[serde(rename = "browser.close_tab")]
    BrowserCloseTab { tab_id: u64 },
    #[serde(rename = "browser.reload")]
    BrowserReload { tab_id: u64 },
    #[serde(rename = "browser.go_back")]
    BrowserGoBack { tab_id: u64 },
    #[serde(rename = "browser.go_forward")]
    BrowserGoForward { tab_id: u64 },
    #[serde(rename = "browser.switch_tab")]
    BrowserSwitchTab { tab_id: u64 },
    #[serde(rename = "ui.set_overlay")]
    UiSetOverlay { open: bool },
    #[serde(rename = "storage.add_bookmark")]
    StorageAddBookmark {
        profile_id: String,
        title: String,
        url: String,
    },
    #[serde(rename = "storage.list_bookmarks")]
    StorageListBookmarks { profile_id: String },
    #[serde(rename = "storage.list_history")]
    StorageListHistory { profile_id: String },
    #[serde(rename = "system.ping")]
    SystemPing,
}

impl IpcCommand {
    pub fn is_privileged(&self) -> bool {
        matches!(self, IpcCommand::StorageAddBookmark { .. })
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IpcEnvelope {
    pub request_id: String,
    #[serde(flatten)]
    pub command: IpcCommand,
}

#[derive(Debug, Clone, Serialize)]
pub struct IpcResponse {
    pub request_id: String,
    pub status: &'static str,
    pub error: Option<String>,
}

/// Validates origin, payload size, and JSON schema for incoming IPC messages (`ADR-005`).
pub fn parse_ipc_message(origin: &str, raw_body: &str) -> Result<IpcEnvelope, String> {
    if origin != "rpb://chrome" && origin != "http://rpb.localhost" {
        return Err(format!("Untrusted IPC origin: {origin}"));
    }
    if raw_body.len() > MAX_IPC_PAYLOAD_BYTES {
        return Err("IPC payload exceeds maximum allowed size".to_string());
    }
    let env: IpcEnvelope =
        serde_json::from_str(raw_body).map_err(|e| format!("Invalid IPC command: {e}"))?;
    if env.request_id.trim().is_empty() {
        return Err("Missing request_id".to_string());
    }
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_router_accepts_valid_chrome_command() {
        let raw = r#"{"request_id":"req-1","command":"browser.navigate","payload":{"tab_id":1,"url":"https://example.com"}}"#;
        let parsed = parse_ipc_message("rpb://chrome", raw).unwrap();
        assert_eq!(parsed.request_id, "req-1");
        assert!(!parsed.command.is_privileged());
    }

    #[test]
    fn ipc_router_rejects_untrusted_origin() {
        let raw = r#"{"request_id":"req-2","command":"system.ping"}"#;
        let err = parse_ipc_message("https://evil.example", raw).unwrap_err();
        assert!(err.contains("Untrusted IPC origin"));
    }

    #[test]
    fn ipc_router_rejects_oversized_payload() {
        let huge = "a".repeat(MAX_IPC_PAYLOAD_BYTES + 10);
        let err = parse_ipc_message("rpb://chrome", &huge).unwrap_err();
        assert!(err.contains("exceeds maximum allowed size"));
    }
}

