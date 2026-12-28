# 09 — DATABASE & DATA MANAGEMENT

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-09 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Modul terkait | RB-01, RB-05, RB-12, RB-15, RB-16, RB-17 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan desain penyimpanan data lokal, skema database SQLite, strategi enkripsi portabel untuk kredensial, serta mekanisme *backup* dan *recovery* pada Rust Portable Browser.

Dokumen ini merupakan prasyarat langsung untuk implementasi **Stage 1** (`RB-01`, fondasi `RB-02`, `RB-16`, `RB-17`).

---

# 2. PILIHAN TEKNOLOGI & POLA AKSES

| Komponen | Keputusan | Alasan |
|---|---|---|
| Engine Database | SQLite (embedded) | Tanpa server, offline-first, transaksional, portabel |
| Crate Akses Utama | `rusqlite` (bundled SQLite) | Kontrol penuh transaksi, migrasi deterministik, ringan |
| Mode Jurnal | `PRAGMA journal_mode = WAL` | Pembacaan/penulisan konkuren aman tanpa lock panjang |
| Integritas | `PRAGMA foreign_keys = ON` & `integrity_check` | Menjaga konsistensi relasi dan deteksi korupsidini |
| Kueri | Parameterized queries wajib | Mencegah SQL injection internal |

Akses database dipusatkan pada **Data Service** di backend Rust melalui *connection pool/worker* terkelola agar tidak memblokir thread UI `Tao/Wry`.

---

# 3. PEMISAHAN DOMAIN DATABASE

Database dipisahkan menjadi lima berkas di bawah direktori `data/database/` agar isolasi, pemeliharaan, dan *selective backup* lebih mudah:

| File | Domain | Tabel Utama (Baseline) |
|---|---|---|
| `browser.db` | Inti Browsing (`RB-01`) | `profiles`, `bookmarks`, `bookmark_tags`, `history`, `sessions`, `session_tabs` |
| `workspace.db` | Workspace & Produktivitas (`RB-02`, `RB-15`) | `workspaces`, `dashboard_widgets`, `notes`, `tasks`, `reminders`, `reading_list` |
| `security.db` | Keamanan & Audit (`RB-07`, `RB-08`, `RB-09`) | `scan_history`, `findings`, `assessment_projects`, `scope_rules`, `audit_logs` |
| `intelligence.db` | AI & Knowledge (`RB-03`, `RB-04`, `RB-11`, `RB-12`) | `conversations`, `messages`, `research_sources`, `knowledge_items`, `agent_runs` |
| `system.db` | Sistem & Konfigurasi (`Core`, `RB-18`) | `schema_migrations`, `module_registry`, `permissions`, `storage_quotas` |

**Aturan Private Session:** Data dari *Private Session* (`RB-05-004`) **dilarang** ditulis ke `browser.db` atau `intelligence.db` permanen. Sesi privat hanya menggunakan konteks memori atau direktori sementara yang dibersihkan saat sesi berakhir.

---

# 4. SKEMA BASELINE STAGE 1 (`browser.db` & `system.db`)

## 4.1 `system.db`
- `schema_migrations (id, db_name, version, applied_at, checksum)`
- `permissions (id, subject_type, subject_id, scope, resource, decision, granted_at, expires_at)`

## 4.2 `browser.db`
- `profiles (id, name, profile_type, data_dir_rel, is_default, created_at, updated_at)`
- `bookmarks (id, profile_id, folder_id, title, url, created_at, updated_at)`
- `history (id, profile_id, url, title, visit_count, last_visited_at)`
- `sessions (id, profile_id, workspace_id, name, is_active, updated_at)`
- `session_tabs (id, session_id, url, title, position, is_pinned, is_suspended)`

Setiap tabel yang terikat ke identitas pengguna wajib menyertakan `profile_id` agar isolasi antar-profil tetap terjaga pada level kueri.

---

# 5. ARSITEKTUR ENKRIPSI PORTABEL (MENGATASI BATASAN DPAPI)

