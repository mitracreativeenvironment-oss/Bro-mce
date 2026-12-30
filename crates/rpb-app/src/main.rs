mod ipc;

use ipc::{parse_ipc_message, sanitize_profile_id, IpcCommand, IpcResponse};
use rpb_core::{AppConfig, AppPaths, EventBus, PermissionService};
use rpb_engine::{BrowserEngine, EngineCapabilities, TabManager, ViewId, WebView2Adapter};
use rpb_security::PrivateSession;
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
    Rect, WebContext, WebViewBuilder,
};

const CHROME_HEIGHT: f64 = 89.0;
const PRIVATE_PROFILE_ID: &str = "private";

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

fn emit_ipc_response(chrome: &wry::WebView, response: &IpcResponse) {
    if let Ok(json) = serde_json::to_string(response) {
        let _ = chrome.evaluate_script(&format!(
            "window.__rpbOnIpcResponse && window.__rpbOnIpcResponse({json});"
        ));
    }
}

fn ensure_profile_context<'a>(
    profile_id: &str,
    paths: &AppPaths,
    profile_contexts: &'a mut HashMap<String, WebContext>,
    private_session: &mut Option<PrivateSession>,
    private_context: &'a mut Option<WebContext>,
) -> std::io::Result<&'a mut WebContext> {
    if profile_id == PRIVATE_PROFILE_ID {
        if private_session.is_none() {
            let sid = format!(
                "{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
            );
            let session = PrivateSession::start(&sid, std::env::temp_dir())?;
            let ctx = WebContext::new(Some(session.temp_dir.clone()));
            *private_session = Some(session);
            *private_context = Some(ctx);
        }
        return Ok(private_context.as_mut().expect("private context initialized"));
    }

    if !profile_contexts.contains_key(profile_id) {
        let dir = paths.profiles_dir.join(profile_id);
        std::fs::create_dir_all(&dir)?;
        profile_contexts.insert(profile_id.to_string(), WebContext::new(Some(dir)));
    }
    Ok(profile_contexts
        .get_mut(profile_id)
        .expect("profile context initialized"))
}

