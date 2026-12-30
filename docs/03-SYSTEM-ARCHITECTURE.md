# 03 — SYSTEM ARCHITECTURE

# RUST PORTABLE BROWSER

**Personal Intelligent Browser & Digital Operations Platform**

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-03 |
| Version | 1.0.0-draft |
| Status | Proposed Architecture |
| Date | 2026-12-28 |
| Parent Document | RPB-DOC-01 |
| Related Document | RPB-DOC-02 |
| Architecture Style | Modular Layered Architecture |
| Core Language | Rust |
| Initial Browser Engine | Microsoft WebView2 |
| Target Platform | Windows 10/11 x64 |

---

# 1. PURPOSE

Dokumen ini mendefinisikan arsitektur sistem Rust Portable Browser.

Tujuannya adalah menetapkan:

1. Struktur keseluruhan aplikasi.
2. Pembagian tanggung jawab frontend dan backend.
3. Hubungan browser engine dengan aplikasi utama.
4. Struktur modul dan service.
5. Mekanisme komunikasi internal.
6. Pengelolaan data dan penyimpanan.
7. Pengamanan proses dan komunikasi.
8. Integrasi AI dan automation.
9. Integrasi jaringan dan browser-only VPN.
10. Sistem distribusi portable.

Dokumen ini menjadi acuan teknis sebelum implementasi dimulai.

# 2. ARCHITECTURAL PRINCIPLES

Arsitektur harus mengikuti prinsip berikut.

## 2.1 Modular by Design

Setiap modul memiliki tanggung jawab dan antarmuka yang jelas.

Modul tidak boleh mengakses implementasi internal modul lain secara langsung tanpa melalui interface yang disepakati.

## 2.2 Security by Design

Keamanan harus dibangun sejak awal.

Khususnya:

- Process isolation.
- Least privilege.
- Secure IPC.
- Permission enforcement.
- Data encryption.
- Network isolation.
- Plugin sandboxing.
- Secure update mechanism.

## 2.3 Local-first

Data inti disimpan pada perangkat pengguna.

Layanan cloud bersifat opsional dan hanya digunakan ketika dibutuhkan.

## 2.4 Offline-capable

Kegagalan internet tidak boleh menyebabkan seluruh aplikasi berhenti.

## 2.5 Graceful Degradation

Jika salah satu modul gagal, browser inti tetap dapat berjalan.

Contoh:

- AI tidak tersedia: browsing tetap berjalan.
- VPN tidak tersedia: private session diblokir sesuai kebijakan fail-closed.
- Weather API tidak tersedia: tampilkan cache dan waktu pembaruannya.
- Plugin crash: plugin dihentikan tanpa merusak aplikasi utama.

## 2.6 Replaceable Components

Komponen yang berpotensi berubah harus menggunakan abstraction layer.

Contoh:

- Browser engine.
- AI provider.
- VPN gateway.
- Search provider.
- Weather provider.
- Storage backend.
- Plugin runtime.

Abstraction layer tidak berarti seluruh teknologi dapat diganti tanpa perubahan implementasi. Setiap penggantian tetap membutuhkan evaluasi kompatibilitas.

---

# 3. HIGH-LEVEL SYSTEM ARCHITECTURE

Sistem dibagi menjadi delapan lapisan.

| Layer | Nama | Tanggung Jawab |
|---|---|---|
| L1 | Presentation Layer | UI dan interaksi pengguna |
| L2 | Application Layer | Use cases dan workflow |
| L3 | Browser Platform Core | Kebijakan dan layanan inti |
| L4 | Functional Modules | Fitur RB-01 sampai RB-20 |
| L5 | Infrastructure Layer | Database, jaringan, filesystem |
| L6 | Browser Engine Layer | WebView2 dan browser integration |
| L7 | AI & External Services | Model AI dan API eksternal |
| L8 | Windows Platform Layer | Integrasi sistem operasi |

## 3.1 Architecture Overview

```mermaid
flowchart TB
    U["USER"]
    UI["PRESENTATION LAYER<br/>React + TypeScript"]
    APP["APPLICATION LAYER<br/>Use Cases / Commands"]
    CORE["BROWSER PLATFORM CORE<br/>Security / Permissions / Events"]
    MOD["FUNCTIONAL MODULES<br/>RB-01 ... RB-20"]
    INFRA["INFRASTRUCTURE LAYER<br/>Storage / Network / Logging"]
    ENGINE["BROWSER ENGINE<br/>WebView2 Adapter"]
    AI["AI PROVIDERS<br/>Local / External APIs"]
    OS["WINDOWS PLATFORM"]

    U --> UI
    UI --> APP
    APP --> CORE
    CORE --> MOD
    MOD --> INFRA
    MOD --> ENGINE
    MOD --> AI
    INFRA --> OS
    ENGINE --> OS
```

