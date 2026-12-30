# ADR-005: Validated IPC & Trust Boundary

| Field | Value |
|---|---|
| ADR ID | ADR-005 |
| Title | Strict Typed IPC & Content WebView Isolation |
| Status | Accepted (Validated by PoC-02) |
| Date | 2026-12-28 |

## Context
Konten website yang dirender WebView2 tidak boleh dapat memanggil command internal browser atau menyamar sebagai UI tepercaya.

## Decision
1. Hanya **UI Chrome WebView** yang memiliki `ipc_handler` dan terikat ke `IpcCommand` (`serde` tagged enum di `crates/rpb-app/src/ipc.rs`).
2. **Content WebView** tidak pernah diberikan `ipc_handler` internal.
3. Overlay UI (Command Center, Omnibox dropdown) memperluas bounds Chrome WebView dan menyembunyikan Content WebView aktif agar z-order tidak pernah tertutup HWND konten.

## Validation
Terbukti pada `poc/poc-02-multitab` (prototype `ChromeCommand` + `set_visible` overlay) dan diterapkan di `crates/rpb-app` dengan validasi origin serta batas payload 64 KB. *(Korelasi balasan `IpcResponse` dengan `request_id` masih dalam antrean penyempurnaan.)*

