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
Menetapkan **Tao + Wry** sebagai kandidat utama desktop shell untuk diuji pada **PoC-01** dan **PoC-03**, dengan **Tauri 2** (multi-webview) sebagai pembanding jika integrasi child-HWND dan z-order overlay pada `Tao + Wry` memerlukan kompleksitas berlebih.

## Alternatives
- `Tauri 2` dengan fitur multi-webview.
- `Tao` + `webview2-com` langsung tanpa `Wry`.

## Consequences
- Kontrol penuh atas lifecycle window dan tab, namun IPC dan command routing harus dibangun sendiri di `rpb-app`.
- Wajib memvalidasi z-order overlay UI agar konten website tidak pernah menutupi elemen browser tepercaya.

## Validation
Harus lulus **PoC-01** (Desktop Shell) dan **PoC-03** (Multi-tab & Overlay) sebelum kode Stage 1 dimulai.