Diagram ini menunjukkan hubungan logis. Implementasi fisiknya harus menentukan batas proses dan komunikasi yang benar-benar diberlakukan.

---

# 4. APPLICATION STRUCTURE

## 4.1 Main Application

Nama internal: `rpb-app`.

Tanggung jawab:

- Application lifecycle.
- Main window.
- UI initialization.
- Backend initialization.
- Module registration.
- Service orchestration.
- Shutdown management.
- Error recovery.

Aplikasi utama menjadi entry point seluruh sistem.

## 4.2 Desktop Shell

Teknologi awal yang dipertimbangkan:

- Rust.
- Tao.
- Wry.
- WebView2.

Tanggung jawab:

- Membuat window.
- Mengelola lifecycle window.
- Menyediakan WebView.
- Mengatur integrasi frontend dan backend.
- Mengelola event desktop.

**Catatan arsitektur:** Tao + Wry merupakan arah awal, bukan keputusan final yang sudah tervalidasi. Tauri juga perlu dibandingkan sebagai alternatif desktop shell.

## 4.3 Frontend Application

Teknologi:

- React.
- TypeScript.
- CSS.
- shadcn/ui.

Tanggung jawab:

- Dashboard.
- Browser chrome.
- Tabs.
- Address bar.
- Settings.
- Module interfaces.
- Notifications.
- User interaction.

Frontend tidak boleh menjadi satu-satunya lapisan penegakan keamanan.

---

# 5. BACKEND ARCHITECTURE

Backend menggunakan Rust sebagai bahasa utama.

## 5.1 Backend Responsibilities

- Application state.
- Module orchestration.
- Security policy.
- Profile management.
- Database access.
- Filesystem access.
- Network operations.
- AI routing.
- Background tasks.
- Event processing.
- Logging.
- IPC validation.

## 5.2 Backend Service Structure

```text
Rust Portable Browser
│
├── Application
│   ├── Lifecycle
│   ├── Command Handler
│   ├── State Manager
│   └── Workflow Orchestrator
│
├── Platform Core
│   ├── Event Bus
│   ├── Permission Service
│   ├── Security Policy
│   ├── Configuration Service
│   ├── Notification Service
│   └── Scheduler
│
├── Browser Services
│   ├── Browser Manager
│   ├── Tab Manager
│   ├── Profile Manager
│   ├── Session Manager
│   └── Navigation Manager
│
├── Security Services
│   ├── Privacy Manager
│   ├── Security Scanner
│   ├── Assessment Manager
│   ├── Network Protection
│   └── Credential Manager
│
├── Intelligence Services
│   ├── AI Router
│   ├── Context Manager
│   ├── Agent Manager
│   └── Skill Manager
│
├── Data Services
│   ├── Database Manager
│   ├── Cache Manager
│   ├── Backup Manager
│   └── Indexing Service
│
└── Infrastructure
    ├── Filesystem
    ├── HTTP Client
    ├── Logging
    └── Windows Integration
```

Struktur tersebut merupakan pembagian tanggung jawab. Implementasi dapat memisahkan sebagian layanan ke proses tersendiri ketika kebutuhan isolasi membenarkannya.

---

# 6. BROWSER ENGINE ARCHITECTURE

## 6.1 Initial Engine

Browser engine awal menggunakan Microsoft WebView2.

Pertimbangan:

- Integrasi dengan Windows.
- Kompatibilitas website modern.
- Dukungan rendering Chromium.
- Ekosistem pengembangan yang matang.
- Dukungan integrasi desktop.

## 6.2 Engine Adapter

Semua komunikasi aplikasi dengan browser engine harus melalui abstraction layer.

```text
Browser Engine Interface
│
├── WebView2 Adapter
│
├── Future Engine Adapter
│
└── Engine Capability Registry
```

Contoh interface konseptual:

```rust
pub trait BrowserEngine {
    fn create_view(&self) -> Result<BrowserView, EngineError>;

    fn navigate(
        &self,
        view_id: ViewId,
        url: &str
    ) -> Result<(), EngineError>;

    fn go_back(
        &self,
        view_id: ViewId
    ) -> Result<(), EngineError>;

    fn go_forward(
        &self,
        view_id: ViewId
    ) -> Result<(), EngineError>;

    fn reload(
        &self,
        view_id: ViewId
    ) -> Result<(), EngineError>;

    fn close_view(
        &self,
        view_id: ViewId
    ) -> Result<(), EngineError>;
}
```

Kode tersebut merupakan ilustrasi kontrak, bukan interface final WebView2.

