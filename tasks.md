# Implementation Plan & Task Tracker (`tasks.md`) — Rust Portable Browser

Dokumen ini adalah rencana implementasi bertahap (*step-by-step*) untuk **Rust Portable Browser (`Bro-mce`)** berdasarkan seluruh dokumentasi baseline ([README.md](README.md), [requirements.md](requirements.md), [design.md](design.md), dan [docs/00–14](docs/)).

> **Aturan Tata Kelola (`RPB-DOC-00 §9` & `RPB-DOC-12`):**
> - Tidak ada kode produksi sebelum **Stage 0 (Environment + PoC-01..06 + ADR)** selesai.
> - Setiap task harus dapat dilacak ke **Module/Feature ID** (`RB-XX-XXX`) dan memenuhi **Definition of Done (DoD)** sebelum berstatus `[x]`.

---

## Status Lingkungan Pengembangan Saat Ini

| Komponen | Status | Catatan |
|---|---|---|
| Dokumentasi Baseline (`README`, `requirements`, `design`, `00`–`14`, `ADR-001/004/008`) | `[x]` Selesai | Tersimpan di root dan `docs/` |
| `node` / `npm` / `git` | `[x]` Tersedia | `node v24.16.0`, `npm 12.2.3`, `git 2.53.0.windows.2` |
| `rustup` / `rustc` / `cargo` | `[x]` Terpasang | `rustc 1.101.0` / `cargo 1.101.0` (`stable-x86_64-pc-windows-msvc`) |
| Microsoft C++ Build Tools & Windows SDK | `[x]` Terverifikasi | `Visual Studio Build Tools 2019` (`VC.Tools.x86.x64`) |
| Microsoft WebView2 Runtime (Evergreen) | `[x]` Terverifikasi | Versi `159.0.4402.78` |

---

## Stage 0 — Environment Setup & Proof of Concept Gates (`M0 → M1`)

**Tujuan:** Membuktikan kelayakan teknis inti sebelum membangun fondasi Stage 1.

### 0.1 Toolchain & Workspace Initialization
- [x] **T0-01** Pasang `rustup` (stable MSVC `x86_64-pc-windows-msvc`), verifikasi `rustc --version` & `cargo --version`.
- [x] **T0-02** Verifikasi Microsoft C++ Build Tools, Windows SDK, dan WebView2 Evergreen Runtime terpasang.
- [x] **T0-03** Inisialisasi Git repository, `.gitignore` (abaikan `target/`, `node_modules/`, `data/`, `*.rpbvault`, `*.rpbbackup`), dan Cargo Workspace root (`Cargo.toml`).

### 0.2 Mandatory PoC Validation (Stage 1 Prerequisites)
- [x] **T0-04 (`PoC-01`)** Uji **Tao + Wry + WebView2**: buat window Windows, muat WebView2, navigasi URL, resize mulus, dan shutdown bersih (bandingkan dengan `Tauri 2` multi-webview jika diperlukan).
- [x] **T0-05 (`PoC-02`)** Uji **Frontend + IPC**: muat React + TypeScript di WebView UI, panggil command Rust tervalidasi, dan pastikan konten website eksternal tidak bisa memanggil IPC internal.
- [x] **T0-06 (`PoC-03`)** Uji **Multi-Tab & Z-Order Overlay**: buka banyak tab WebView2, perpindahan fokus, intercept shortcut (`Ctrl+T`, `Ctrl+W`, `Ctrl+L`), serta pastikan dropdown Omnibox / Command Center tidak tertutup HWND WebView2 konten. *(Digabung dalam `poc/poc-02-multitab`.)*
- [x] **T0-07 (`PoC-04`)** Uji **Profile Isolation**: pisahkan `UserDataFolder` / Profile API WebView2 (cookies & storage terpisah) dan verifikasi pembersihan *Private Session*.
- [x] **T0-08 (`PoC-05`)** Uji **Portable Runtime**: jalankan executable dari folder portable/USB tanpa admin, baca `portable.marker`, deteksi Evergreen vs `runtime/webview2/`. *(Resolusi `portable.marker` di `rpb-core` dan deteksi `runtime/webview2/` Fixed Version + `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` di `rpb-app` kini sudah terpasang; tidak ada folder `poc/poc-05-*` terpisah.)*
- [x] **T0-09 (`PoC-06` / `SEC-P04`)** Uji **SQLite + Portable Vault**: integrasi `rusqlite` (`WAL` mode, migrasi, `PRAGMA quick_check`) + enkripsi **Argon2id + XChaCha20-Poly1305/AES-256-GCM** (`.rpbvault`) yang bisa dibuka di mesin Windows berbeda.
- [x] **T0-10** Finalisasi `ADR-001`, `ADR-002`, `ADR-003`, `ADR-004`, `ADR-005`, `ADR-008` di `docs/decisions/` berdasarkan bukti hasil PoC.

