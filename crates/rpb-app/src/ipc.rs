use serde::{Deserialize, Serialize};

/// Maximum accepted IPC payload size (64 KB) per `RPB-DOC-03 §8.3`.
pub const MAX_IPC_PAYLOAD_BYTES: usize = 64 * 1024;

fn default_profile_id() -> String {
    "default".to_string()
}

/// Validates a profile identifier so it cannot traverse directories or inject unexpected paths.
pub fn sanitize_profile_id(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(format!("Invalid profile_id length: '{raw}'"));
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(format!("Invalid characters in profile_id: '{raw}'"));
    }
    Ok(trimmed.to_string())
}

/// Validates a single download filename so it cannot escape `data/downloads/`.
pub fn sanitize_filename(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 180
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
    {
        return Err(format!("Invalid download filename: '{raw}'"));
    }
    Ok(trimmed.to_string())
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "command", content = "payload", rename_all = "snake_case")]
pub enum IpcCommand {
    #[serde(rename = "browser.navigate")]
    BrowserNavigate {
        tab_id: u64,
        url: String,
        #[serde(default = "default_profile_id")]
        profile_id: String,
    },
    #[serde(rename = "browser.new_tab")]
    BrowserNewTab {
        url: Option<String>,
        #[serde(default = "default_profile_id")]
        profile_id: String,
    },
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
    #[serde(rename = "security.scan_passive")]
    SecurityScanPassive { url: String },
    #[serde(rename = "security.vault_status")]
    SecurityVaultStatus,
    #[serde(rename = "security.vault_unlock")]
    SecurityVaultUnlock { master_password: String },
    #[serde(rename = "security.vault_lock")]
    SecurityVaultLock,
    #[serde(rename = "security.vault_list")]
    SecurityVaultList,
    #[serde(rename = "security.vault_add")]
    SecurityVaultAdd {
        id: String,
        label: String,
        username: Option<String>,
        secret: String,
        master_password: String,
    },
    #[serde(rename = "downloads.list")]
    DownloadsList,
    #[serde(rename = "downloads.enqueue")]
    DownloadsEnqueue { url: String, filename: String },
    #[serde(rename = "workspace.list_notes")]
    WorkspaceListNotes { profile_id: String },
    #[serde(rename = "workspace.add_note")]
    WorkspaceAddNote {
        profile_id: String,
        title: String,
        body: String,
    },
    #[serde(rename = "workspace.delete_note")]
    WorkspaceDeleteNote { profile_id: String, id: i64 },
    #[serde(rename = "workspace.list_tasks")]
    WorkspaceListTasks { profile_id: String },
    #[serde(rename = "workspace.add_task")]
    WorkspaceAddTask { profile_id: String, title: String },
    #[serde(rename = "workspace.toggle_task")]
    WorkspaceToggleTask {
        profile_id: String,
        id: i64,
        completed: bool,
    },
    #[serde(rename = "workspace.delete_task")]
    WorkspaceDeleteTask { profile_id: String, id: i64 },
    #[serde(rename = "ai.status")]
    AiStatus,
    #[serde(rename = "ai.set_enabled")]
    AiSetEnabled { enabled: bool },
    #[serde(rename = "ai.route_preview")]
    AiRoutePreview {
        privacy: String,
        offline: bool,
        is_private_session: bool,
        user_consented: bool,
    },
    #[serde(rename = "system.runtime_info")]
    SystemRuntimeInfo,
    #[serde(rename = "system.ping")]
    SystemPing,
}

impl IpcCommand {
    pub fn is_privileged(&self) -> bool {
        matches!(
            self,
            IpcCommand::StorageAddBookmark { .. }
                | IpcCommand::SecurityVaultUnlock { .. }
                | IpcCommand::SecurityVaultLock
                | IpcCommand::SecurityVaultList
                | IpcCommand::SecurityVaultAdd { .. }
                | IpcCommand::DownloadsEnqueue { .. }
                | IpcCommand::WorkspaceAddNote { .. }
                | IpcCommand::WorkspaceDeleteNote { .. }
                | IpcCommand::WorkspaceAddTask { .. }
                | IpcCommand::WorkspaceToggleTask { .. }
                | IpcCommand::WorkspaceDeleteTask { .. }
                | IpcCommand::AiSetEnabled { .. }
        )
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl IpcResponse {
    pub fn ok(request_id: String, data: Option<serde_json::Value>) -> Self {
        Self {
            request_id,
            status: "ok",
            data,
            error: None,
        }
    }

    pub fn err(request_id: String, error: impl Into<String>) -> Self {
        Self {
            request_id,
            status: "error",
            data: None,
            error: Some(error.into()),
        }
    }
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
        match parsed.command {
            IpcCommand::BrowserNavigate { profile_id, .. } => assert_eq!(profile_id, "default"),
            _ => panic!("Expected BrowserNavigate"),
        }
    }

    #[test]
    fn ipc_router_accepts_explicit_profile_id_and_rejects_traversal() {
        let raw = r#"{"request_id":"req-p","command":"browser.new_tab","payload":{"url":"https://example.com","profile_id":"work"}}"#;
        let parsed = parse_ipc_message("http://rpb.localhost", raw).unwrap();
        match parsed.command {
            IpcCommand::BrowserNewTab { profile_id, .. } => assert_eq!(profile_id, "work"),
            _ => panic!("Expected BrowserNewTab"),
        }

        assert_eq!(sanitize_profile_id("work-01").unwrap(), "work-01");
        assert!(sanitize_profile_id("../default").is_err());
        assert!(sanitize_profile_id("").is_err());
        assert!(sanitize_profile_id("a/b").is_err());

        assert_eq!(sanitize_filename("report.pdf").unwrap(), "report.pdf");
        assert!(sanitize_filename("../evil.exe").is_err());
        assert!(sanitize_filename("sub/file.zip").is_err());
        assert!(sanitize_filename("C:\\win.ini").is_err());
    }

    #[test]
    fn ipc_response_serializes_correlated_payload() {
        let ok = IpcResponse::ok("req-42".into(), Some(serde_json::json!({ "tab_id": 2 })));
        let json = serde_json::to_value(&ok).unwrap();
        assert_eq!(json["request_id"], "req-42");
        assert_eq!(json["status"], "ok");
        assert_eq!(json["data"]["tab_id"], 2);
        assert!(json.get("error").is_none());

        let err = IpcResponse::err("req-43".into(), "boom");
        let ejson = serde_json::to_value(&err).unwrap();
        assert_eq!(ejson["status"], "error");
        assert_eq!(ejson["error"], "boom");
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