## 6.3 Engine Capabilities

Engine adapter harus menyediakan capability discovery.

Contoh:

- Tab support.
- Navigation events.
- Permission handling.
- Download handling.
- Cookie access.
- Storage access.
- Network interception.
- DevTools integration.
- Profile configuration.
- Process management.

Fitur hanya boleh diaktifkan apabila capability yang dibutuhkan tersedia dan telah diuji.

## 6.4 Future Engine Evaluation

Servo dapat dievaluasi sebagai kandidat alternatif pada masa mendatang.

Namun, penggantian Chromium/WebView2 dengan Servo tidak boleh diasumsikan mudah karena terdapat perbedaan:

- Web compatibility.
- API integration.
- Extension support.
- Security model.
- Rendering behavior.
- Media support.
- Network architecture.

---

# 7. PROCESS ARCHITECTURE

Arsitektur proses harus memisahkan fungsi berdasarkan tingkat kepercayaan dan risiko.

## 7.1 Proposed Process Model

```text
RPB Main Process
│
├── Frontend WebView
│
├── Rust Application Core
│
├── Browser Engine Processes
│
├── Optional Security Worker
│
├── Optional AI Worker
│
└── Optional Plugin Workers
```

## 7.2 Process Responsibilities

| Process | Responsibility |
|---|---|
| Main Process | Lifecycle dan orchestration |
| Frontend | UI |
| WebView2 Processes | Rendering dan website execution |
| Security Worker | Security assessment workloads |
| AI Worker | AI inference dan agent orchestration |
| Plugin Worker | Eksekusi plugin terisolasi |

Tidak semua worker harus dibuat pada tahap awal. Pemisahan proses ditentukan berdasarkan kebutuhan keamanan, kompatibilitas, dan overhead.

## 7.3 Process Isolation Rules

- Website content tidak boleh memperoleh akses langsung ke filesystem aplikasi.
- Plugin tidak boleh berjalan dengan hak akses penuh aplikasi.
- Agent tidak boleh melewati permission service.
- Security assessment tidak boleh mengendalikan browser utama tanpa otorisasi.
- Worker crash tidak boleh menyebabkan seluruh browser crash.
- IPC antaraplikasi harus divalidasi.

**Feasibility Required:** Tingkat isolasi proses WebView2 dan kemampuan mengendalikan lifecycle browser engine harus dibuktikan melalui prototype.

---

# 8. IPC ARCHITECTURE

IPC adalah mekanisme komunikasi antara frontend, backend, dan worker.

## 8.1 Communication Channels

| Channel | Fungsi |
|---|---|
| Frontend → Backend | User commands |
| Backend → Frontend | State updates |
| Backend → Worker | Task dispatch |
| Worker → Backend | Task results |
| Module → Event Bus | Internal events |
| Backend → Browser Engine | Browser commands |

## 8.2 Command Structure

Contoh:

```json
{
  "command": "browser.navigate",
  "request_id": "request-001",
  "payload": {
    "tab_id": "tab-001",
    "url": "https://example.com"
  }
}
```

Semua command harus memiliki:

- Command identifier.
- Request identifier.
- Validated payload.
- Permission check.
- Result status.
- Error handling.

Contoh response:

```json
{
  "request_id": "request-001",
  "status": "success",
  "result": {
    "tab_id": "tab-001"
  }
}
```

## 8.3 IPC Security Rules

1. Jangan mempercayai payload frontend.
2. Validasi seluruh input.
3. Validasi kepemilikan resource.
4. Terapkan permission check.
5. Batasi ukuran pesan.
6. Terapkan timeout.
7. Jangan mengirim secrets melalui log.
8. Gunakan origin restrictions.
9. Pisahkan command biasa dan privileged command.
10. Tolak command yang tidak dikenal.

---

# 9. EVENT BUS ARCHITECTURE

Event Bus digunakan untuk komunikasi antar-modul.

## 9.1 Event Categories

- Browser Events.
- Navigation Events.
- Profile Events.
- Security Events.
- AI Events.
- Network Events.
- Download Events.
- Workspace Events.
- System Events.

## 9.2 Event Structure

Contoh:

```json
{
  "event_id": "evt-001",
  "event_type": "browser.navigation.completed",
  "timestamp": "2026-12-28T10:00:00Z",
  "source_module": "RB-01",
  "payload": {
    "tab_id": "tab-001",
    "domain": "example.com"
  }
}
```

Event yang membawa informasi sensitif harus menggunakan payload minimal.

## 9.3 Event Bus Rules

