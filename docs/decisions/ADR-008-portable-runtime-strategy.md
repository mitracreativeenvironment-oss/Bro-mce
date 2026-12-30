# ADR-008: Portable Runtime Distribution Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-008 |
| Title | Dual Portable ZIP (Evergreen Standard & Fixed Version Offline) |
| Status | Accepted (Runtime detection & dual ZIP packaging implemented) |
| Date | 2026-12-28 |

## Context
Distribusi harus berbentuk arsip ZIP tanpa installer dan tanpa hak administrator, sementara WebView2 memiliki dua model runtime: Evergreen (kecil, auto-update OS) dan Fixed Version (>250 MB, mandiri offline).

## Decision
Menggunakan strategi distribusi ganda:
1. **Standard Portable ZIP:** Mengandalkan WebView2 Evergreen Runtime dengan pengecekan eksplisit saat startup.
2. **Offline Portable ZIP:** Membundel WebView2 Fixed Version Runtime di `runtime/webview2/` dan menampilkan status versi di *About & Diagnostics*.

Mode penyimpanan (`Portable Mode` via `portable.marker` vs `Local Mode`) ditentukan eksplisit di folder `data/` relatif terhadap executable.

## Alternatives
- Hanya Evergreen (gagal di mesin offline tanpa WebView2).
- Hanya Fixed Version (ukuran ZIP terlalu besar untuk pemakaian standar dan beban update manual).

## Consequences
- Skrip packaging (`packaging/`) harus membangun dan memverifikasi dua varian ZIP beserta `SHA256SUMS.txt`.

## Validation
Resolusi `portable.marker` (`rpb-core::AppPaths::resolve`), deteksi `runtime/webview2/` Fixed Version vs Evergreen (`rpb-app::detect_webview2_runtime` + `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` + *About & Diagnostics* di `Settings`), dan skrip dual-ZIP (`-Variant standard|offline` di `packaging/build-portable-zip.ps1`) sudah diimplementasikan. Uji eksekusi ZIP di mesin bersih Windows 10/11 & USB tetap menjadi bagian QA rilis.

