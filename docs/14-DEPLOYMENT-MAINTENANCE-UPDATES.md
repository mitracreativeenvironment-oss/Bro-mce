# 14 — DEPLOYMENT, MAINTENANCE & UPDATES

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-14 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan prosedur pengemasan rilis portable (`Portable ZIP`), verifikasi integritas rilis, pemeliharaan dependensi keamanan, serta mekanisme pembaruan aplikasi dan runtime WebView2 tanpa mengorbankan portabilitas data pengguna.

---

# 2. PENGEMASAN RILIS PORTABLE (`Portable ZIP`)

Setiap rilis menghasilkan dua artefak distribusi utama:

1. `RustPortableBrowser-<version>-win-x64-standard.zip` (menggunakan **WebView2 Evergreen Runtime**).
2. `RustPortableBrowser-<version>-win-x64-offline.zip` (menyertakan **WebView2 Fixed Version Runtime** di `runtime/webview2/`).

Setiap paket rilis wajib disertai:
- Berkas checksum `SHA256SUMS.txt`.
- `CHANGELOG.md` dan `LICENSE` / pemberitahuan lisensi pihak ketiga (*third-party notices*).
- Tanda tangan digital (*code signing*) bila sertifikat rilis tersedia.

---

# 3. MEKANISME PEMBARUAN AMAN (*PORTABLE UPDATE*)

Karena aplikasi berjalan tanpa installer konvensional, pembaruan **dilarang** menimpa folder `data/`, `config/`, `backups/`, atau `plugins/` milik pengguna.

## 3.1 Alur Pembaruan
1. **Pengecekan Opsional:** Pemeriksaan pembaruan tidak berjalan diam-diam bila pengguna menonaktifkan koneksi eksternal (*Offline Mode*).
2. **Verifikasi Integritas:** Paket pembaruan wajib diverifikasi hash **SHA-256** (dan tanda tangan digital jika tersedia) sebelum diekstrak.
3. **Backup Pra-Update:** Sebelum mengganti binary `RustPortableBrowser.exe` dan folder `app/`, sistem membuat snapshot otomatis `config/` dan `data/database/`.
4. **Penggantian Atomik & Rollback:** Hanya binary dan aset `app/` (serta `runtime/webview2/` pada paket Offline) yang diganti. Jika versi baru gagal startup, skrip/launcher mengembalikan versi sebelumnya.

---

# 4. PEMELIHARAAN RUNTIME & DEPENDENSI

| Komponen | Kebijakan Pemeliharaan |
|---|---|
| Rust Crates (`Cargo.lock`) | Audit kerentanan berkala menggunakan `cargo audit` & `cargo deny` |
| Frontend (`package-lock.json`) | Audit berkala menggunakan `npm audit`; hindari dependensi UI tidak perlu |
| WebView2 (Standard) | Mengikuti pembaruan keamanan otomatis Microsoft Evergreen |
| WebView2 (Offline / Fixed) | Jadwal pembaruan manual mengikuti rilis keamanan Microsoft; versi runtime ditampilkan di *About & Diagnostics* |
| Threat Intel & CVE Feeds | Cache lokal memiliki timestamp kedaluwarsa (*freshness indicator*) |

---

# 5. VERSIONING & CHANGELOG

Proyek mengikuti **Semantic Versioning** (`MAJOR.MINOR.PATCH`):
- `0.1.x` — Milestone Stage 1 (*Foundation & Portable Browser*).
- `0.x.0` — Penambahan Stage/Modul utama berikutnya.
- `1.0.0` — Rilis stabil pertama setelah seluruh kriteria penerimaan terpenuhi.

Setiap perubahan pada arsitektur inti, format database, atau kebijakan keamanan wajib dicatat di `CHANGELOG.md` dan dokumen ADR terkait.

---

# 6. ACCEPTANCE CRITERIA

1. Build menghasilkan arsip ZIP yang dapat dijalankan langsung tanpa installer.
2. Proses update pada folder portable tidak menghapus atau merusak `data/`, `config/`, dan `vault.rpbvault`.
3. Paket dengan checksum tidak valid ditolak sebelum proses pembaruan dijalankan.
4. Status versi aplikasi, versi WebView2 Runtime, dan hasil audit dependensi dapat diperiksa dengan jelas.

**STATUS: FINAL v1.0.0**