- Event harus memiliki schema.
- Event harus memiliki source.
- Subscriber harus terdaftar.
- Subscriber tidak otomatis memperoleh akses ke seluruh data.
- Event tidak boleh menjadi mekanisme bypass permission.
- Event failure tidak boleh menghentikan core browser.

---

# 10. MODULE ARCHITECTURE

Setiap modul harus mengikuti pola berikut.

```text
Module
│
├── Module Manifest
├── Module Interface
├── Module Service
├── Module State
├── Module Events
├── Module Permissions
├── Module Configuration
├── Module Storage
├── Module Tests
└── Module Documentation
```

## 10.1 Module Contract

Setiap modul wajib mendefinisikan:

- Module ID.
- Module version.
- Required services.
- Dependencies.
- Required permissions.
- Events published.
- Events subscribed.
- Storage requirements.
- Resource limits.
- Startup behavior.
- Shutdown behavior.
- Error handling.

## 10.2 Module Lifecycle

```text
UNREGISTERED
     |
     v
REGISTERED
     |
     v
INITIALIZING
     |
     v
READY
     |
     v
RUNNING
     |
     v
STOPPING
     |
     v
STOPPED
```

Jika terjadi kegagalan:

```text
RUNNING
   |
   v
ERROR
   |
   v
RECOVERY ATTEMPT
   |
   +----> READY
   |
   +----> DISABLED
```

Modul kritis harus memiliki prosedur pemulihan yang berbeda dari modul opsional.

---

# 11. DATABASE ARCHITECTURE

## 11.1 Database Technology

Pilihan awal: SQLite.

Pertimbangan:

- Embedded database.
- Tidak membutuhkan database server.
- Cocok untuk aplikasi portable.
- Dapat berjalan offline.
- Mendukung transaksi.
- Mudah di-backup.

## 11.2 Database Domains

Database dibagi berdasarkan domain data.

```text
RPB Database
│
├── browser.db
│   ├── profiles
│   ├── bookmarks
│   ├── history
│   └── sessions
│
├── workspace.db
│   ├── workspaces
│   ├── notes
│   ├── tasks
│   └── reminders
│
├── security.db
│   ├── scan_history
│   ├── findings
│   ├── assessment_projects
│   └── audit_logs
│
├── intelligence.db
│   ├── conversations
│   ├── research_sources
│   ├── knowledge_items
│   └── embeddings_metadata
│
└── system.db
    ├── settings
    ├── module_registry
    ├── permissions
    └── migrations
```

Pembagian file database ini merupakan rancangan awal. Pemisahan fisik dan kebijakan transaksi harus diputuskan setelah evaluasi kebutuhan konsistensi, backup, dan isolasi.

## 11.3 Database Rules

- Gunakan migration.
- Terapkan schema versioning.
- Gunakan transaction.
- Gunakan parameterized queries.
- Hindari penyimpanan secrets dalam plaintext.
- Sediakan integrity checks.
- Sediakan backup dan restore.
- Batasi ukuran cache.
- Pisahkan data private session.

---

# 12. STORAGE ARCHITECTURE

Aplikasi harus menggunakan struktur folder portable.

Contoh:

```text
RustPortableBrowser/
│
├── RustPortableBrowser.exe
│
├── runtime/
│   ├── webview2/
│   └── dependencies/
│
├── app/
│   ├── frontend/
│   └── resources/
│
├── data/
│   ├── browser/
│   ├── profiles/
│   ├── database/
│   ├── cache/
│   ├── downloads/
│   ├── documents/
│   ├── ai/
│   ├── security/
│   └── logs/
│
├── backup/
│
├── config/
│
└── plugins/
```

## 12.1 Storage Modes

Dua mode penyimpanan perlu disediakan:

**Portable Mode**
- Data berada di direktori aplikasi.
- Cocok untuk USB dan perpindahan perangkat.
- Membutuhkan perlindungan tambahan untuk perangkat penyimpanan yang dapat dilepas.

**Local Mode**
- Data berada pada direktori lokal pengguna.
- Cocok untuk penggunaan sehari-hari.
- Lebih mudah diintegrasikan dengan backup lokal.

Pemilihan mode harus eksplisit dan tidak boleh menyebabkan data pengguna berpindah tanpa pemberitahuan.

## 12.2 Path Management

- Gunakan relative path bila sesuai.
- Jangan mengasumsikan drive selalu `C:`.
- Deteksi media penyimpanan yang dapat dilepas.
- Tangani path panjang Windows.
- Tangani akses ditolak.
- Tangani ruang penyimpanan habis.

---

# 13. NETWORK ARCHITECTURE

## 13.1 Network Service

Network Service menjadi pusat pengelolaan komunikasi jaringan aplikasi.

Tanggung jawab:

- HTTP requests.
- API requests.
- Proxy configuration.
- DNS-related diagnostics.
- Network status.
- Timeout management.
- TLS validation.
- Retry policy.

Teknologi awal:

- Reqwest.
- Tokio.
- Rustls atau integrasi validasi sertifikat platform yang sesuai.

## 13.2 Network Traffic Categories

Trafik harus dikategorikan:

1. Website browsing.
2. Browser downloads.
3. AI provider requests.
4. Threat intelligence requests.
5. Weather and map requests.
6. Software update requests.
7. Security assessment traffic.

Kebijakan routing harus ditetapkan berdasarkan kategori dan profile.

## 13.3 VPN Architecture

```text
Private Browser Session
        |
        v
Profile Isolation
        |
        v
Network Policy Enforcement
        |
        v
Encrypted Gateway
        |
        v
Remote Exit Gateway
        |
        v
Internet
```

Jika tunnel gagal:

```text
Tunnel Failure
      |
      v
Traffic Block
      |
      v
Private Session Protected
      |
      v
Reconnect or Close Session
```

Arsitektur ini hanya dapat dianggap valid apabila seluruh jalur trafik yang relevan telah diverifikasi.

WebView2 mungkin memiliki batasan dalam pengendalian jaringan per profile. Karena itu, desain tunnel tidak boleh dianggap selesai hanya dengan memasukkan alamat proxy ke konfigurasi browser.

## 13.4 Network Isolation Feasibility

Wajib dilakukan proof of concept untuk:

- HTTP/HTTPS.
- DNS.
- QUIC.
- UDP.
- WebRTC.
- WebSocket.
- IPv6.
- Downloads.
- Service workers.
- Background requests.
- WebView2 browser processes.

Jika tidak dapat dibuktikan bahwa trafik private session tidak bocor ke koneksi langsung, fitur harus ditahan atau desain jaringan diubah.

---

# 14. AI ARCHITECTURE

## 14.1 AI Provider Layer

AI harus menggunakan provider abstraction.

```text
AI Interface
│
├── Local AI Adapter
│   └── Ollama
│
├── External API Adapter
│
├── Future Provider Adapter
│
└── Model Router
```

## 14.2 AI Model Router

Tanggung jawab:

- Model selection.
- Provider availability.
- Task routing.
- Context limits.
- Timeout.
- Retry.
- Cost visibility.
- Privacy classification.

## 14.3 AI Task Categories

| Task | Routing |
|---|---|
| Simple summarization | Local or external |
| Long document analysis | Capable model |
| Translation | Local or external |
| Code assistance | Selected coding model |
| Research | External search + AI |
| Sensitive document analysis | Local preferred |
| Agent planning | Selected reasoning model |

## 14.4 AI Security Boundary

- Website content dianggap tidak tepercaya.
- Prompt injection harus diantisipasi.
- Model tidak memiliki akses langsung ke semua filesystem.
- Tool execution melalui permission service.
- Sensitive data tidak dikirim ke API tanpa izin.
- AI output harus divalidasi sebelum dijalankan sebagai command.
- Agent harus memiliki batas tindakan.

---

# 15. AI AGENT ARCHITECTURE

AI Agent tidak boleh mengendalikan aplikasi secara langsung tanpa kontrol.

```text
User Request
     |
     v
Agent Manager
     |
     v
Task Planner
     |
     v
Permission Service
     |
     v
Tool Registry
     |
     v
Tool Execution
     |
     v
Result Validation
     |
     v
User Notification
```

## 15.1 Tool Categories

- Browser navigation.
- Page extraction.
- Search.
- Download.
- Document analysis.
- Research.
- API request.
- Form assistance.
- Workflow execution.

## 15.2 Human Approval

Wajib meminta persetujuan untuk:

- Mengirim formulir.
- Melakukan pembelian.
- Mengirim email atau pesan.
- Menghapus file.
- Mengubah pengaturan keamanan.
- Mengubah konfigurasi jaringan.
- Menjalankan tindakan di luar scope.
- Mengakses data sensitif.

---

# 16. SECURITY ARCHITECTURE

## 16.1 Security Boundaries

Batas kepercayaan utama:

1. User Interface.
2. Application Backend.
3. Browser Engine.
4. Website Content.
5. Plugin Runtime.
6. AI Provider.
7. External Network.
8. Local Storage.

Setiap perpindahan data antar-boundary harus memiliki validasi.

## 16.2 Privileged Operations

Operasi privileged hanya dapat dijalankan oleh backend yang berwenang.

Contoh:

- Membaca file lokal.
- Menulis file.
- Mengakses password vault.
- Mengubah network routing.
- Menjalankan assessment.
- Mengelola plugin.
- Mengakses backup.

