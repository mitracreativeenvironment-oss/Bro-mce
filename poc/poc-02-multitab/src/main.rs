use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::{Rect, WebView, WebViewBuilder};

const CHROME_HEIGHT: f64 = 92.0;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum ChromeCommand {
    NewTab { url: Option<String> },
    SwitchTab { tab_id: u64 },
    CloseTab { tab_id: u64 },
    Navigate { url: String },
    Reload,
    SetOverlay { open: bool },
}

#[derive(Debug, Serialize)]
struct TabSummary {
    id: u64,
    url: String,
    active: bool,
}

#[derive(Debug)]
enum UserEvent {
    Command(ChromeCommand),
}

struct TabEntry {
    url: String,
    webview: WebView,
}

fn content_rect(size: tao::dpi::PhysicalSize<u32>, scale_factor: f64) -> Rect {
    let logical_w = (size.width as f64) / scale_factor;
    let logical_h = ((size.height as f64) / scale_factor - CHROME_HEIGHT).max(100.0);
    Rect {
        position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
        size: LogicalSize::new(logical_w, logical_h).into(),
    }
}

fn chrome_rect(size: tao::dpi::PhysicalSize<u32>, scale_factor: f64, overlay_open: bool) -> Rect {
    let logical_w = (size.width as f64) / scale_factor;
    let logical_h = if overlay_open {
        ((size.height as f64) / scale_factor).max(CHROME_HEIGHT)
    } else {
        CHROME_HEIGHT
    };
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(logical_w, logical_h).into(),
    }
}

fn normalize_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Some(trimmed.to_string())
    } else {
        Some(format!("https://{trimmed}"))
    }
}

fn build_content_webview(
    window: &tao::window::Window,
    url: &str,
    bounds: Rect,
) -> wry::Result<WebView> {
    // Security rule (PoC-02): Content WebViews have NO privileged IPC handler.
    WebViewBuilder::new()
        .with_url(url)
        .with_bounds(bounds)
        .build_as_child(window)
}