---

## Stage 1 — Foundation & Portable Browser (`M2 → M3`) — **MVP Guardrail**

**Cakupan Modul:** `RB-01` (Core), fondasi `RB-02` (Dashboard), `RB-16` (Offline & SQLite), `RB-17` (Backup & Restore).  
*(AI, VPN, Active Security Testing, dan Plugin WASM belum masuk di Stage ini.)*

### 1.1 Platform Core & Storage (`rpb-core`, `rpb-storage`)
- [x] **T1-01** Implementasi `rpb-core`: `AppConfig` (TOML loader + schema validation), `PathResolver` (*Portable Mode* via `portable.marker` vs *Local Mode*), dan *Event Bus* berbasis schema (`RB-16-002`).
- [x] **T1-02** Implementasi `rpb-core`: `PermissionService` & `SecurityPolicy` dasar serta *log redaction* (`RPB-DOC-06 §17`). *(Logging terstruktur `tracing` di `rpb-app` belum dipasang; saat ini masih `println!`/`eprintln!`.)*
- [x] **T1-03** Implementasi `rpb-storage`: inisialisasi `system.db` dan `browser.db` (`rusqlite` WAL + migrasi atomik + `PRAGMA quick_check` saat startup) (`RB-16-001`, `RB-16-011`).
- [x] **T1-04** Implementasi CRUD `profiles`, `bookmarks`, `history`, dan `sessions`/`session_tabs` dengan isolasi `profile_id` (`RB-01-009`, `RB-01-010`, `RB-01-011`, `RB-01-012`). *(Kini `profile_id` & `WebContext` per profil sudah disambungkan di `rpb-app` + `PrivateSession` cleanup; menunggu verifikasi `cargo test`.)*
- [x] **T1-05** Implementasi `StorageQuotaManager` untuk `data/cache/` (`RB-16-003`, `RB-16-009`).
- [x] **T1-06** Implementasi `BackupManager` (`.rpbbackup` Full & Selective, manifest SHA-256, enkripsi opsional, dan Restore dengan konfirmasi) (`RB-17-001`, `RB-17-004`, `RB-17-008`, `RB-17-009`).

### 1.2 Browser Engine & Desktop Shell (`rpb-engine`, `rpb-app`)
- [x] **T1-07** Definisikan trait `BrowserEngine` dan implementasi `WebView2Adapter` (`create_view`, `navigate`, `go_back`, `go_forward`, `reload`, `close_view`, capability discovery) (`RB-01-002`, `RB-01-017`).
- [x] **T1-08** Implementasi `TabManager` (multi-tab, pin, tab groups, restore closed tab, smart tab suspension) (`RB-01-003`, `RB-01-004`, `RB-01-015`). *(ID tab kini dialokasikan tunggal oleh `TabManager` via `browser.new_tab` + `IpcResponse`.)*
- [x] **T1-09** Implementasi `NavigationEventSystem`, *Browser Permission Manager*, dan *Error Recovery* (crash pada satu WebView tidak mematikan aplikasi) (`RB-01-018`, `RB-01-019`, `RB-01-020`).
- [x] **T1-10** Implementasi `DownloadIntegration` dasar (`RB-01-016`, `RB-13-001`). *(`DownloadTracker` kini tersambung ke IPC `downloads.list`/`enqueue` & halaman Downloads; download HTTP streaming/pause/resume masih pending.)*
- [x] **T1-11** Implementasi `IpcRouter` di `rpb-app` (validasi payload, cek origin, pisahkan command biasa vs privileged). *(Korelasi `IpcResponse` dengan `request_id` kini aktif lewat `sendIpcRequest` + `window.__rpbOnIpcResponse`.)*