## 16.3 Threat Model

| Threat | Mitigation |
|---|---|
| Malicious website | WebView isolation and permission control |
| Prompt injection | Untrusted content handling |
| Malicious plugin | Sandboxing and permissions |
| IPC abuse | Validation and authorization |
| Data theft | Encryption and access control |
| DNS leakage | Routing verification |
| VPN failure | Fail-closed |
| Malicious update | Signature verification |
| Database corruption | Integrity checking and backup |
| Dependency compromise | Dependency auditing |

## 16.4 Security Logging

Security logs harus mencatat:

- Event type.
- Timestamp.
- Source module.
- Result.
- Severity.
- Relevant resource identifier.

Jangan mencatat:

- Password.
- API key.
- Authentication token.
- Full private URL dengan token atau query sensitif.
- Private content tanpa alasan dan izin yang sah.

---

# 17. PLUGIN ARCHITECTURE

Plugin harus diperlakukan sebagai komponen tidak tepercaya.

## 17.1 Plugin Model

```text
Plugin Manager
     |
     v
Plugin Registry
     |
     v
Manifest Validation
     |
     v
Permission Review
     |
     v
Isolated Runtime
     |
     v
Approved API Access
```

## 17.2 Plugin Manifest

Contoh konseptual:

```json
{
  "id": "example.plugin",
  "name": "Example Plugin",
  "version": "1.0.0",
  "api_version": "1",
  "permissions": [
    "browser.read_current_tab"
  ],
  "entrypoint": "plugin.wasm"
}
```

## 17.3 Plugin Runtime

WASM dapat dievaluasi sebagai pendekatan awal untuk plugin yang membutuhkan isolasi.

Namun, sandboxing tetap memerlukan:

- Capability-based API.
- Memory limits.
- Execution limits.
- Filesystem restrictions.
- Network restrictions.
- Permission enforcement.

Plugin tidak boleh memodifikasi Security Policy Service atau mengakses secret store secara langsung.

---

# 18. ASYNC TASK ARCHITECTURE

Tokio menjadi kandidat async runtime.

Background tasks mencakup:

- AI inference requests.
- Website scanning.
- Download management.
- Database operations.
- Indexing.
- Backup.
- Weather updates.
- Network diagnostics.
- Scheduled automation.

## 18.1 Task Manager

Setiap task harus memiliki:

- Task ID.
- Owner module.
- Priority.
- Execution state.
- Timeout.
- Cancellation token.
- Resource limit.
- Result status.

## 18.2 Task Priority

| Priority | Contoh |
|---|---|
| Critical | Browser security enforcement |
| High | User navigation |
| Normal | Downloads |
| Low | Indexing |
| Background | Cache maintenance |

Security enforcement tidak boleh tertunda hanya karena background task memenuhi resource.

---

# 19. LOGGING & OBSERVABILITY

Teknologi awal: `tracing`.

## 19.1 Log Categories

- Application logs.
- Browser logs.
- Security logs.
- Network logs.
- AI logs.
- Plugin logs.
- Error logs.
- Performance logs.

## 19.2 Monitoring

Aplikasi perlu memonitor:

- CPU usage.
- Memory usage.
- Database size.
- Cache size.
- Active tabs.
- Active tasks.
- Worker status.
- Network status.
- Module health.

## 19.3 User Control

Pengguna dapat:

- Melihat log.
- Menghapus log.
- Mengekspor diagnostic report.
- Menonaktifkan diagnostic collection opsional.
- Menentukan retensi log.

---

# 20. CONFIGURATION ARCHITECTURE

Konfigurasi harus dipisahkan dari data operasional.

Contoh:

```text
config/
│
├── app.toml
├── browser.toml
├── privacy.toml
├── network.toml
├── ai.toml
├── modules.toml
└── plugins.toml
```

## 20.1 Configuration Rules

- Schema validation.
- Versioned configuration.
- Default fallback.
- Invalid configuration recovery.
- Secure secrets storage.
- Configuration backup.

API keys tidak boleh disimpan dalam file konfigurasi biasa tanpa perlindungan.

---

# 21. WINDOWS PLATFORM INTEGRATION

Target sistem operasi:

- Windows 10 x64.
- Windows 11 x64.

Integrasi:

- Window management.
- Filesystem.
- Clipboard.
- Notifications.
- File associations.
- Startup behavior.
- System certificate integration.
- WebView2 runtime.
- Power management.

## 21.1 No-Admin Principle

Aplikasi harus mengutamakan:

- User-level installation-free execution.
- User-level configuration.
- Portable data directories.
- Tidak mengubah registry secara tidak perlu.
- Tidak menginstal service Windows.
- Tidak membutuhkan driver khusus.

