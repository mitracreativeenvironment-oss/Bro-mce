# ADR-006: Process Isolation & Trust Boundaries

| Field | Value |
|---|---|
| ADR ID | ADR-006 |
| Title | WebView2 Process Isolation, Profile Boundaries & No-IPC Content Views |
| Status | Accepted |
| Date | 2026-12-30 |

## Context
Rust Portable Browser renders untrusted third-party web pages alongside trusted browser UI, local SQLite databases, and an encrypted credential vault (`vault.rpbvault`). A compromise or crash in one web page must not grant access to internal browser IPC, other profiles, or private session data.

## Decision
1. **Separate Chrome vs Content WebViews:** The trusted UI shell (`http://rpb.localhost/` via custom protocol `rpb`) is the sole WebView configured with an internal `ipc_handler`. Content WebViews created by `WebView2Adapter` never receive privileged IPC handlers (`ADR-005`).
2. **Per-Profile `WebContext` / `UserDataFolder`:** Persistent profiles store browser data under `data/profiles/<profile_id>/` (validated by `sanitize_profile_id`). The `"private"` profile uses a temporary `PrivateSession` directory that is never written to `browser.db`/`workspace.db` and is cleaned up when the last private tab closes or the app exits.
3. **Engine Failure Containment:** Each WebView2 tab instance is tracked by `ViewId` and can be dropped independently (`recover_drop_view`) without terminating the desktop shell.
4. **Future Hardening:** High-risk subsystems (active security scanners, plugin runtime via `PoC-08`/Wasmtime) must remain isolated behind explicit capability contracts (`ScopeGuard`, `PluginInstance`).

## Alternatives
- Single shared WebView hosting both UI chrome and untrusted content via iframes (rejected: weak trust boundary and z-order/cookie isolation risks).

## Consequences
- Stronger isolation between untrusted web content and privileged desktop actions.
- Slight RAM overhead from multiple `WebContext` instances, mitigated via tab suspension (`TabManager::set_suspended`).

## Validation
Enforced in `crates/rpb-engine/src/lib.rs`, `crates/rpb-app/src/ipc.rs`, and `crates/rpb-app/src/main.rs` (`sanitize_profile_id`, `ensure_profile_context`, `cleanup_private_session`).