Sesuai evaluasi pada `RPB-DOC-06 §9.3` (`SEC-P04`), **Windows DPAPI** terikat ke akun pengguna dan mesin Windows tertentu sehingga file terenkripsi DPAPI **tidak dapat dibuka di PC lain** saat menggunakan USB (*Portable Mode*).

Oleh karena itu, proyek menetapkan arsitektur enkripsi **Portable-First**:

1. **Format Vault Portabel (`data/security/vault.rpbvault`):**
   - **Key Derivation:** `Argon2id` dari *Master Password* pengguna + salt acak per vault.
   - **Authenticated Encryption:** `XChaCha20-Poly1305` (atau `AES-256-GCM`) untuk mengenkripsi payload kredensial, API keys, dan token gateway.
   - **Portabilitas:** Vault dapat dipindahkan antar-PC melalui USB atau di-restore dari backup selama pengguna mengetahui *Master Password*.
2. **DPAPI sebagai Opsional Lokal (*Convenience Unlock*):**
   - Di mesin lokal yang sama (*Local Mode*), pengguna boleh mengaktifkan opsi *Quick Unlock* menggunakan DPAPI untuk menyimpan kunci sesi sementara, dengan peringatan jelas bahwa kunci DPAPI tersebut tidak ikut berpindah saat dibawa ke PC lain.
3. **Pemulihan (*Recovery Key*):**
   - Saat pembuatan vault pertama kali, sistem menghasilkan *Recovery Key* offline yang dapat dicetak atau disimpan terpisah oleh pengguna.

---

# 6. MANAJEMEN CACHE, KUOTA & INTEGRITAS (`RB-16`)

- **Storage Quota Manager:** Batas ukuran default untuk `data/cache/` dan halaman offline (`RB-16-004`) dapat dikonfigurasi pengguna (mis. batas cache default 1 GB dengan pembersihan *LRU*).
- **Data Integrity Checker (`RB-16-011`):**
  - Menjalankan `PRAGMA quick_check` saat startup untuk mendeteksi korupsi database sebelum UI dibuka.
  - Jika terdeteksi korupsi, aplikasi masuk ke mode pemulihan aman dan menawarkan restore dari backup terakhir tanpa menimpa file rusak secara diam-diam.
- **Migrasi:** Setiap perubahan skema menggunakan file migrasi SQL berurutan yang dieksekusi di dalam transaksi atomik. Sebelum migrasi mayor dijalankan, sistem membuat *pre-migration snapshot* otomatis.

---

# 7. BACKUP, RESTORE & DATA PORTABILITY (`RB-17`)

## 7.1 Jenis Backup
- **Full Backup:** Seluruh database (`browser.db`, `workspace.db`, `security.db`, `intelligence.db`, `system.db`), `config/`, dan `vault.rpbvault`.
- **Selective Backup:** Pengguna memilih kategori data (mis. hanya Bookmarks & Notes, tanpa Cache atau History).

## 7.2 Keamanan & Validasi Backup
- File backup dikemas dalam arsip terstruktur (`.rpbbackup`) disertai manifest JSON berisi versi skema, timestamp, dan hash **SHA-256** setiap komponen.
- Backup yang menyertakan data sensitif atau vault **wajib dienkripsi** menggunakan kunci yang diturunkan dari *Master Password* atau passphrase backup khusus.
- Proses **Restore** wajib memvalidasi manifest dan checksum terlebih dahulu, menampilkan ringkasan data yang akan ditimpa, dan meminta konfirmasi pengguna sebelum mengganti data aktif.

---

# 8. ACCEPTANCE CRITERIA

1. Seluruh data inti Stage 1 tersimpan di SQLite lokal dan bertahan setelah restart.
2. Tidak ada data *Private Session* yang tertulis ke `browser.db`.
3. `vault.rpbvault` dapat dibuka di PC Windows berbeda menggunakan *Master Password* yang sama.
4. Backup terenkripsi dapat divalidasi dan dipulihkan tanpa kehilangan integritas data.
5. Simulasi korupsidatabase terdeteksi saat startup dan tidak menyebabkan crash tanpa pesan.

**STATUS: FINAL v1.0.0**

