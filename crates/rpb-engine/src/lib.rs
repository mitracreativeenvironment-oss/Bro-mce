use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tao::window::Window;
use thiserror::Error;
use wry::{Rect, WebContext, WebView, WebViewBuilder};

pub type ViewId = u64;
pub type TabId = u64;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("WebView error: {0}")]
    WebView(#[from] wry::Error),
    #[error("View not found: {0}")]
    ViewNotFound(ViewId),
    #[error("Navigation blocked by policy: {0}")]
    BlockedUrl(String),
}

/// Abstract browser engine contract (`RPB-DOC-03 §6.2`, `ADR-002`).
pub trait BrowserEngine {
    fn navigate(&mut self, view_id: ViewId, url: &str) -> Result<(), EngineError>;
    fn go_back(&self, view_id: ViewId) -> Result<(), EngineError>;
    fn go_forward(&self, view_id: ViewId) -> Result<(), EngineError>;
    fn reload(&self, view_id: ViewId) -> Result<(), EngineError>;
    fn set_visible(&self, view_id: ViewId, visible: bool) -> Result<(), EngineError>;
    fn set_bounds(&self, view_id: ViewId, rect: Rect) -> Result<(), EngineError>;
    fn close_view(&mut self, view_id: ViewId) -> Result<(), EngineError>;
}

/// WebView2 capability discovery (`RPB-DOC-03 §6.3`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineCapabilities {
    pub engine_name: String,
    pub multi_profile: bool,
    pub isolated_storage: bool,
    pub devtools: bool,
    pub custom_protocol: bool,
}

impl Default for EngineCapabilities {
    fn default() -> Self {
        Self {
            engine_name: "Microsoft WebView2 (wry)".to_string(),
            multi_profile: true,
            isolated_storage: true,
            devtools: true,
            custom_protocol: true,
        }
    }
}

/// Navigation event emitted by the engine (`RB-01-019`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationEvent {
    pub view_id: ViewId,
    pub url: String,
    pub allowed: bool,
    pub reason: Option<String>,
}

/// Basic download request record (`RB-01-016`, `RB-13-001`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DownloadStatus {
    Queued,
    InProgress,
    Completed,
    Blocked,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub destination: PathBuf,
    pub status: DownloadStatus,
}

#[derive(Default)]
pub struct DownloadTracker {
    items: HashMap<u64, DownloadItem>,
    next_id: u64,
}

impl DownloadTracker {
    pub fn enqueue(&mut self, url: &str, destination: PathBuf) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.items.insert(
            id,
            DownloadItem {
                id,
                url: url.to_string(),
                destination,
                status: DownloadStatus::Queued,
            },
        );
        id
    }

    pub fn update_status(&mut self, id: u64, status: DownloadStatus) -> bool {
        if let Some(item) = self.items.get_mut(&id) {
            item.status = status;
            true
        } else {
            false
        }
    }

    pub fn list(&self) -> Vec<&DownloadItem> {
        self.items.values().collect()
    }
}

/// Validates navigation URLs before forwarding to WebView2 (`RB-01-018`).
pub fn is_allowed_navigation_url(raw: &str) -> bool {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return false;
    }
    // Block dangerous schemes in content views.
    if trimmed.starts_with("javascript:")
        || trimmed.starts_with("vbscript:")
        || trimmed.starts_with("file:")
    {
        return false;
    }
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("about:blank")
}

/// WebView2 implementation backed by `wry` (`ADR-002`).
#[derive(Default)]
pub struct WebView2Adapter {
    views: HashMap<ViewId, WebView>,
    next_id: ViewId,
    pub capabilities: EngineCapabilities,
}

impl WebView2Adapter {
    pub fn create_content_view(
        &mut self,
        window: &Window,
        context: Option<&mut WebContext>,
        url: &str,
        bounds: Rect,
    ) -> Result<ViewId, EngineError> {
        if !is_allowed_navigation_url(url) {
            return Err(EngineError::BlockedUrl(url.to_string()));
        }
        let builder = match context {
            Some(ctx) => WebViewBuilder::with_web_context(ctx),
            None => WebViewBuilder::new(),
        };
        // Security boundary (`ADR-005`): Content WebViews have NO privileged IPC handler.
        let webview = builder
            .with_url(url)
            .with_bounds(bounds)
            .build_as_child(window)?;
        self.next_id += 1;
        let id = self.next_id;
        self.views.insert(id, webview);
        Ok(id)
    }

    /// Recovers from a failed/crashed view by dropping its handle cleanly (`RB-01-020`).
    pub fn recover_drop_view(&mut self, view_id: ViewId) -> bool {
        self.views.remove(&view_id).is_some()
    }
}

impl BrowserEngine for WebView2Adapter {
    fn navigate(&mut self, view_id: ViewId, url: &str) -> Result<(), EngineError> {
        if !is_allowed_navigation_url(url) {
            return Err(EngineError::BlockedUrl(url.to_string()));
        }
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.load_url(url)?;
        Ok(())
    }

    fn go_back(&self, view_id: ViewId) -> Result<(), EngineError> {
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.evaluate_script("window.history.back()")?;
        Ok(())
    }

    fn go_forward(&self, view_id: ViewId) -> Result<(), EngineError> {
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.evaluate_script("window.history.forward()")?;
        Ok(())
    }