fn cleanup_private_session(
    tabs: &TabManager,
    tab_views: &mut HashMap<u64, (ViewId, String)>,
    engine: &mut WebView2Adapter,
    private_session: &mut Option<PrivateSession>,
    private_context: &mut Option<WebContext>,
    force: bool,
) {
    let has_private_view = tab_views.values().any(|(_, pid)| pid == PRIVATE_PROFILE_ID);
    let has_private_tab = tabs
        .list_tabs()
        .iter()
        .any(|t| t.profile_id == PRIVATE_PROFILE_ID);
    if !force && (has_private_view || has_private_tab) {
        return;
    }

    if force {
        let to_close: Vec<u64> = tab_views
            .iter()
            .filter_map(|(&tid, (_, pid))| (pid == PRIVATE_PROFILE_ID).then_some(tid))
            .collect();
        for tid in to_close {
            if let Some((vid, _)) = tab_views.remove(&tid) {
                let _ = engine.close_view(vid);
            }
        }
    }

    *private_context = None;
    if let Some(mut session) = private_session.take() {
        if let Err(err) = session.close_and_cleanup() {
            eprintln!("[PRIVATE CLEANUP WARN] Failed to remove temp session dir: {err}");
        }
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
    // Register canonical initial dashboard tab (`id = 1`) matching frontend state.
    let initial_tab_id = tabs.open_tab("default", "rpb://dashboard");
    tabs.set_pinned(initial_tab_id, true);

    let mut tab_views: HashMap<u64, (ViewId, String)> = HashMap::new();
    let mut profile_contexts: HashMap<String, WebContext> = HashMap::new();
    let mut private_session: Option<PrivateSession> = None;
    let mut private_context: Option<WebContext> = None;
    let mut active_tab_id: Option<u64> = Some(initial_tab_id);
    let mut showing_dashboard = true;
    let mut overlay_open = false;

    let sync_layout = |window: &tao::window::Window,
                       chrome: &wry::WebView,
                       engine: &WebView2Adapter,
                       tab_views: &HashMap<u64, (ViewId, String)>,
                       active_tab_id: Option<u64>,
                       showing_dashboard: bool,
                       overlay_open: bool| {
        let s = window.scale_factor();
        let sz = window.inner_size();
        let expand_chrome = showing_dashboard || overlay_open;
        let _ = chrome.set_bounds(chrome_rect(sz, s, expand_chrome));
        let c_rect = content_rect(sz, s);
        for (&tid, &(vid, _)) in tab_views {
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
                cleanup_private_session(
                    &tabs,
                    &mut tab_views,
                    &mut engine,
                    &mut private_session,
                    &mut private_context,
                    true,
                );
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
                    Ok(env) => {
                        let req_id = env.request_id;
                        match env.command {
                            IpcCommand::BrowserNewTab { url, profile_id } => {
                                let pid = match sanitize_profile_id(&profile_id) {
                                    Ok(p) => p,
                                    Err(err) => {
                                        emit_ipc_response(&chrome, &IpcResponse::err(req_id, err));
                                        return;
                                    }
                                };
                                let target = url.unwrap_or_else(|| "rpb://dashboard".to_string());
                                let tid = tabs.open_tab(&pid, &target);
                                active_tab_id = Some(tid);

                                if target == "rpb://dashboard" {
                                    tabs.update_url(tid, &target, "Smart Dashboard");
                                    showing_dashboard = true;
                                } else {
                                    let ctx = match ensure_profile_context(
                                        &pid,
                                        &paths,
                                        &mut profile_contexts,
                                        &mut private_session,
                                        &mut private_context,
                                    ) {
                                        Ok(c) => c,
                                        Err(err) => {
                                            tabs.close_tab(tid);
                                            emit_ipc_response(
                                                &chrome,
                                                &IpcResponse::err(req_id, err.to_string()),
                                            );
                                            return;
                                        }
                                    };
                                    let s = window.scale_factor();
                                    let sz = window.inner_size();
                                    match engine.create_content_view(
                                        &window,
                                        Some(ctx),
                                        &target,
                                        content_rect(sz, s),
                                    ) {
                                        Ok(vid) => {
                                            if pid != PRIVATE_PROFILE_ID {
                                                let _ = storage.create_profile(&pid, &pid, false);
                                                let _ =
                                                    storage.record_history(&pid, &target, &target);
                                            }
                                            tab_views.insert(tid, (vid, pid.clone()));
                                            showing_dashboard = false;
                                        }
                                        Err(err) => {
                                            tabs.close_tab(tid);
                                            emit_ipc_response(
                                                &chrome,
                                                &IpcResponse::err(req_id, err.to_string()),
                                            );
                                            return;
                                        }
                                    }
                                }
                                sync_layout(
                                    &window,
                                    &chrome,
                                    &engine,
                                    &tab_views,
                                    active_tab_id,
                                    showing_dashboard,
                                    overlay_open,
                                );
                                emit_ipc_response(
                                    &chrome,
                                    &IpcResponse::ok(
                                        req_id,
                                        Some(serde_json::json!({
                                            "tab_id": tid,
                                            "profile_id": pid,
                                            "url": target
                                        })),
                                    ),
                                );
                            }
                            IpcCommand::BrowserNavigate {
                                tab_id,
                                url,
                                profile_id,
                            } => {
                                let pid = match sanitize_profile_id(&profile_id) {
                                    Ok(p) => p,
                                    Err(err) => {
                                        emit_ipc_response(&chrome, &IpcResponse::err(req_id, err));
                                        return;
                                    }
                                };
                                if url == "rpb://dashboard" {
                                    tabs.update_url(tab_id, &url, "Smart Dashboard");
                                    tabs.set_active_tab(tab_id);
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
                                    emit_ipc_response(&chrome, &IpcResponse::ok(req_id, None));
                                    return;
                                }

                                // If tab previously used a different profile, recreate WebView with the new profile's context.
                                let same_profile_view = tab_views
                                    .get(&tab_id)
                                    .filter(|(_, existing_pid)| existing_pid == &pid)
                                    .map(|(vid, _)| *vid);

                                if let Some(vid) = same_profile_view {
                                    match engine.navigate(vid, &url) {
                                        Ok(()) => {
                                            if pid != PRIVATE_PROFILE_ID {
                                                let _ = storage.create_profile(&pid, &pid, false);
                                                let _ = storage.record_history(&pid, &url, &url);
                                            }
                                            tabs.update_url(tab_id, &url, &url);
                                            tabs.set_active_tab(tab_id);
                                            active_tab_id = Some(tab_id);
                                            showing_dashboard = false;
                                        }
                                        Err(err) => {
                                            emit_ipc_response(
                                                &chrome,
                                                &IpcResponse::err(req_id, err.to_string()),
                                            );
                                            return;
                                        }
                                    }
                                } else {
                                    if let Some((old_vid, _)) = tab_views.remove(&tab_id) {
                                        let _ = engine.close_view(old_vid);
                                    }
                                    let ctx = match ensure_profile_context(
                                        &pid,
                                        &paths,
                                        &mut profile_contexts,
                                        &mut private_session,
                                        &mut private_context,
                                    ) {
                                        Ok(c) => c,
                                        Err(err) => {
                                            emit_ipc_response(
                                                &chrome,
                                                &IpcResponse::err(req_id, err.to_string()),
                                            );
                                            return;
                                        }
                                    };
                                    let s = window.scale_factor();
                                    let sz = window.inner_size();
                                    match engine.create_content_view(
                                        &window,
                                        Some(ctx),
                                        &url,
                                        content_rect(sz, s),
                                    ) {
                                        Ok(vid) => {
                                            if pid != PRIVATE_PROFILE_ID {
                                                let _ = storage.create_profile(&pid, &pid, false);
                                                let _ = storage.record_history(&pid, &url, &url);
                                            }
                                            tab_views.insert(tab_id, (vid, pid.clone()));
                                            tabs.update_url(tab_id, &url, &url);
                                            tabs.set_active_tab(tab_id);
                                            active_tab_id = Some(tab_id);
                                            showing_dashboard = false;
                                        }
                                        Err(err) => {
                                            emit_ipc_response(
                                                &chrome,
                                                &IpcResponse::err(req_id, err.to_string()),
                                            );
                                            return;
                                        }
                                    }
                                }
                                sync_layout(
                                    &window,
                                    &chrome,
                                    &engine,
                                    &tab_views,
                                    active_tab_id,
                                    showing_dashboard,
                                    overlay_open,
                                );
                                emit_ipc_response(&chrome, &IpcResponse::ok(req_id, None));
                            }
                            IpcCommand::BrowserGoBack { tab_id } => {
                                if let Some(&(vid, _)) = tab_views.get(&tab_id) {
                                    let _ = engine.go_back(vid);
                                }
                            }
                            IpcCommand::BrowserGoForward { tab_id } => {
                                if let Some(&(vid, _)) = tab_views.get(&tab_id) {
                                    let _ = engine.go_forward(vid);
                                }
                            }
                            IpcCommand::BrowserSwitchTab { tab_id } => {
                                tabs.set_active_tab(tab_id);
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
                                if let Some((vid, _)) = tab_views.remove(&tab_id) {
                                    let _ = engine.close_view(vid);
                                }
                                cleanup_private_session(
                                    &tabs,
                                    &mut tab_views,
                                    &mut engine,
                                    &mut private_session,
                                    &mut private_context,
                                    false,
                                );
                                if active_tab_id == Some(tab_id) {
                                    active_tab_id = tabs.active_tab();
                                }
                                showing_dashboard = active_tab_id
                                    .map(|id| !tab_views.contains_key(&id))
                                    .unwrap_or(true);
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
                                if let Some(&(vid, _)) = tab_views.get(&tab_id) {
                                    let _ = engine.reload(vid);
                                }
                            }
                            IpcCommand::StorageAddBookmark {
                                profile_id,
                                title,
                                url,
                            } => {
                                let pid = match sanitize_profile_id(&profile_id) {
                                    Ok(p) => p,
                                    Err(err) => {
                                        emit_ipc_response(&chrome, &IpcResponse::err(req_id, err));
                                        return;
                                    }
                                };
                                if pid == PRIVATE_PROFILE_ID {
                                    emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::err(
                                            req_id,
                                            "Bookmarks cannot be saved in Private Session",
                                        ),
                                    );
                                    return;
                                }
                                let _ = storage.create_profile(&pid, &pid, false);
                                if let Err(err) = storage.add_bookmark(&pid, &title, &url) {
                                    emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::err(req_id, err.to_string()),
                                    );
                                    return;
                                }
                                match storage.list_bookmarks(&pid) {
                                    Ok(list) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::ok(
                                            req_id,
                                            serde_json::to_value(list).ok(),
                                        ),
                                    ),
                                    Err(err) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::err(req_id, err.to_string()),
                                    ),
                                }
                            }
                            IpcCommand::StorageListBookmarks { profile_id } => {
                                let pid = match sanitize_profile_id(&profile_id) {
                                    Ok(p) => p,
                                    Err(err) => {
                                        emit_ipc_response(&chrome, &IpcResponse::err(req_id, err));
                                        return;
                                    }
                                };
                                if pid == PRIVATE_PROFILE_ID {
                                    emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::ok(req_id, Some(serde_json::json!([]))),
                                    );
                                    return;
                                }
                                let _ = storage.create_profile(&pid, &pid, false);
                                match storage.list_bookmarks(&pid) {
                                    Ok(list) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::ok(
                                            req_id,
                                            serde_json::to_value(list).ok(),
                                        ),
                                    ),
                                    Err(err) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::err(req_id, err.to_string()),
                                    ),
                                }
                            }
                            IpcCommand::StorageListHistory { profile_id } => {
                                let pid = match sanitize_profile_id(&profile_id) {
                                    Ok(p) => p,
                                    Err(err) => {
                                        emit_ipc_response(&chrome, &IpcResponse::err(req_id, err));
                                        return;
                                    }
                                };
                                if pid == PRIVATE_PROFILE_ID {
                                    emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::ok(req_id, Some(serde_json::json!([]))),
                                    );
                                    return;
                                }
                                let _ = storage.create_profile(&pid, &pid, false);
                                match storage.list_history(&pid, 100) {
                                    Ok(list) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::ok(
                                            req_id,
                                            serde_json::to_value(list).ok(),
                                        ),
                                    ),
                                    Err(err) => emit_ipc_response(
                                        &chrome,
                                        &IpcResponse::err(req_id, err.to_string()),
                                    ),
                                }
                            }
                            IpcCommand::SystemPing => {
                                println!("[IPC] system.ping ok");
                                emit_ipc_response(
                                    &chrome,
                                    &IpcResponse::ok(req_id, Some(serde_json::json!("pong"))),
                                );
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("[IPC REJECTED] {err}");
                    }
                }
            }
            _ => {}
        }
    });
}