Fitur yang ternyata membutuhkan administrator harus dinyatakan secara eksplisit dan tidak boleh menjadi dependensi browser inti.

---

# 22. PORTABLE DISTRIBUTION ARCHITECTURE

## 22.1 Distribution Model

Target distribusi:

`RustPortableBrowser-Windows-x64.zip`

Isi:

- Main executable.
- Frontend resources.
- Runtime dependencies.
- Configuration templates.
- Documentation.
- License notices.
- Optional WebView2 Fixed Version Runtime.

## 22.2 Runtime Strategy

Dua pilihan perlu dievaluasi:

**Evergreen WebView2**
- Menggunakan runtime yang dikelola secara terpisah.
- Ukuran distribusi lebih kecil.
- Membutuhkan runtime yang kompatibel tersedia pada perangkat.

**Fixed Version WebView2**
- Runtime disertakan dalam paket.
- Kontrol versi lebih besar.
- Ukuran paket meningkat.
- Pembaruan keamanan harus dikelola oleh proyek.

Kedua pilihan memiliki konsekuensi terhadap portability, ukuran, dan pemeliharaan.

## 22.3 Portability Acceptance

- Aplikasi dapat dijalankan dari folder portable.
- Data tidak hilang saat folder dipindahkan.
- Path tidak bergantung pada drive tertentu.
- Aplikasi tidak membutuhkan installer konvensional.
- Tidak memerlukan administrator untuk fungsi inti.
- Runtime dependency diperiksa saat startup.
- Kegagalan runtime memberikan instruksi yang jelas.

---

# 23. RESOURCE MANAGEMENT

Target hardware referensi proyek:

- Intel Core i5-12400.
- RAM 16 GB.
- NVIDIA RTX 3050.
- Storage 500 GB.
- Windows 11.

Target ini digunakan sebagai baseline pengujian, bukan jaminan bahwa seluruh model AI atau fitur berat dapat dijalankan bersamaan.

## 23.1 Resource Strategy

- Lazy module initialization.
- On-demand AI loading.
- Tab suspension.
- Background task limits.
- Cache quotas.
- Database maintenance.
- Worker shutdown.
- GPU utilization monitoring.

## 23.2 Resource Acceptance

Setiap modul harus diuji:

- Idle resource consumption.
- Active resource consumption.
- Peak memory.
- CPU load.
- Startup time.
- Shutdown time.
- Long-running stability.

Angka target kuantitatif akan ditetapkan setelah prototype baseline tersedia.

---

# 24. ERROR HANDLING & RECOVERY

Setiap service harus memiliki standar error handling.

Kategori:

- Configuration error.
- Database error.
- Browser engine error.
- Network error.
- AI provider error.
- Permission error.
- Plugin error.
- Storage error.
- Runtime dependency error.

Recovery harus mempertimbangkan keamanan.

Contoh: apabila gateway private session terputus, recovery tidak boleh mengalihkan trafik ke koneksi langsung.

---

# 25. TESTING ARCHITECTURE

Pengujian harus dilakukan pada beberapa tingkat.

| Level | Fokus |
|---|---|
| Unit Testing | Fungsi individual |
| Integration Testing | Antar-service |
| IPC Testing | Komunikasi frontend/backend |
| Browser Testing | WebView2 behavior |
| Security Testing | Privilege dan isolation |
| Network Testing | Routing dan leak protection |
| Storage Testing | Database dan file integrity |
| Performance Testing | Resource consumption |
| Portability Testing | ZIP execution |
| Recovery Testing | Crash dan failure |

## 25.1 Mandatory Proof of Concept

Sebelum menetapkan arsitektur final, buat prototype untuk:

1. Tao + Wry + WebView2.
2. Multi-tab dan lifecycle WebView.
3. Profile isolation.
4. Portable runtime.
5. Frontend/backend IPC.
6. Network routing per profile.
7. Private session fail-closed.
8. WebView2 process behavior.
9. Local SQLite storage.
10. Plugin sandbox prototype.

Hasil setiap prototype harus dicatat sebagai keputusan teknis.

---

# 26. PROPOSED SOURCE CODE STRUCTURE

Struktur repository awal (menggunakan **Cargo Workspace** untuk menegakkan batas antar-modul pada level compiler):

