# System & Technical Design — Rust Portable Browser

Dokumen ini merangkum arsitektur teknis dan keputusan desain utama **Rust Portable Browser (`Bro-mce`)** sebagai pelengkap [README.md](README.md). Spesifikasi rinci per subsistem berada di direktori [docs/](docs/) dan [docs/decisions/](docs/decisions/).

---

## 1. Architectural Overview (8-Layer Modular Design)

Sistem mengadopsi **Modular Layered Architecture** dengan **Rust** sebagai backend core, **React + TypeScript (`shadcn/ui` + Tailwind CSS)** sebagai presentation layer, dan **Microsoft WebView2** sebagai browser engine awal di balik lapisan abstraksi.

```text
[L1] Presentation Layer      : React + TypeScript (Browser Frame, Tabs, Omnibox, Dashboard, Panels)
        │  Validated IPC (Command / Response / Events)
[L2] Application Layer       : rpb-app (Lifecycle, Command Handler, State & Workflow Orchestrator)
        │
[L3] Browser Platform Core   : rpb-core (Event Bus, Permission Service, Security Policy, Config)
        │
[L4] Functional Modules      : RB-01 ... RB-20 (Terisolasi, berkomunikasi lewat kontrak & Event Bus)
        │
[L5–L6] Services & Engine    : rpb-storage (SQLite) | rpb-engine (WebView2) | rpb-security | rpb-ai | rpb-plugins
        │
[L8] Windows 10/11 x64       : Native Windowing (Tao/Wry), Filesystem Portable, WebView2 Runtime
```

Detail lengkap: [03-SYSTEM-ARCHITECTURE.md](docs/03-SYSTEM-ARCHITECTURE.md).

---

## 2. Cargo Workspace & Codebase Design

Untuk menegakkan batas dependensi antar-modul pada level compiler, repositori dirancang menggunakan **Cargo Workspace**:

| Crate / Directory | Tanggung Jawab Utama |
|---|---|
| `crates/rpb-core` | Domain types, *Event Bus*, *Configuration Manager*, *Permission Service*, `redact_secret` |
| `crates/rpb-storage` | `rusqlite` (WAL mode), 5 domain DBs (`system`, `browser`, `security`, `workspace`, `intelligence`), `StorageQuotaManager`, `.rpbbackup` |
| `crates/rpb-engine` | `BrowserEngine` trait, *Microsoft WebView2 Adapter*, `TabManager`, `DownloadTracker` |
| `crates/rpb-security` | *Private Session*, *Portable Vault* (`vault.rpbvault`: `Argon2id + XChaCha20-Poly1305`), *Passive Scanner*, *ScopeGuard*, *VpnController* (fail-closed) |
| `crates/rpb-ai` | *AI Provider Interface* contracts, privacy-first *Model Router*, *Consent & Human Approval Gates* |
| `crates/rpb-plugins` | Plugin manifest validator, SHA-256 verification, lifecycle guard (sandbox **Wasmtime** menunggu `PoC-08`) |
| `crates/rpb-app` | Entry point binary (`Tao + Wry`), *IPC Router* (`IpcCommand`), integrasi `frontend/dist` via custom protocol `rpb://` |
| `frontend/` | Aplikasi UI React 19 + TypeScript + Tailwind CSS v4 (Vite); `shadcn/ui` opsional/belum terpasang |

Referensi roadmap: [13-DEVELOPMENT-ROADMAP.md](docs/13-DEVELOPMENT-ROADMAP.md).

---

## 3. Core Subsystem Designs

### 3.1 Desktop Shell & Browser Engine (`rpb-app` + `rpb-engine`)
- **Desktop Shell (`ADR-001`):** Menggunakan **Tao + Wry** (telah divalidasi oleh `poc-01-shell` dan `poc-02-multitab`).
- **Engine Abstraction:** Seluruh operasi tab dan navigasi melalui trait `BrowserEngine` agar *Browser Core* tidak terikat mati pada API spesifik WebView2 dan membuka jalan evaluasi engine masa depan (mis. Servo).
- **Boundary UI vs Web Content:** Konten website di WebView2 diisolasi dari halaman internal dan *privileged IPC*; overlay UI (Omnibox dropdown, Command Center, dialog izin) wajib memiliki *z-order* dan kontrol fokus yang aman.

