use std::path::{Path, PathBuf};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{Rect, WebContext, WebViewBuilder};

#[derive(Debug, PartialEq, Eq)]
enum StorageMode {
    Portable,
    Local,
}

fn resolve_data_root(exe_dir: &Path, force_portable: bool) -> (StorageMode, PathBuf) {
    if force_portable || exe_dir.join("portable.marker").exists() {
        (StorageMode::Portable, exe_dir.join("data"))
    } else if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        (
            StorageMode::Local,
            PathBuf::from(local_app_data).join("RustPortableBrowser").join("data"),
        )
    } else {
        (StorageMode::Portable, exe_dir.join("data"))
    }
}

fn main() -> wry::Result<()> {
    let exe_path = std::env::current_exe().expect("Failed to locate current_exe");
    let exe_dir = exe_path.parent().expect("Executable has no parent directory");

    // For PoC-05: force portable mode relative to executable directory
    let (mode, data_root) = resolve_data_root(exe_dir, true);
    let profiles_root = data_root.join("poc04_profiles");
    let work_dir = profiles_root.join("work");
    let personal_dir = profiles_root.join("personal");

    std::fs::create_dir_all(&work_dir).expect("Failed to create work profile dir");
    std::fs::create_dir_all(&personal_dir).expect("Failed to create personal profile dir");

    let fixed_runtime = exe_dir.join("runtime").join("webview2");
    println!(
        "[PoC-05] Mode: {:?} | Data Root: {} | Fixed Runtime Bundled: {}",
        mode,
        data_root.display(),
        fixed_runtime.exists()
    );
    println!(
        "[PoC-04] Work Profile: {} | Personal Profile: {}",
        work_dir.display(),
        personal_dir.display()
    );

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Rust Portable Browser — PoC-04/05 (Profile Isolation + Portable)")
        .with_inner_size(LogicalSize::new(1200.0, 720.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let mut work_ctx = WebContext::new(Some(work_dir));
    let mut personal_ctx = WebContext::new(Some(personal_dir));

    let size = window.inner_size();
    let scale = window.scale_factor();
    let half_w = ((size.width as f64) / scale) / 2.0;
    let h = (size.height as f64) / scale;

    let left_rect = Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(half_w, h).into(),
    };
    let right_rect = Rect {
        position: LogicalPosition::new(half_w, 0.0).into(),
        size: LogicalSize::new(half_w, h).into(),
    };

    let profile_test_html = |name: &str, color: &str| {
        format!(
            r#"<!DOCTYPE html>
<html><body style="font-family:system-ui;background:#0f172a;color:#e2e8f0;padding:24px;">
  <h2 style="color:{color};margin-top:0;">Profile: {name}</h2>
  <p>Tests isolated WebView2 UserDataFolder (<code>localStorage</code> must NOT leak across panels).</p>
  <input id="val" placeholder="Write value to localStorage..." style="padding:8px;width:240px;" />
  <button onclick="save()" style="padding:8px 12px;">Save</button>
  <button onclick="load()" style="padding:8px 12px;">Read</button>
  <pre id="out" style="margin-top:16px;background:#1e293b;padding:12px;border-radius:8px;"></pre>
  <script>
    function save() {{
      localStorage.setItem('rpb_poc04', document.getElementById('val').value);
      load();
    }}
    function load() {{
      document.getElementById('out').textContent = 'localStorage[rpb_poc04] = ' + localStorage.getItem('rpb_poc04');
    }}
    load();
  </script>
</body></html>"#
        )
    };

    let left_wv = WebViewBuilder::with_web_context(&mut work_ctx)
        .with_html(profile_test_html("Work (Isolated)", "#38bdf8"))
        .with_bounds(left_rect)
        .build_as_child(&window)?;

    let right_wv = WebViewBuilder::with_web_context(&mut personal_ctx)
        .with_html(profile_test_html("Personal (Isolated)", "#a78bfa"))
        .with_bounds(right_rect)
        .build_as_child(&window)?;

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
                let hw = ((new_size.width as f64) / s) / 2.0;
                let nh = (new_size.height as f64) / s;
                let _ = left_wv.set_bounds(Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(hw, nh).into(),
                });
                let _ = right_wv.set_bounds(Rect {
                    position: LogicalPosition::new(hw, 0.0).into(),
                    size: LogicalSize::new(hw, nh).into(),
                });
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_mode_resolves_relative_to_exe() {
        let dir = PathBuf::from(r"E:\USB\RustPortableBrowser");
        let (mode, root) = resolve_data_root(&dir, true);
        assert_eq!(mode, StorageMode::Portable);
        assert_eq!(root, PathBuf::from(r"E:\USB\RustPortableBrowser\data"));
    }
}