fn push_tabs_to_chrome(chrome: &WebView, tabs: &HashMap<u64, TabEntry>, order: &[u64], active_id: Option<u64>) {
    let list: Vec<TabSummary> = order
        .iter()
        .filter_map(|id| {
            tabs.get(id).map(|t| TabSummary {
                id: *id,
                url: t.url.clone(),
                active: Some(*id) == active_id,
            })
        })
        .collect();
    if let Ok(json) = serde_json::to_string(&list) {
        let script = format!("window.__rpbRenderTabs({json});");
        let _ = chrome.evaluate_script(&script);
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Rust Portable Browser — PoC-02/03 (Multi-Tab + Overlay)")
        .with_inner_size(LogicalSize::new(1280.0, 840.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let chrome_html = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <style>
    * { box-sizing: border-box; font-family: system-ui, -apple-system, Segoe UI, sans-serif; }
    html, body { margin: 0; padding: 0; background: #0f172a; color: #e2e8f0; overflow: hidden; }
    .tabs {
      display: flex; align-items: center; gap: 6px;
      height: 40px; padding: 6px 10px 0; background: #020617; border-bottom: 1px solid #1e293b;
    }
    .tab {
      display: flex; align-items: center; gap: 8px;
      padding: 5px 10px; border-radius: 6px 6px 0 0;
      background: #1e293b; color: #94a3b8; font-size: 12px; cursor: pointer;
      max-width: 220px;
    }
    .tab.active { background: #0f172a; color: #f8fafc; border: 1px solid #334155; border-bottom: none; }
    .tab span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .close-btn { border: none; background: transparent; color: #94a3b8; cursor: pointer; padding: 0 2px; }
    .close-btn:hover { color: #f87171; }
    .new-tab {
      border: 1px solid #334155; background: #1e293b; color: #e2e8f0;
      border-radius: 6px; padding: 3px 10px; cursor: pointer; font-size: 13px;
    }
    .toolbar {
      display: flex; align-items: center; gap: 8px;
      height: 52px; padding: 8px 12px; background: #0f172a; border-bottom: 1px solid #1e293b;
    }
    .toolbar button {
      padding: 6px 10px; border-radius: 6px; border: 1px solid #334155;
      background: #1e293b; color: #e2e8f0; cursor: pointer; font-size: 12px;
    }
    .toolbar input {
      flex: 1; padding: 7px 12px; border-radius: 6px;
      border: 1px solid #334155; background: #020617; color: #f8fafc; font-size: 13px;
    }
    #overlay {
      display: none; position: fixed; inset: 92px 0 0 0;
      background: rgba(2, 6, 23, 0.85); padding: 28px;
    }
    #overlay.open { display: block; }
    .palette {
      max-width: 560px; margin: 0 auto; background: #1e293b;
      border: 1px solid #475569; border-radius: 10px; padding: 16px;
    }
    .palette h3 { margin: 0 0 8px; font-size: 15px; }
    .palette p { margin: 0 0 12px; font-size: 12px; color: #94a3b8; }
  </style>
</head>
<body>
  <div class="tabs" id="tabs"></div>
  <div class="toolbar">
    <button onclick="send({ cmd: 'reload' })">Reload</button>
    <input id="omnibox" type="text" placeholder="Enter URL (e.g. https://example.com) and press Enter" />
    <button onclick="navigate()">Go</button>
    <button onclick="toggleOverlay()">Command Center</button>
  </div>
  <div id="overlay">
    <div class="palette">
      <h3>Universal Command Center (Z-Order Overlay Test)</h3>
      <p>Verifies that trusted browser UI overlays are never occluded by WebView2 content.</p>
      <button onclick="openPreset('https://example.com')">Open example.com</button>
      <button onclick="openPreset('https://www.rust-lang.org')">Open rust-lang.org</button>
      <button onclick="toggleOverlay()">Close</button>
    </div>
  </div>
  <script>
    let overlayOpen = false;
    function send(obj) { window.ipc.postMessage(JSON.stringify(obj)); }
    function navigate() {
      const url = document.getElementById('omnibox').value;
      send({ cmd: 'navigate', url });
    }
    function toggleOverlay() {
      overlayOpen = !overlayOpen;
      document.getElementById('overlay').classList.toggle('open', overlayOpen);
      send({ cmd: 'set_overlay', open: overlayOpen });
    }
    function openPreset(url) {
      toggleOverlay();
      send({ cmd: 'new_tab', url });
    }
    document.getElementById('omnibox').addEventListener('keydown', (e) => {
      if (e.key === 'Enter') navigate();
    });
    window.__rpbRenderTabs = (tabs) => {
      const el = document.getElementById('tabs');
      el.innerHTML = '';
      for (const t of tabs) {
        const div = document.createElement('div');
        div.className = 'tab' + (t.active ? ' active' : '');
        div.onclick = () => send({ cmd: 'switch_tab', tab_id: t.id });
        const label = document.createElement('span');
        label.textContent = t.url.replace(/^https?:\/\//, '');
        const close = document.createElement('button');
        close.className = 'close-btn';
        close.textContent = '×';
        close.onclick = (e) => { e.stopPropagation(); send({ cmd: 'close_tab', tab_id: t.id }); };
        div.appendChild(label);
        div.appendChild(close);
        el.appendChild(div);
        if (t.active) document.getElementById('omnibox').value = t.url;
      }
      const add = document.createElement('button');
      add.className = 'new-tab';
      add.textContent = '+';
      add.onclick = () => send({ cmd: 'new_tab', url: 'https://example.com' });
      el.appendChild(add);
    };
  </script>
</body>
</html>"#;

    let init_size = window.inner_size();
    let scale = window.scale_factor();

    let ipc_proxy = proxy.clone();
    let chrome = WebViewBuilder::new()
        .with_html(chrome_html)
        .with_bounds(chrome_rect(init_size, scale, false))
        .with_ipc_handler(move |req| {
            // Strict IPC validation (PoC-02): reject unknown/malformed commands.
            match serde_json::from_str::<ChromeCommand>(req.body()) {
                Ok(cmd) => {
                    let _ = ipc_proxy.send_event(UserEvent::Command(cmd));
                }
                Err(err) => {
                    eprintln!("[IPC REJECTED] invalid command: {err}");
                }
            }
        })
        .build_as_child(&window)?;

    let mut next_tab_id: u64 = 1;
    let mut tabs: HashMap<u64, TabEntry> = HashMap::new();
    let mut tab_order: Vec<u64> = Vec::new();
    let mut overlay_open = false;

    // Create initial tab
    let initial_url = "https://example.com";
    let wv = build_content_webview(&window, initial_url, content_rect(init_size, scale))?;
    tabs.insert(
        next_tab_id,
        TabEntry {
            url: initial_url.to_string(),
            webview: wv,
        },
    );
    tab_order.push(next_tab_id);
    let mut active_tab = Some(next_tab_id);
    next_tab_id += 1;
    push_tabs_to_chrome(&chrome, &tabs, &tab_order, active_tab);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                let s = window.scale_factor();
                let _ = chrome.set_bounds(chrome_rect(new_size, s, overlay_open));
                let c_rect = content_rect(new_size, s);
                for tab in tabs.values() {
                    let _ = tab.webview.set_bounds(c_rect);
                }
            }
            Event::UserEvent(UserEvent::Command(cmd)) => match cmd {
                ChromeCommand::NewTab { url } => {
                    let target = url
                        .as_deref()
                        .and_then(normalize_url)
                        .unwrap_or_else(|| "https://example.com".to_string());
                    let s = window.scale_factor();
                    let sz = window.inner_size();
                    if let Ok(wv) = build_content_webview(&window, &target, content_rect(sz, s)) {
                        if let Some(prev) = active_tab.and_then(|id| tabs.get(&id)) {
                            let _ = prev.webview.set_visible(false);
                        }
                        let id = next_tab_id;
                        next_tab_id += 1;
                        tabs.insert(id, TabEntry { url: target, webview: wv });
                        tab_order.push(id);
                        active_tab = Some(id);
                        if overlay_open {
                            let _ = tabs[&id].webview.set_visible(false);
                        }
                        push_tabs_to_chrome(&chrome, &tabs, &tab_order, active_tab);
                    }
                }
                ChromeCommand::SwitchTab { tab_id } => {
                    if tabs.contains_key(&tab_id) {
                        if let Some(prev) = active_tab.and_then(|id| tabs.get(&id)) {
                            let _ = prev.webview.set_visible(false);
                        }
                        active_tab = Some(tab_id);
                        if !overlay_open {
                            let _ = tabs[&tab_id].webview.set_visible(true);
                        }
                        push_tabs_to_chrome(&chrome, &tabs, &tab_order, active_tab);
                    }
                }
                ChromeCommand::CloseTab { tab_id } => {
                    if tab_order.len() > 1 && tabs.remove(&tab_id).is_some() {
                        tab_order.retain(|&id| id != tab_id);
                        if active_tab == Some(tab_id) {
                            active_tab = tab_order.last().copied();
                            if !overlay_open {
                                if let Some(new_active) = active_tab.and_then(|id| tabs.get(&id)) {
                                    let _ = new_active.webview.set_visible(true);
                                }
                            }
                        }
                        push_tabs_to_chrome(&chrome, &tabs, &tab_order, active_tab);
                    }
                }
                ChromeCommand::Navigate { url } => {
                    if let (Some(id), Some(valid_url)) = (active_tab, normalize_url(&url)) {
                        if let Some(tab) = tabs.get_mut(&id) {
                            tab.url = valid_url.clone();
                            let _ = tab.webview.load_url(&valid_url);
                            push_tabs_to_chrome(&chrome, &tabs, &tab_order, active_tab);
                        }
                    }
                }
                ChromeCommand::Reload => {
                    if let Some(tab) = active_tab.and_then(|id| tabs.get(&id)) {
                        let _ = tab.webview.evaluate_script("window.location.reload()");
                    }
                }
                ChromeCommand::SetOverlay { open } => {
                    overlay_open = open;
                    let s = window.scale_factor();
                    let sz = window.inner_size();
                    let _ = chrome.set_bounds(chrome_rect(sz, s, overlay_open));
                    if let Some(tab) = active_tab.and_then(|id| tabs.get(&id)) {
                        let _ = tab.webview.set_visible(!overlay_open);
                    }
                }
            },
            _ => {}
        }
    });
}