```text
rust-portable-browser/
│
├── README.md
├── Cargo.toml                  # Workspace root
├── Cargo.lock
│
├── docs/
│   ├── 00-PROJECT-CHARTER.md
│   ├── 01-MASTERPLAN.md
│   ├── 02-MASTER-FEATURE-CATALOGUE.md
│   ├── 03-SYSTEM-ARCHITECTURE.md
│   ├── ...
│   └── decisions/
│
├── crates/
│   ├── rpb-core/               # Domain types, Event Bus, Config, Permission traits
│   ├── rpb-storage/            # SQLite (rusqlite), migrasi, Argon2id/AEAD vault, backup
│   ├── rpb-engine/             # BrowserEngine trait & WebView2 adapter
│   ├── rpb-security/           # Policy engine, Passive/Active scanner, Network/VPN guard
│   ├── rpb-ai/                 # AI Provider trait, Model Router, Context & Agent runtime
│   ├── rpb-plugins/            # Wasmtime sandbox & capability host API
│   └── rpb-app/                # Binary utama (Tao + Wry + IPC + orkestrasi)
│
├── frontend/
│   ├── package.json
│   ├── src/
│   │   ├── app/
│   │   ├── components/
│   │   ├── browser/
│   │   ├── dashboard/
│   │   ├── modules/
│   │   ├── services/
│   │   ├── stores/
│   │   └── styles/
│   └── public/
│
├── resources/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── security/
│   ├── browser/
│   └── portability/
│
├── scripts/
│
└── packaging/
```

Penempatan detail API internal tiap crate akan divalidasi lebih lanjut setelah PoC-01 s.d. PoC-06 selesai.

---

# 27. ARCHITECTURE DECISION RECORDS

Setiap keputusan penting harus dicatat.

Format:

| Field | Description |
|---|---|
| ADR ID | Unique identifier |
| Title | Decision title |
| Status | Proposed / Accepted / Rejected / Superseded |
| Context | Background |
| Decision | Chosen approach |
| Alternatives | Other options |
| Consequences | Implications |
| Validation | Evidence and test results |

Keputusan awal yang memerlukan ADR (status aktual di `docs/decisions/`):

- ADR-001: Desktop Shell. *(Accepted — `ADR-001-desktop-shell.md`)*
- ADR-002: Browser Engine. *(Accepted — `ADR-002-browser-engine.md`)*
- ADR-003: Frontend Framework. *(Accepted — `ADR-003-frontend-stack.md`)*
- ADR-004: Database Strategy. *(Accepted — `ADR-004-database-and-portable-vault.md`)*
- ADR-005: IPC Architecture. *(Accepted — `ADR-005-ipc-architecture.md`)*
- ADR-006: Process Isolation. *(Accepted — `ADR-006-process-isolation.md`)*
- ADR-007: VPN Routing Architecture. *(Planned — menunggu `PoC-07`)*
- ADR-008: Portable Runtime Strategy. *(Accepted — `ADR-008-portable-runtime-strategy.md`)*
- ADR-009: Plugin Runtime. *(Planned — menunggu `PoC-08`)*
- ADR-010: AI Provider Architecture. *(Accepted — `ADR-010-ai-provider-architecture.md`)*

---

# 28. ARCHITECTURE ACCEPTANCE CRITERIA

Arsitektur dinyatakan siap untuk tahap implementasi awal jika:

1. Batas tanggung jawab setiap layer jelas.
2. Core browser tidak bergantung pada AI.
3. Modul memiliki interface yang terdokumentasi.
4. IPC memiliki validasi dan permission enforcement.
5. Data inti memiliki desain penyimpanan.
6. Private session memiliki desain isolasi.
7. Browser-only VPN memiliki hasil feasibility test.
8. Plugin memiliki batas keamanan.
9. Portable runtime telah diuji.
10. Error handling dan recovery telah didefinisikan.
11. Struktur repository telah disetujui.
12. Keputusan teknis utama tercatat dalam ADR.

---

# 29. FINAL ARCHITECTURE STATEMENT

Rust Portable Browser menggunakan pendekatan Modular Layered Architecture dengan Rust sebagai fondasi backend dan Microsoft WebView2 sebagai kandidat browser engine awal.

Frontend bertugas sebagai presentation layer, sedangkan backend menjadi pusat pengelolaan kebijakan, layanan, data, dan orkestrasi.

Seluruh modul harus menggunakan kontrak yang jelas dan mengikuti prinsip least privilege.

Browser core harus tetap independen dari AI, VPN gateway, plugin, dan layanan eksternal lainnya.

Arsitektur ini merupakan baseline rancangan yang wajib divalidasi melalui proof of concept sebelum masuk ke implementasi skala penuh.

**Browse Intelligently. Work Independently. Stay Secure.**

---

**Document ID:** RPB-DOC-03  
**Version:** 1.0.0-draft  
**Status:** Proposed Architecture  
**Project:** Rust Portable Browser  
**Date:** 2026-12-28