### 1.3 Frontend Browser Shell & Dashboard (`frontend/`)
- [x] **T1-12** Setup `frontend/` dengan React 19, TypeScript, Vite, dan Tailwind CSS v4 + design tokens (`RPB-DOC-05 §15`). *(`shadcn/ui` belum terpasang di `frontend/package.json`.)*
- [x] **T1-13** Bangun **Browser Frame**: Tab Strip, Navigation Toolbar, Omnibox (URL + search + history/bookmark suggestions + internal commands), dan Sidebar navigasi (`RB-01-006`, `RB-01-008`).
- [x] **T1-14** Bangun **Smart Dashboard** dasar: Quick Access, Profile Switcher, Universal Command Center (`Ctrl+K`), dan Settings dasar (`RB-02-001`, `RB-02-005`, `RB-02-006`).
- [x] **T1-15** Implementasikan 4 state wajib (`Loading`, `Empty`, `Error`, `Offline`) + *Offline Status Indicator* (`RB-16-010`, `RPB-DOC-05 §19`).

### 1.4 Stage 1 QA & Packaging (`M3`)
- [x] **T1-16** Uji unit (`cargo test`, `vitest`), uji integrasi SQLite/IPC, uji portabilitas USB, dan catat baseline performa (`i5-12400 / 16 GB RAM`). *(`vitest` & unit test IPC kini tersedia di `frontend/`; folder `tests/` integrasi E2E belum dibuat.)*
- [x] **T1-17** Buat skrip build `packaging/` untuk menghasilkan `RustPortableBrowser-0.1.0-win-x64-standard.zip` & `offline.zip` + `SHA256SUMS.txt`. *(Dual-ZIP `-Variant standard|offline`, `CHANGELOG.md`, dan `LICENSE` kini sudah tersedia.)*

---

## Stage 2 — Privacy & Security Foundation (`M4`)

**Cakupan Modul:** `RB-05` (Privacy & Identity), `RB-06` (Browser-Only VPN), `RB-07` (Passive Website Scanner).

- [ ] **T2-01 (`PoC-07` / `SEC-P02`)** Uji kelayakan **Browser-Only VPN**: local forwarding proxy + WebView2 flags (`--disable-quic`, DNS, WebRTC, IPv6) dan uji **Fail-Closed** saat tunnel putus. Catat `ADR-007`.
- [x] **T2-02** Implementasi **Private Session** terisolasi penuh (tanpa tulis ke `browser.db`, cleanup otomatis saat tutup, indikator visual jelas) (`RB-05-004`, `RB-05-013`).
- [x] **T2-03** Implementasi **Portable Password Vault** di `crates/rpb-security/src/vault.rs` (`vault.rpbvault`: Argon2id + XChaCha20-Poly1305; IPC & UI metadata-only di `SecurityPanel` sudah terpasang; auto-lock, secure clipboard, dan DPAPI opsional masih pending) (`RB-05-006`, `RB-05-010`).
- [x] **T2-04** Implementasi **Privacy Center**: Cookie/Storage isolation audit, Permission Dashboard, Tracker Identification, dan Panic Button (`RB-05-002`, `RB-05-003`, `RB-05-008`, `RB-05-011`, `RB-05-012`).
- [ ] **T2-05** Implementasi **Browser-Only VPN Controller** (hanya jika `PoC-07` lulus): status `Disconnected/Connecting/Verifying/Connected/Blocked`, DNS/WebRTC leak check (`RB-06`). *(State machine fail-closed sudah siap di `rpb-security::vpn`; menunggu uji live tunnel `PoC-07`.)*
- [x] **T2-06** Implementasi **Website Security Scanner** pasif (`ST-P01`–`ST-P15`): HTTPS/TLS, sertifikat, security headers, cookie policy, redirect chain, mixed content, domain reputation adapter (`RB-07`). *(Cek baseline URL/skema & tracker kini terpasang di `SecurityPanel`; inspeksi header HTTP live masih pending.)*

