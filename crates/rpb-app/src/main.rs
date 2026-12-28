mod ipc;

use ipc::{parse_ipc_message, IpcCommand};
use rpb_core::{AppConfig, AppPaths, EventBus, PermissionService};
use rpb_engine::{BrowserEngine, EngineCapabilities, TabManager, ViewId, WebView2Adapter};
use rpb_storage::StorageManager;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::{
    http::{header::CONTENT_TYPE, Response, StatusCode},
    Rect, WebViewBuilder,
};

const CHROME_HEIGHT: f64 = 89.0;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
}

fn find_frontend_dist(exe_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        exe_dir.join("app").join("frontend"),
        exe_dir.join("..").join("..").join("frontend").join("dist"),
        PathBuf::from("frontend").join("dist"),
    ];
    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

fn mime_for_path(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".json") {
        "application/json"
    } else {
        "application/octet-stream"
    }
}

fn chrome_rect(size: tao::dpi::PhysicalSize<u32>, scale: f64, show_full: bool) -> Rect {
    let w = (size.width as f64) / scale;
    let h = if show_full {
        (size.height as f64) / scale
    } else {
        CHROME_HEIGHT
    };
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(w, h.max(CHROME_HEIGHT)).into(),
    }
}

fn content_rect(size: tao::dpi::PhysicalSize<u32>, scale: f64) -> Rect {
    let w = (size.width as f64) / scale;
    let h = ((size.height as f64) / scale - CHROME_HEIGHT).max(80.0);
    Rect {
        position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
        size: LogicalSize::new(w, h).into(),
    }
}

