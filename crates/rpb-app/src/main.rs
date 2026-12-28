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

const CHROME_HEIGHT: f64 = 88.0;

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
    let mut showing_dashboard = true;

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
                let _ = chrome.set_bounds(chrome_rect(new_size, s, showing_dashboard));
                let c_rect = content_rect(new_size, s);
                for &vid in tab_views.values() {
                    let _ = engine.set_bounds(vid, c_rect);
                }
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
                                showing_dashboard = false;
                                let _ = chrome.set_bounds(chrome_rect(sz, s, false));
                            }
                        }
                        IpcCommand::BrowserNavigate { tab_id, url } => {
                            if let Some(&vid) = tab_views.get(&tab_id) {
                                if engine.navigate(vid, &url).is_ok() {
                                    showing_dashboard = false;
                                    let s = window.scale_factor();
                                    let sz = window.inner_size();
                                    let _ = chrome.set_bounds(chrome_rect(sz, s, false));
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
                                    tab_views.insert(tab_id, vid);
                                    showing_dashboard = false;
                                    let _ = chrome.set_bounds(chrome_rect(sz, s, false));
                                }
                            }
                        }
                        IpcCommand::BrowserCloseTab { tab_id } => {
                            tabs.close_tab(tab_id);
                            if let Some(vid) = tab_views.remove(&tab_id) {
                                let _ = engine.close_view(vid);
                            }
                            if tab_views.is_empty() {
                                showing_dashboard = true;
                                let s = window.scale_factor();
                                let sz = window.inner_size();
                                let _ = chrome.set_bounds(chrome_rect(sz, s, true));
                            }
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
                            let _ = storage.add_bookmark(&profile_id, &title, &url);
                        }
                        IpcCommand::StorageListBookmarks { profile_id } => {
                            let _ = storage.list_bookmarks(&profile_id);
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