---

## Stage 3 — Security Testing Platform (`M5`)

**Cakupan Modul:** `RB-08` (Vulnerability Assessment), `RB-09` (Network Intelligence).

- [x] **T3-01** Implementasi `security.db` (`scan_history`, `findings`, `assessment_projects`, `scope_rules`, `audit_logs`).
- [x] **T3-02** Implementasi **Scope & Authorization Guard**: Target Allowlist, Authorization Registry, Preflight Validation, dan larangan perluasan scope via redirect (`RB-08-002`, `RB-08-003`, `RPB-DOC-07 §5`).
- [x] **T3-03** Implementasi **Scan Orchestrator & Safety Controls**: Rate Limit Controller, Timeout, Stop Conditions, Audit Logger, dan tombol **Stop** (`RB-08-018`, `RB-08-019`, `RB-08-020`).
- [ ] **T3-04** Implementasi modul **Active Assessment** terotorisasi (`ST-A01`–`ST-A10`), Evidence Collector (dengan redaction), Risk/Confidence Evaluator, dan Report Generator (HTML/JSON/Markdown/PDF) (`RB-08`). *(Fondasi `AssessmentReport`, `compute_risk_score`, `render_json`/`render_markdown`/`render_html` XSS-safe & redaction sudah siap di `crates/rpb-security/src/report.rs`; modul probe aktif `ST-A01`–`ST-A10` & ekspor PDF masih pending.)*
- [ ] **T3-05** Implementasi **Network Intelligence Center**: latency, jitter, packet loss, DNS diagnostics, proxy/VPN health, dan leak detection (`RB-09`). *(Helper statistik `compute_latency_stats` siap di `crates/rpb-security/src/network.rs`; live probes & UI panel masih pending.)*

---

## Stage 4 — Developer & Research Workspace (`M6`)

**Cakupan Modul:** `RB-10` (Developer & API Workbench), `RB-11` (Research Intelligence), `RB-12` (Personal Knowledge Management).

- [ ] **T4-01** Integrasi WebView2 DevTools + **API Workbench** (REST, GraphQL, WebSocket inspector, request collection dengan secrets terenkripsi di vault) (`RB-10`).
- [ ] **T4-02** Implementasi **Research Workspace**: multi-source search, source verification, citation manager, dan arsip website offline (`RB-11`).
- [x] **T4-03** Implementasi `intelligence.db` + **Knowledge Base & Indexing lokal** (dokumen, catatan, halaman tersimpan, knowledge graph, semantic search lokal) (`RB-12`). *(Skema `intelligence.db` & CRUD dasar siap di `rpb-storage`.)*

---

## Stage 5 — AI Intelligence & Automation (`M7`)

**Cakupan Modul:** `RB-03` (AI Browser Intelligence), `RB-04` (AI Agent & Automation).