    fn reload(&self, view_id: ViewId) -> Result<(), EngineError> {
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.evaluate_script("window.location.reload()")?;
        Ok(())
    }

    fn set_visible(&self, view_id: ViewId, visible: bool) -> Result<(), EngineError> {
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.set_visible(visible)?;
        Ok(())
    }

    fn set_bounds(&self, view_id: ViewId, rect: Rect) -> Result<(), EngineError> {
        let view = self
            .views
            .get(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        view.set_bounds(rect)?;
        Ok(())
    }

    fn close_view(&mut self, view_id: ViewId) -> Result<(), EngineError> {
        self.views
            .remove(&view_id)
            .ok_or(EngineError::ViewNotFound(view_id))?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabState {
    pub id: TabId,
    pub profile_id: String,
    pub url: String,
    pub title: String,
    pub is_pinned: bool,
    pub is_suspended: bool,
    pub group: Option<String>,
}

/// Manages tab lifecycle, pinning, grouping, suspension, and closed-tab restoration (`RB-01`).
#[derive(Default)]
pub struct TabManager {
    tabs: HashMap<TabId, TabState>,
    order: Vec<TabId>,
    active_tab: Option<TabId>,
    closed_history: Vec<TabState>,
    next_id: TabId,
}

impl TabManager {
    pub fn open_tab(&mut self, profile_id: &str, url: &str) -> TabId {
        self.next_id += 1;
        let id = self.next_id;
        self.tabs.insert(
            id,
            TabState {
                id,
                profile_id: profile_id.to_string(),
                url: url.to_string(),
                title: url.to_string(),
                is_pinned: false,
                is_suspended: false,
                group: None,
            },
        );
        self.order.push(id);
        self.active_tab = Some(id);
        id
    }

    pub fn close_tab(&mut self, tab_id: TabId) -> Option<TabState> {
        let removed = self.tabs.remove(&tab_id)?;
        self.order.retain(|&id| id != tab_id);
        self.closed_history.push(removed.clone());
        if self.active_tab == Some(tab_id) {
            self.active_tab = self.order.last().copied();
        }
        Some(removed)
    }

    pub fn restore_last_closed(&mut self) -> Option<TabId> {
        let prev = self.closed_history.pop()?;
        let id = self.open_tab(&prev.profile_id, &prev.url);
        if let Some(tab) = self.tabs.get_mut(&id) {
            tab.is_pinned = prev.is_pinned;
            tab.group = prev.group;
        }
        Some(id)
    }

    pub fn set_pinned(&mut self, tab_id: TabId, pinned: bool) {
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.is_pinned = pinned;
        }
    }

    pub fn set_group(&mut self, tab_id: TabId, group: Option<String>) {
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.group = group;
        }
    }

    pub fn set_suspended(&mut self, tab_id: TabId, suspended: bool) {
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.is_suspended = suspended;
        }
    }

    pub fn set_active_tab(&mut self, tab_id: TabId) -> bool {
        if self.tabs.contains_key(&tab_id) {
            self.active_tab = Some(tab_id);
            true
        } else {
            false
        }
    }

    pub fn update_url(&mut self, tab_id: TabId, url: &str, title: &str) {
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.url = url.to_string();
            tab.title = title.to_string();
        }
    }

    pub fn get_tab(&self, tab_id: TabId) -> Option<&TabState> {
        self.tabs.get(&tab_id)
    }

    pub fn profile_of(&self, tab_id: TabId) -> Option<&str> {
        self.tabs.get(&tab_id).map(|t| t.profile_id.as_str())
    }

    pub fn active_tab(&self) -> Option<TabId> {
        self.active_tab
    }

    pub fn list_tabs(&self) -> Vec<&TabState> {
        self.order
            .iter()
            .filter_map(|id| self.tabs.get(id))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_manager_lifecycle_pin_group_restore() {
        let mut tm = TabManager::default();
        let t1 = tm.open_tab("default", "https://example.com");
        let t2 = tm.open_tab("default", "https://rust-lang.org");
        assert_eq!(tm.active_tab(), Some(t2));

        tm.set_pinned(t1, true);
        tm.set_group(t2, Some("Research".into()));
        tm.close_tab(t2);
        assert_eq!(tm.active_tab(), Some(t1));

        let restored = tm.restore_last_closed().unwrap();
        let list = tm.list_tabs();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].id, restored);
        assert_eq!(list[1].group.as_deref(), Some("Research"));
    }

    #[test]
    fn navigation_policy_blocks_dangerous_schemes() {
        assert!(is_allowed_navigation_url("https://example.com"));
        assert!(is_allowed_navigation_url("http://localhost:8080"));
        assert!(is_allowed_navigation_url("about:blank"));
        assert!(!is_allowed_navigation_url("javascript:alert(1)"));
        assert!(!is_allowed_navigation_url("file:///C:/Windows/win.ini"));
        assert!(!is_allowed_navigation_url(""));
    }

    #[test]
    fn download_tracker_records_lifecycle() {
        let mut tracker = DownloadTracker::default();
        let id = tracker.enqueue("https://example.com/a.zip", PathBuf::from("downloads/a.zip"));
        assert_eq!(tracker.list().len(), 1);
        assert!(tracker.update_status(id, DownloadStatus::Completed));
        assert_eq!(tracker.list()[0].status, DownloadStatus::Completed);
    }
}
