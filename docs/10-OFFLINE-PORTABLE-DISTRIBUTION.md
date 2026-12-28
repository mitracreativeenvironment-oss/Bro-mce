# 10 — OFFLINE & PORTABLE DISTRIBUTION

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-10 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Modul terkait | RB-01, RB-16, RB-17 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan desain distribusi portable tanpa installer, struktur direktori rilis, manajemen mode penyimpanan (*Portable* vs *Local*), strategi runtime Microsoft WebView2, serta perilaku offline aplikasi pada Windows 10/11 x64.

---

# 2. PRINSIP PORTABILITAS

1. **Zero Installer:** Aplikasi dijalankan langsung dengan mengekstrak arsip ZIP dan menjalankan `RustPortableBrowser.exe`.
2. **No Mandatory Admin:** Seluruh fungsi inti berjalan pada level *standard Windows user* tanpa hak administrator, tanpa menulis *Windows Service*, dan tanpa mengubah registry sistem secara wajib.
3. **Relative-Path First:** Aplikasi menyelesaikan seluruh path relatif terhadap direktori executable (`std::env::current_exe()`) pada *Portable Mode*, tanpa mengasumsikan drive `C:\`.
4. **USB-Ready:** Seluruh folder aplikasi dapat dipindahkan antar-drive atau antar-komputer tanpa merusak konfigurasi, bookmark, maupun vault portabel.

---

# 3. STRUKTUR PAKET DISTRIBUSI TARGET

```text
RustPortableBrowser/
├── RustPortableBrowser.exe
├── portable.marker              # Menandakan mode Portable aktif
├── runtime/
│   └── webview2/                # Terisi hanya pada paket Offline (Fixed Version)
├── app/
│   ├── frontend/                # Aset build React + TypeScript
│   └── resources/               # Ikon, template default, lisensi
├── data/
│   ├── profiles/                # User Data Folder per profil WebView2
│   ├── database/                # browser.db, workspace.db, security.db, dll.
│   ├── cache/                   # Cache terkontrol kuota
│   ├── downloads/               # Direktori unduhan default
│   ├── documents/               # Dokumen lokal & arsip halaman offline
│   ├── security/                # vault.rpbvault & laporan
│   └── logs/                    # Log operasional & audit (dibatasi retensi)
├── config/                      # app.toml, browser.toml, privacy.toml, dll.
├── backups/                     # Arsip .rpbbackup lokal
├── plugins/                     # Plugin terisolasi (.wasm + manifest)
└── README.md
```

---

# 4. STORAGE MODES: PORTABLE VS LOCAL

| Aspek | Portable Mode | Local Mode |
|---|---|---|
| Pemicu | Keberadaan `portable.marker` atau flag `--portable` | Tidak ada marker atau dipilih di First Launch |
| Lokasi Data | `./data/`, `./config/`, `./backups/` di folder exe | `%LOCALAPPDATA%\RustPortableBrowser\` |
| Cocok Untuk | USB drive, perpindahan antar-PC | Penggunaan harian permanen di satu PC |
| Catatan USB | Perlu *safe eject* & enkripsi vault (`RPB-DOC-09`) | Mendukung integrasi *Quick Unlock* DPAPI |

Perpindahan antara *Portable Mode* dan *Local Mode* tidak boleh memindahkan data secara diam-diam; pengguna harus mengonfirmasi proses migrasi folder data.

---

# 5. STRATEGI RUNTIME WEBVIEW2

Berdasarkan evaluasi `RPB-DOC-04 §7`, proyek menyediakan dua varian paket ZIP:

## 5.1 Standard Portable Package (Evergreen WebView2)
- Menggunakan **WebView2 Evergreen Runtime** yang sudah terpasang di Windows 11 (atau terpasang terpisah di Windows 10).
- **Kelebihan:** Ukuran paket kecil, patch keamanan browser engine ditangani otomatis oleh pembaruan Windows/Edge.
- **Startup Check:** Saat startup, aplikasi memeriksa ketersediaan WebView2 Runtime. Jika tidak ditemukan, aplikasi menampilkan dialog panduan yang jelas (tautan resmi installer atau opsi memakai paket Offline) tanpa menginstal diam-diam.

## 5.2 Offline Portable Package (Fixed Version WebView2)
- Menyertakan **WebView2 Fixed Version Runtime** di dalam `runtime/webview2/` (>250 MB).
- **Kelebihan:** Berjalan mandiri di mesin offline atau lingkungan tanpa Evergreen Runtime.
- **Kewajiban:** Aplikasi mendeteksi `runtime/webview2/` terlebih dahulu saat startup dan menampilkan versi runtime aktif di halaman *About & Diagnostics* agar pengguna mengetahui status patch keamanannya.

---

# 6. PERILAKU OFFLINE (`RB-16`)

Saat tidak ada koneksi internet (atau saat *Offline Mode* diaktifkan manual):

- **Tetap Berfungsi Penuh:** Dashboard, Workspaces, Bookmarks, History, Notes, Tasks, Reading List, Knowledge Base lokal, Halaman tersimpan (*Offline Pages*), Backup/Restore, dan Local AI (jika model Ollama sudah terunduh lokal).
- **Degradasi Terkontrol:** Indikator *Offline* tampil jelas di *Status Bar/Toolbar*. Layanan yang butuh internet (External AI, Threat Reputation, Weather, VPN Gateway) menampilkan status *Unavailable (Offline)* dan data cache terakhir beserta timestamp pembaruannya.
- **Tanpa Hang/Crash:** Permintaan jaringan yang gagal saat offline langsung *fail-fast* dengan pesan yang jelas tanpa membekukan UI.

---

# 7. USB & FILESYSTEM RESILIENCE

- **Long Path & Special Characters:** Penanganan path Windows menggunakan API path aman agar folder bersarang tidak gagal.
- **Read-Only Media Detection:** Jika dijalankan dari media *read-only*, aplikasi mendeteksi kegagalan tulis lebih awal dan menawarkan pengalihan penyimpanan sementara ke direktori lokal atau mode baca-saja.
- **Graceful Shutdown:** Saat aplikasi ditutup, koneksi SQLite (`WAL` checkpoint) dan proses WebView2 ditutup tertib agar file USB tidak korup saat dicabut.

---

# 8. ACCEPTANCE CRITERIA

1. Ekstrak ZIP ke folder baru (mis. `D:\Test\RPB\` atau USB drive) langsung berjalan tanpa installer dan tanpa UAC/Admin.
2. Memindahkan seluruh folder ke direktori atau drive lain mempertahankan profil, bookmark, history, dan vault.
3. Startup tanpa koneksi internet membuka Dashboard dan seluruh fitur offline (`Full`) tanpa error fatal.
4. Startup di sistem tanpa Evergreen Runtime (untuk paket Standard) menampilkan pesan instruksi yang jelas dan tidak crash.

**STATUS: FINAL v1.0.0**