fn main() -> wry::Result<()> {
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
    let caps = EngineCapabilities::default();
    let dist_dir = find_frontend_dist(&exe_dir);

    println!(
        "Rust Portable Browser (rpb-app) starting | mode={:?} | engine={} | frontend={:?}",
        paths.mode, caps.engine_name, dist_dir
    );

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Rust Portable Browser — v0.1.0")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .build(&event_loop)
        .expect("Failed to build main window");

    let init_size = window.inner_size();
    let scale = window.scale_factor();

    let asset_root = dist_dir.clone();
    let ipc_proxy = proxy.clone();

    let mut chrome_builder = WebViewBuilder::new()
        .with_bounds(chrome_rect(init_size, scale, true))
        .with_custom_protocol("rpb".into(), move |_id, request| {
            let req_path = request.uri().path().trim_start_matches('/');
            let rel = if req_path.is_empty() {
                "index.html"
            } else {
                req_path
            };
            // Prevent path traversal.
            if rel.contains("..") {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(b"Invalid path".to_vec().into())
                    .unwrap();
            }
            if let Some(root) = &asset_root {
                let target = root.join(rel);
                if let Ok(bytes) = std::fs::read(&target) {
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(CONTENT_TYPE, mime_for_path(rel))
                        .body(bytes.into())
                        .unwrap();
                }
            }
            Response::builder()
                .status(StatusCode::OK)
                .header(CONTENT_TYPE, "text/html; charset=utf-8")
                .body(
                    b"<h1>Rust Portable Browser</h1><p>frontend/dist not found. Run <code>npm run build</code> in <code>frontend/</code>.</p>"
                        .to_vec()
                        .into(),
                )
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        });

    chrome_builder = chrome_builder.with_url("http://rpb.localhost/");
    let chrome = chrome_builder.build_as_child(&window)?;

    let mut engine = WebView2Adapter::default();
    let mut tabs = TabManager::default();
    let mut tab_views: HashMap<u64, ViewId> = HashMap::new();
    let mut active_tab_id: Option<u64> = None;
    let mut showing_dashboard = true;
    let mut overlay_open = false;

    let sync_layout = |window: &tao::window::Window,
                       chrome: &wry::WebView,
                       engine: &WebView2Adapter,
                       tab_views: &HashMap<u64, ViewId>,
                       active_tab_id: Option<u64>,
                       showing_dashboard: bool,
                       overlay_open: bool| {
        let s = window.scale_factor();
        let sz = window.inner_size();
        let expand_chrome = showing_dashboard || overlay_open;
        let _ = chrome.set_bounds(chrome_rect(sz, s, expand_chrome));
        let c_rect = content_rect(sz, s);
        for (&tid, &vid) in tab_views {
            let _ = engine.set_bounds(vid, c_rect);
            let visible = !expand_chrome && active_tab_id == Some(tid);
            let _ = engine.set_visible(vid, visible);
        }
    };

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
                event: WindowEvent::Resized(_),
                ..
            } => {
                sync_layout(
                    &window,
                    &chrome,
                    &engine,
                    &tab_views,
                    active_tab_id,
                    showing_dashboard,
                    overlay_open,
                );
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                // Strict IPC validation (`ADR-005`)
                match parse_ipc_message("http://rpb.localhost", &raw) {
                    Ok(env) => match env.command {
                        IpcCommand::BrowserNewTab { url } => {
                            let target = url.unwrap_or_else(|| "https://example.com".to_string());
                            let tid = tabs.open_tab("default", &target);
                            let s = window.scale_factor();
                            let sz = window.inner_size();
                            if let Ok(vid) = engine.create_content_view(
                                &window,
                                None,
                                &target,
                                content_rect(sz, s),
                            ) {
                                tab_views.insert(tid, vid);
                                active_tab_id = Some(tid);
                                showing_dashboard = false;
                                sync_layout(
                                    &window,
                                    &chrome,
                                    &engine,
                                    &tab_views,
                                    active_tab_id,
                                    showing_dashboard,
                                    overlay_open,
                                );
                            }
                        }
                        IpcCommand::BrowserNavigate { tab_id, url } => {
                            if url == "rpb://dashboard" {
                                active_tab_id = Some(tab_id);
                                showing_dashboard = true;
                                sync_layout(
                                    &window,
                                    &chrome,
                                    &engine,
                                    &tab_views,
                                    active_tab_id,
                                    showing_dashboard,
                                    overlay_open,
                                );
                            } else if let Some(&vid) = tab_views.get(&tab_id) {
                                if engine.navigate(vid, &url).is_ok() {
                                    let _ = storage.record_history("default", &url, &url);
                                    active_tab_id = Some(tab_id);
                                    showing_dashboard = false;
                                    sync_layout(
                                        &window,
                                        &chrome,
                                        &engine,
                                        &tab_views,
                                        active_tab_id,
                                        showing_dashboard,
                                        overlay_open,
                                    );
                                }
                            } else {
                                let s = window.scale_factor();
                                let sz = window.inner_size();
                                if let Ok(vid) = engine.create_content_view(
                                    &window,
                                    None,
                                    &url,
                                    content_rect(sz, s),
                                ) {
                                    let _ = storage.record_history("default", &url, &url);
                                    tab_views.insert(tab_id, vid);
                                    active_tab_id = Some(tab_id);
                                    showing_dashboard = false;
                                    sync_layout(
                                        &window,
                                        &chrome,
                                        &engine,
                                        &tab_views,
                                        active_tab_id,
                                        showing_dashboard,
                                        overlay_open,
                                    );
                                }
                            }
                        }
                        IpcCommand::BrowserGoBack { tab_id } => {
                            if let Some(&vid) = tab_views.get(&tab_id) {
                                let _ = engine.go_back(vid);
                            }
                        }
                        IpcCommand::BrowserGoForward { tab_id } => {
                            if let Some(&vid) = tab_views.get(&tab_id) {
                                let _ = engine.go_forward(vid);
                            }
                        }
                        IpcCommand::BrowserSwitchTab { tab_id } => {
                            active_tab_id = Some(tab_id);
                            showing_dashboard = !tab_views.contains_key(&tab_id);
                            sync_layout(
                                &window,
                                &chrome,
                                &engine,
                                &tab_views,
                                active_tab_id,
                                showing_dashboard,
                                overlay_open,
                            );
                        }
                        IpcCommand::UiSetOverlay { open } => {
                            overlay_open = open;
                            sync_layout(
                                &window,
                                &chrome,
                                &engine,
                                &tab_views,
                                active_tab_id,
                                showing_dashboard,
                                overlay_open,
                            );
                        }
                        IpcCommand::BrowserCloseTab { tab_id } => {
                            tabs.close_tab(tab_id);
                            if let Some(vid) = tab_views.remove(&tab_id) {
                                let _ = engine.close_view(vid);
                            }
                            if active_tab_id == Some(tab_id) {
                                active_tab_id = tab_views.keys().next().copied();
                            }
                            showing_dashboard = tab_views.is_empty();
                            sync_layout(
                                &window,
                                &chrome,
                                &engine,
                                &tab_views,
                                active_tab_id,
                                showing_dashboard,
                                overlay_open,
                            );
                        }
                        IpcCommand::BrowserReload { tab_id } => {
                            if let Some(&vid) = tab_views.get(&tab_id) {
                                let _ = engine.reload(vid);
                            }
                        }
                        IpcCommand::StorageAddBookmark {
                            profile_id,
                            title,
                            url,
                        } => {
                            if profile_id != "private" {
                                let _ = storage.create_profile(&profile_id, &profile_id, false);
                                let _ = storage.add_bookmark(&profile_id, &title, &url);
                                if let Ok(list) = storage.list_bookmarks(&profile_id) {
                                    if let Ok(json) = serde_json::to_string(&list) {
                                        let _ = chrome.evaluate_script(&format!(
                                            "window.__rpbOnBookmarks && window.__rpbOnBookmarks({json});"
                                        ));
                                    }
                                }
                            }
                        }
                        IpcCommand::StorageListBookmarks { profile_id } => {
                            if profile_id != "private" {
                                let _ = storage.create_profile(&profile_id, &profile_id, false);
                                if let Ok(list) = storage.list_bookmarks(&profile_id) {
                                    if let Ok(json) = serde_json::to_string(&list) {
                                        let _ = chrome.evaluate_script(&format!(
                                            "window.__rpbOnBookmarks && window.__rpbOnBookmarks({json});"
                                        ));
                                    }
                                }
                            }
                        }
                        IpcCommand::StorageListHistory { profile_id } => {
                            if profile_id != "private" {
                                let _ = storage.create_profile(&profile_id, &profile_id, false);
                                if let Ok(list) = storage.list_history(&profile_id, 100) {
                                    if let Ok(json) = serde_json::to_string(&list) {
                                        let _ = chrome.evaluate_script(&format!(
                                            "window.__rpbOnHistory && window.__rpbOnHistory({json});"
                                        ));
                                    }
                                }
                            }
                        }
                        IpcCommand::SystemPing => {
                            println!("[IPC] system.ping ok");
                        }
                    },
                    Err(err) => {
                        eprintln!("[IPC REJECTED] {err}");
                    }
                }
            }
            _ => {}
        }
    });
}