### 3.2 IPC & Event Bus
- **IPC Security:** Frontend hanya mengirim *Command* terstruktur (`command`, `request_id`, `payload`). Backend memvalidasi skema, kepemilikan resource, dan izin sebelum mengeksekusi. Website tidak dapat memanggil IPC internal.
- **Event Bus:** Komunikasi lintas modul (`RB-01` s.d. `RB-20`) bersifat *pub-sub* berbasis skema dengan payload minimal; kegagalan subscriber tidak boleh menjatuhkan *Browser Core*.

### 3.3 Database & Portable Vault (`rpb-storage`, `rpb-security`, `ADR-004`)
- **5 Domain SQLite (`data/database/`):** `browser.db`, `workspace.db`, `security.db`, `intelligence.db`, dan `system.db` menggunakan `rusqlite` (`WAL` mode + `PRAGMA quick_check` saat startup).
- **Private Session Isolation:** Tidak ada data *Private Session* yang ditulis ke `browser.db` atau `intelligence.db`.
- **Portable Encryption (`crates/rpb-security/src/vault.rs`):** `vault.rpbvault` menggunakan **Argon2id + XChaCha20-Poly1305** dari *Master Password* agar kredensial tetap portabel antar-PC via USB; Windows DPAPI hanya opsional untuk *Quick Unlock* lokal.
- **Backup & Restore:** Paket `.rpbbackup` dengan manifest JSON + verifikasi hash **SHA-256** sebelum restore. *(Catatan: enkripsi opsional dan SQLite WAL checkpoint live masih perlu diperkuat.)*

Detail lengkap: [09-DATABASE-DATA-MANAGEMENT.md](docs/09-DATABASE-DATA-MANAGEMENT.md).

### 3.4 Network, Privacy & Security Testing (`rpb-security`)
- **Browser-Only VPN (`RB-06`):** Wajib melalui **PoC-07** untuk membuktikan tidak ada kebocoran DNS, WebRTC, IPv6, maupun QUIC/UDP pada WebView2. Menerapkan kebijakan **Fail-Closed**: putusnya tunnel langsung memblokir trafik *Private Session*.
- **Security Testing Engine (`RB-07`, `RB-08`):**
  - *Passive Scan* (`ST-P01`–`ST-P15`) aman untuk website publik.
  - *Active Assessment* (`ST-A01`–`ST-A10`) dikunci oleh *Scope & Authorization Guard*, *Allowlist*, *Rate Limit*, *Audit Logger*, dan *Stop Mechanism*.

Detail lengkap: [06-SECURITY-PRIVACY-ARCHITECTURE.md](docs/06-SECURITY-PRIVACY-ARCHITECTURE.md), [07-SECURITY-TESTING-ENGINE.md](docs/07-SECURITY-TESTING-ENGINE.md).

### 3.5 AI, Agents & Plugins (`rpb-ai`, `rpb-plugins`)
- **AI Router & Prompt Injection Defense:** Konten web diperlakukan sebagai *untrusted data*. Pengiriman konteks ke *External API* membutuhkan persetujuan eksplisit; aksi agent berisiko tinggi wajib melewati **Human Approval Gate**.
- **Plugin Sandbox:** Eksekusi plugin menggunakan **WASM / Wasmtime** dengan batas memori, *fuel/timeout*, dan *capability-based permissions* tanpa akses ke `vault.rpbvault` atau *Security Policy*.

Detail lengkap: [08-AI-AGENT-ARCHITECTURE.md](docs/08-AI-AGENT-ARCHITECTURE.md), [11-PLUGIN-EXTENSION-ARCHITECTURE.md](docs/11-PLUGIN-EXTENSION-ARCHITECTURE.md).

### 3.6 UI/UX & Portable Packaging
- **UI Architecture:** Browser Frame modular dengan 5 mode tampilan (*Standard*, *Focus*, *Workspace*, *Split View*, *Compact*) dan 4 state wajib pada setiap modul (`Loading`, `Empty`, `Error`, `Offline`).
- **Dual Portable ZIP (`ADR-008`):** Paket *Standard* (Evergreen WebView2 check) dan paket *Offline* (Fixed Version WebView2 di `runtime/webview2/`), mendukung *Portable Mode* (`portable.marker`) maupun *Local Mode* (`%LOCALAPPDATA%`).

Detail lengkap: [05-UI-UX-DESIGN-SPECIFICATION.md](docs/05-UI-UX-DESIGN-SPECIFICATION.md), [10-OFFLINE-PORTABLE-DISTRIBUTION.md](docs/10-OFFLINE-PORTABLE-DISTRIBUTION.md), [14-DEPLOYMENT-MAINTENANCE-UPDATES.md](docs/14-DEPLOYMENT-MAINTENANCE-UPDATES.md).

