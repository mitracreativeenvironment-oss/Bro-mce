use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Rust Portable Browser — PoC-01 (Tao + Wry + WebView2)")
        .with_inner_size(tao::dpi::LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .expect("Failed to build Tao window");

    let initial_html = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>RPB PoC-01</title>
  <style>
    body {
      font-family: system-ui, -apple-system, Segoe UI, sans-serif;
      background: #0f172a;
      color: #e2e8f0;
      margin: 0;
      padding: 32px;
    }
    .card {
      max-width: 720px;
      margin: 0 auto;
      background: #1e293b;
      border: 1px solid #334155;
      border-radius: 12px;
      padding: 24px;
    }
    h1 { margin-top: 0; font-size: 20px; }
    .controls { display: flex; gap: 8px; margin-top: 16px; }
    input {
      flex: 1;
      padding: 8px 12px;
      border-radius: 6px;
      border: 1px solid #475569;
      background: #0f172a;
      color: #f8fafc;
    }
    button {
      padding: 8px 14px;
      border-radius: 6px;
      border: none;
      background: #3b82f6;
      color: white;
      cursor: pointer;
      font-weight: 600;
    }
    button:hover { background: #2563eb; }
    #status { margin-top: 14px; font-size: 13px; color: #94a3b8; }
  </style>
</head>
<body>
  <div class="card">
    <h1>Rust Portable Browser — PoC-01: Desktop Shell</h1>
    <p>Verifies Tao window + Wry WebView2 + basic IPC + navigation + clean exit.</p>
    <div class="controls">
      <input id="urlInput" type="text" value="https://example.com" />
      <button onclick="navigate()">Navigate</button>
      <button onclick="pingHost()">Ping Rust</button>
    </div>
    <div id="status">Ready.</div>
  </div>
  <script>
    function navigate() {
      const url = document.getElementById('urlInput').value;
      window.ipc.postMessage(JSON.stringify({ cmd: 'navigate', url }));
    }
    function pingHost() {
      window.ipc.postMessage(JSON.stringify({ cmd: 'ping' }));
      document.getElementById('status').textContent = 'Sent ping to Rust host via IPC.';
    }
  </script>
</body>
</html>"#;

    let builder = WebViewBuilder::new()
        .with_html(initial_html)
        .with_ipc_handler(|req| {
            println!("[PoC-01 IPC] received: {}", req.body());
        });

    let _webview = builder.build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