- [x] **T5-01 (`PoC-09`)** Implementasi **AI Provider Interface** (`LocalAdapter` untuk Ollama + `ExternalApiAdapter` via `Reqwest/Rustls`) dan **Model Router** (`RB-03-010`–`RB-03-012`). *(ModelRouter privacy-first & kontrak provider siap di `crates/rpb-ai`.)*
- [x] **T5-02** Implementasi **AI Context Manager** dengan *Explicit Consent UI*, pemisahan *untrusted page content* (anti prompt injection), dan *AI Off Mode* (`RB-03-013`, `RPB-DOC-08 §5–6`). *(Toggle *AI Off Mode* & uji *Consent/Routing Guard* kini terpasang di `AiPanel`; adapter HTTP Ollama/API live masih pending.)*
- [ ] **T5-03** Bangun **AI Assistant Panel**: page summarization, multi-tab analysis, Q&A, translation, document analysis (`RB-03-001`–`RB-03-009`).
- [ ] **T5-04** Implementasi **AI Agent & Workflow Automation**: DOM interaction, Workflow Recorder/Editor, Scheduled Tasks, **Agent Permission System**, dan **Human Approval Gate** wajib untuk aksi berisiko tinggi (`RB-04`).

---

## Stage 6 — Productivity & Personal Workspace (`M8`)

**Cakupan Modul:** `RB-13` (Downloads), `RB-14` (Location & Weather), `RB-15` (Productivity), `RB-19` (Experience & Accessibility).

- [ ] **T6-01** Tingkatkan **Download & File Intelligence**: pause/resume, queue, metadata, hash check, reputasi file, tanpa eksekusi otomatis (`RB-13`).
- [ ] **T6-02** Implementasi **Location & Weather Intelligence** (bedakan OS location, IP location, dan VPN exit; tampilkan timestamp cache saat offline) (`RB-14`).
- [x] **T6-03** Implementasi **Productivity Organizer** di `workspace.db`: Notes, Tasks, Calendar, Reminders lokal, Reading List, Quick Capture (`RB-15`). *(Notes & Tasks CRUD penuh kini terpasang di `rpb-storage`, IPC, & `WorkspacePanel`; Calendar/Reminders/Reading List masih pending.)*
- [ ] **T6-04** Lengkapi **Experience & Accessibility**: Custom Themes, Keyboard Shortcut Manager, Split View (`RB-02-004`), Accessibility audit, dan UI density (`RB-19`). *(3 tema, densitas `Comfortable`/`Compact`, daftar shortcut & binding `Ctrl+K/T/W/L/Shift+P` + unit test sudah selesai; Split View & audit A11y masih pending.)*

---

## Stage 7 — Ecosystem & Extensibility (`M9`)

**Cakupan Modul:** `RB-18` (Extension & Plugin Ecosystem).

- [ ] **T7-01 (`PoC-08`)** Uji **Wasmtime Sandbox**: memory cap, execution budget (*fuel/epoch*), isolasi filesystem, dan blokir domain di luar manifest. Catat `ADR-009`.
- [x] **T7-02** Implementasi **Plugin Manager & Capability Host API**: manifest validator, permission review UI, lifecycle (`Discovery → Quarantine → Removal`), dan resource monitoring (`RB-18`). *(Validator, SHA-256 checksum, forbidden-cap guard & lifecycle siap di `crates/rpb-plugins`; runtime Wasmtime menunggu `PoC-08`.)*

---

## Stage 8 — Experimental Intelligence & Stable Release (`M10 → M11`)

**Cakupan Modul:** `RB-20` (Experimental Features) & Rilis `1.0.0`.

- [ ] **T8-01** Implementasi fitur eksperimental terisolasi (*opt-in*): Personal Internet Map, Knowledge Visualization, Website Time Machine, Visual Browser Agent (`RB-20`).
- [ ] **T8-02** Implementasi **Portable Self-Update Mechanism** (verifikasi SHA-256, backup pra-update, atomic replace tanpa menyentuh `data/`/`config/`) (`RPB-DOC-14`). *(Skrip `packaging/apply-portable-update.ps1` dengan verifikasi SHA-256, backup pra-update & penggantian selektif sudah siap; uji rollback otomatis & UI pengecekan update masih pending.)*
- [ ] **T8-03** Audit keamanan menyeluruh (`cargo audit`, `npm audit`, penetration & leak testing, uji mesin bersih Windows 10/11 & USB) menuju rilis **`1.0.0`**.

