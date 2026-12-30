# ADR-001: Desktop Shell & Multi-WebView2 Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-001 |
| Title | Desktop Shell (`Tao + Wry` vs `Tauri 2`) |
| Status | Accepted (Validated by PoC-01 & PoC-03) |
| Date | 2026-12-28 |

## Context
Rust Portable Browser membutuhkan kontrol penuh terhadap multi-tab WebView2, isolasi profil, overlay UI (Omnibox dropdown, Command Center, Security Warnings), dan *keyboard shortcut interception* di Windows 10/11 x64.

## Decision
Menetapkan **Tao + Wry** sebagai desktop shell utama untuk kontrol child-HWND WebView2, isolasi profil, dan z-order overlay. `Tauri 2` (multi-webview) dipertahankan hanya sebagai pembanding historis/cadangan jika diperlukan di masa depan.

## Alternatives
- `Tauri 2` dengan fitur multi-webview.
- `Tao` + `webview2-com` langsung tanpa `Wry`.

## Consequences
- Kontrol penuh atas lifecycle window dan tab, namun IPC dan command routing harus dibangun sendiri di `rpb-app`.
- Wajib memvalidasi z-order overlay UI agar konten website tidak pernah menutupi elemen browser tepercaya.

## Validation
Telah lulus validasi melalui `poc/poc-01-shell` (Desktop Shell) dan `poc/poc-02-multitab` (Multi-tab & Z-Order Overlay), serta diimplementasikan di `crates/rpb-app`.

