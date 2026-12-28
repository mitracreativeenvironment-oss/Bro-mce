# ADR-008: Portable Runtime Distribution Strategy

| Field | Value |
|---|---|
| ADR ID | ADR-008 |
| Title | Dual Portable ZIP (Evergreen Standard & Fixed Version Offline) |
| Status | Accepted (Baseline for PoC-05) |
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
Akan divalidasi melalui **PoC-05** (eksekusi dari folder portable/USB pada Windows 10/11 tanpa admin).

