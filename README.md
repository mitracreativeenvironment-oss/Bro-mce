# Rust Portable Browser

### Personal Intelligent Browser & Digital Operations Platform

**A privacy-first, AI-powered, security-oriented, fully portable desktop browser built with Rust.**

---

## 1. Project Overview

Rust Portable Browser adalah proyek pengembangan browser desktop pribadi berbasis Rust yang dirancang sebagai alternatif browser konvensional seperti Google Chrome, Microsoft Edge, dan Mozilla Firefox.

Proyek ini tidak hanya bertujuan menyediakan fungsi browsing, tetapi juga membangun sebuah platform digital pribadi yang mengintegrasikan:

- Intelligent Web Browsing
- Artificial Intelligence
- Security & Vulnerability Assessment
- Privacy & Identity Management
- Browser-Only VPN
- Network Intelligence
- Developer & API Workbench
- Research & Information Intelligence
- Personal Knowledge Management
- Productivity & Workflow Automation
- Offline Digital Workspace

Browser ini dirancang sebagai aplikasi portable yang dapat dijalankan pada Windows tanpa proses instalasi konvensional.

### Product Identity

| Attribute | Definition |
|---|---|
| Project Name | Rust Portable Browser |
| Product Category | Personal Intelligent Browser |
| Product Architecture | Modular Browser Platform |
| Primary Language | Rust |
| Frontend | React + TypeScript |
| Initial Browser Engine | Microsoft WebView2 |
| Initial Platform | Windows 10/11 x64 |
| Distribution | Portable ZIP |
| Usage Model | Personal / Non-commercial |
| Operating Mode | Online & Offline |
| AI Architecture | Local AI + External AI APIs |
| Security Model | Privacy-first & Security-oriented |

---

## 2. Product Vision

Membangun browser pribadi yang lebih dari sekadar alat untuk membuka website.

Rust Portable Browser diarahkan menjadi pusat kendali aktivitas digital pengguna yang mampu memahami informasi, membantu pekerjaan, mengotomatisasi tugas, mengelola pengetahuan, serta menyediakan kemampuan perlindungan dan pengujian keamanan website.

### Three Core Identities

**1. Intelligent Browser**

Browser yang mampu memahami konteks website, membantu penelitian, menganalisis informasi, dan menjalankan aktivitas browsing berbasis AI.

**2. Security Research Browser**

Browser yang menyediakan perlindungan pengguna, pemeriksaan keamanan website, network diagnostics, serta vulnerability assessment terhadap target pengujian yang diizinkan.

**3. Personal Digital Workspace**

Lingkungan kerja digital pribadi untuk produktivitas, pengelolaan dokumen, penelitian, otomatisasi, dan manajemen informasi.

---

## 3. Core Principles

Seluruh pengembangan harus mengikuti prinsip berikut:

1. **Privacy First** — privasi pengguna menjadi prioritas arsitektur.
2. **Portable First** — aplikasi dirancang untuk dijalankan tanpa installer.
3. **Offline Capable** — fungsi lokal tetap tersedia tanpa koneksi internet.
4. **Rust First** — Rust menjadi bahasa utama backend dan core system.
5. **Modular Architecture** — setiap kemampuan dikembangkan sebagai modul terpisah.
6. **AI Ready** — mendukung model AI lokal dan eksternal.
7. **Security by Design** — keamanan dibangun sejak awal, bukan ditambahkan belakangan.
8. **User Controlled** — pengguna mengendalikan data, izin, profil, dan aktivitas otomatis.
9. **No Forced Cloud** — fungsi inti tidak bergantung pada akun atau layanan cloud.
10. **No Built-in Advertising** — tidak ada iklan bawaan.
11. **Minimal Telemetry** — tidak ada telemetri tersembunyi atau pengumpulan data yang tidak diperlukan.
12. **Extensible** — arsitektur memungkinkan penambahan modul dan integrasi baru.

---

## 4. Master Feature Catalogue

Pengembangan dibagi menjadi 20 modul utama.

| ID | Module | Description |
|---|---|---|
| RB-01 | Browser Core Engine | Mesin utama browsing, tab, navigation, profiles, dan sessions. |
| RB-02 | Smart Dashboard & Workspace | Dashboard modular, widgets, workspace, split view, command center. |
| RB-03 | AI Browser Intelligence | Context-aware AI, multi-tab intelligence, summarization, translation. |
| RB-04 | AI Agent & Automation | Browser agent, workflow recorder, task automation, scheduler. |
| RB-05 | Privacy & Identity Management | Profile isolation, cookie isolation, password vault, fingerprint protection. |
| RB-06 | Browser-Only VPN & Network Protection | Encrypted gateway, virtual location, DNS protection, fail-closed. |
| RB-07 | Website Security Scanner | HTTPS, TLS, reputation, phishing, tracker, certificate inspection. |
| RB-08 | Vulnerability Assessment & Testing | OWASP-based assessment, CVE intelligence, authorized active testing. |
| RB-09 | Network Intelligence | Network diagnostics, port assessment, DNS, latency, gateway monitoring. |
| RB-10 | Developer & API Workbench | Developer tools, API testing, debugging, local website testing. |
| RB-11 | Research & Information Intelligence | Deep research, fact-checking, source verification, citations. |
| RB-12 | Personal Knowledge Management | Knowledge graph, semantic search, archive, information management. |
| RB-13 | Download & File Intelligence | Download manager, file inspection, reputation, organization. |
| RB-14 | Location & Weather Intelligence | Location services, weather, maps, geographic intelligence. |
| RB-15 | Productivity & Personal Organizer | Notes, tasks, calendar, reminders, reading list. |
| RB-16 | Offline Workspace & Local Storage | SQLite, cache, offline pages, local-first data management. |
| RB-17 | Backup, Recovery & Data Portability | Backup, restore, migration, import/export. |
| RB-18 | Extension & Plugin Ecosystem | Plugin API, extension management, modular integrations. |
| RB-19 | Accessibility & Experience Management | Accessibility, gestures, keyboard, themes, customization. |
| RB-20 | Experimental Intelligence Features | Personal Internet Map, Digital Twin, Visual Agent, advanced intelligence. |

### Feature Development Policy

Every feature must have:

- Unique Feature ID.
- Functional specification.
- Technical dependencies.
- Priority classification.
- Offline capability classification.
- Security impact assessment.
- Resource consumption assessment.
- UI/UX specification.
- API/interface specification.
- Test specification.
- Acceptance criteria.
- Implementation stage.
- Development status.

No feature is considered complete solely because its UI has been implemented.

---

## 5. System Architecture

The application follows a modular architecture.

```text
RUST PORTABLE BROWSER
│
├── Desktop Application
│   ├── Window Management
│   ├── Tab Management
│   ├── Navigation
│   ├── Browser Profiles
│   └── Smart Dashboard
│
├── Browser Platform Core
│   ├── Configuration Manager
│   ├── Event Bus
│   ├── Permission Manager
│   ├── Security Policy
│   ├── Storage Manager
│   └── IPC Layer
│
├── Functional Modules
│   ├── Browser Core
│   ├── AI & Agent Runtime
│   ├── Security Testing Engine
│   ├── Privacy & VPN Engine
│   ├── Developer Workbench
│   ├── Research Engine
│   ├── Productivity Engine
│   ├── Network Intelligence
│   ├── Offline Data Engine
│   └── Plugin Runtime
│
├── Engine Adapter
│   └── Microsoft WebView2
│       └── Future Engine Evaluation
│
└── Windows Operating System
```

### Architectural Requirements

- Core browser must remain independent of optional AI services.
- Modules must communicate through defined interfaces.
- Security-sensitive modules must be isolated from the UI process where feasible.
- Local data must be stored in a controlled application directory.
- Plugin execution must use explicit permissions and isolation.
- Browser engine integration must use an abstraction layer.
- Optional modules must not compromise browser stability when unavailable.

---

## 6. Technology Stack

| Layer | Technology |
|---|---|
| Core Language | Rust |
| Desktop Windowing | Tao |
| WebView Integration | Wry |
| Initial Web Engine | Microsoft WebView2 |
| Frontend | React |
| Frontend Language | TypeScript |
| UI Components | shadcn/ui |
| Async Runtime | Tokio |
| Database | SQLite |
| Serialization | Serde |
| Configuration | TOML / JSON |
| HTTP Client | Reqwest |
| TLS | Rustls / Platform Certificate Validation |
| Logging | tracing |
| Local AI Integration | Ollama |
| External AI Integration | Model API Adapters |

Technology choices are subject to feasibility testing, compatibility validation, performance benchmarks, licensing review, and security assessment.

---

## 7. Security Testing Policy

Security Testing is a core capability of Rust Portable Browser.

### Target Scope

Public websites may be inspected using passive and non-invasive methods.

Active and deep vulnerability testing must be limited to:

- Websites owned by the user.
- Websites for which explicit testing authorization exists.
- Local development environments.
- Controlled security laboratories.

### Testing Levels

**Level 1 — Passive Scan**

- HTTPS/TLS inspection.
- Certificate validation.
- Security headers.
- DNS configuration.
- Domain reputation.
- Technology identification.
- Known vulnerability correlation.
- Tracker inspection.

**Level 2 — Active Assessment**

- Authorized port and service assessment.
- Endpoint configuration checks.
- Controlled security configuration testing.
- API assessment.
- Non-destructive application checks.

**Level 3 — Deep Authorized Assessment**

- OWASP-based application testing.
- Authentication and access-control assessment.
- Input-validation testing.
- API security assessment.
- Evidence collection.
- Remediation verification.

### Security Rules

- No hidden active scanning.
- No unauthorized exploitation.
- No destructive testing.
- No unrestricted aggressive scanning.
- No transmission of sensitive browsing information without consent.
- Every assessment must record its scope and execution conditions.
- Findings must include evidence, confidence, severity, and recommendations.
- Unknown status must never be represented as guaranteed safe.

---

## 8. Privacy & VPN Architecture

Private Browsing must operate independently from normal browsing.

### Requirements

- Isolated private session.
- Separate browser storage.
- Encrypted browser-only gateway.
- Virtual country/region selection.
- DNS leak protection.
- WebRTC leak assessment.
- Network bypass protection.
- Kill switch.
- Automatic session cleanup.

### Fail-Closed Policy

If the private gateway fails or disconnects, private-session traffic must be blocked until the connection is restored or the session is closed.

The implementation must verify that all relevant WebView2 traffic paths follow the intended gateway policy. Browser-only VPN must not be represented as system-wide VPN protection.

---

## 9. AI Architecture

AI capabilities must support multiple providers and execution modes.

### AI Execution Modes

1. Local AI.
2. External API AI.
3. Hybrid AI.
4. Task-based model routing.

### AI Capabilities

- Context-aware page understanding.
- Multi-tab analysis.
- Document summarization.
- Translation.
- Deep research.
- Source verification.
- Personal knowledge retrieval.
- Browser agent.
- Visual browser automation.
- Workflow generation.
- Agent and skill management.

### AI Security Requirements

- Explicit consent before transmitting private page content.
- Clear separation between trusted instructions and untrusted website content.
- No autonomous sensitive transactions.
- User approval for consequential actions.
- Local control over AI memory.
- API usage and cost monitoring.

---

## 10. Offline & Portable Architecture

The browser must be usable without mandatory cloud services.

### Portable Distribution

Target package:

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
│   ├── database/                # system.db, browser.db, security.db, workspace.db, intelligence.db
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

Struktur di atas selaras dengan spesifikasi resmi di [docs/10-OFFLINE-PORTABLE-DISTRIBUTION.md](docs/10-OFFLINE-PORTABLE-DISTRIBUTION.md) dan skrip build [packaging/build-portable-zip.ps1](packaging/build-portable-zip.ps1).

### Offline Requirements

- Local bookmarks and history.
- Local notes and tasks.
- Local database.
- Cached website content.
- Offline document access.
- Local AI where supported.
- Backup and restore.
- Clear indication of unavailable online services.

### Portability Requirements

- No mandatory installer.
- Application data stored in the portable directory.
- No mandatory administrator privileges where technically feasible.
- No dependence on a user account.
- Runtime and security updates must be manageable.
- USB portability must be tested.

---

## 11. Development Roadmap

| Stage | Name | Main Scope |
|---|---|---|
| 1 | Foundation & Portable Browser | RB-01, RB-02 foundation, RB-16, RB-17 |
| 2 | Privacy & Security Foundation | RB-05, RB-06, RB-07 |
| 3 | Security Testing Platform | RB-08, RB-09 |
| 4 | Developer & Research Workspace | RB-10, RB-11, RB-12 |
| 5 | AI Intelligence & Automation | RB-03, RB-04 |
| 6 | Productivity & Personal Workspace | RB-13, RB-14, RB-15, RB-19 |
| 7 | Ecosystem & Extensibility | RB-18 and integration |
| 8 | Experimental Intelligence | RB-20 and advanced optimization |

Roadmap stages may be refined after architecture validation and prototype testing.

---

## 12. Quality Assurance

All development must follow a structured testing process.

### Testing Categories

- Unit Testing.
- Integration Testing.
- End-to-End Testing.
- Browser Compatibility Testing.
- Security Testing.
- Privacy Testing.
- Performance Testing.
- Memory and CPU Profiling.
- Offline Testing.
- Portability Testing.
- Backup and Recovery Testing.
- Failure and Recovery Testing.

### Acceptance Principles

A module may be marked Released only after:

1. Functional requirements are satisfied.
2. Automated tests pass.
3. Security requirements are verified.
4. Performance impact is measured.
5. Offline behavior is documented.
6. Error handling is validated.
7. User documentation is available.

---

## 13. Project Documentation

The official documentation structure:

```text
docs/
│
├── 00-PROJECT-CHARTER.md
├── 01-MASTERPLAN.md
├── 02-MASTER-FEATURE-CATALOGUE.md
├── 03-SYSTEM-ARCHITECTURE.md
├── 04-TECHNICAL-STACK-FEASIBILITY.md
├── 05-UI-UX-DESIGN-SPECIFICATION.md
├── 06-SECURITY-PRIVACY-ARCHITECTURE.md
├── 07-SECURITY-TESTING-ENGINE.md
├── 08-AI-AGENT-ARCHITECTURE.md
├── 09-DATABASE-DATA-MANAGEMENT.md
├── 10-OFFLINE-PORTABLE-DISTRIBUTION.md
├── 11-PLUGIN-EXTENSION-ARCHITECTURE.md
├── 12-TESTING-QUALITY-ASSURANCE.md
├── 13-DEVELOPMENT-ROADMAP.md
├── 14-DEPLOYMENT-MAINTENANCE-UPDATES.md
│
├── architecture/
├── specifications/
├── security/
├── testing/
├── ui-ux/
└── decisions/
```

README.md is the central project entry point. Detailed requirements must be maintained in their corresponding documentation files.

---

## 14. Development Environment

Initial target development environment:

- Windows 11 x64.
- Rust toolchain.
- Node.js and npm.
- Git.
- Visual Studio Build Tools / required Windows SDK.
- WebView2 SDK and runtime.
- Antigravity IDE.
- SQLite development tools.

Actual development environment and dependency versions must be recorded in the technical stack document.

---

## 15. Project Governance

### Development Rules

- No coding before the relevant architecture and specification are approved.
- Every module must have an explicit scope.
- Every change must be documented.
- Avoid duplicated functionality between modules.
- Preserve backward compatibility where feasible.
- Security-sensitive decisions require explicit review.
- Experimental features must not destabilize core browsing.
- Technical assumptions must be validated before implementation.

### Versioning

Proposed version format:

`MAJOR.MINOR.PATCH`

Example:

`0.1.0` — initial development milestone.

`1.0.0` — first stable release.

---

## 16. Project Success Criteria

Rust Portable Browser is considered successful when it can:

1. Run as a portable Windows application.
2. Browse modern websites reliably.
3. Manage multiple tabs, profiles, and sessions.
4. Operate essential local functions offline.
5. Protect private browsing sessions.
6. Perform automatic website security checks.
7. Perform authorized vulnerability assessments.
8. Provide AI-assisted browsing and research.
9. Automate repetitive browser workflows.
10. Provide developer and API testing tools.
11. Manage personal information locally.
12. Support reliable backup and recovery.
13. Maintain acceptable CPU, RAM, and storage consumption.
14. Receive security updates without sacrificing portability.

---

## 17. Current Project Status

| Area | Status |
|---|---|
| Product Vision | Defined |
| Core Product Identity | Defined |
| Feature Catalogue | Baseline established ([docs/02](docs/02-MASTER-FEATURE-CATALOGUE.md)) |
| Target Platform | Defined (Windows 10/11 x64) |
| Portable Distribution | Implemented (`standard` ZIP via [build-portable-zip.ps1](packaging/build-portable-zip.ps1); `offline` Fixed Version pending) |
| Technical Stack | Accepted ([ADR-001](docs/decisions/ADR-001-desktop-shell.md)–[ADR-005](docs/decisions/ADR-005-ipc-architecture.md), [ADR-008](docs/decisions/ADR-008-portable-runtime-strategy.md)) |
| Modular Architecture | Implemented (7-crate Cargo Workspace + `frontend/`) |
| Security Testing Scope | Defined & `ScopeGuard` / `PassiveScanner` foundations implemented (`rpb-security`) |
| VPN Architecture | State machine fail-closed ready (`rpb-security::vpn`); live tunnel `PoC-07` pending |
| AI Architecture | `ModelRouter`, consent & approval gates ready (`rpb-ai`); UI panel & runtime pending |
| Detailed Technical Specifications | Finalized (`docs/05`–`14` `FINAL`; `docs/00`–`04` `1.0.0-draft` baseline) |
| UI/UX Design | Finalized ([docs/05](docs/05-UI-UX-DESIGN-SPECIFICATION.md)); Stage 1 shell implemented |
| Implementation | Stage 0 & Stage 1 implemented (`v0.1.0`); Stage 2/3/5/7 foundations ready (details in [tasks.md](tasks.md)) |

---

## 18. Final Project Direction

Rust Portable Browser is intended to become a comprehensive personal browser platform combining intelligent browsing, privacy, security research, AI automation, and digital productivity.

The project prioritizes user control, portability, modularity, offline functionality, and security.

It is not intended to be a simple visual replacement for Chrome. It is intended to be an extensible personal digital environment built around a browser.

**Project Motto:**

> Browse Intelligently. Work Independently. Stay Secure.

---

*Document: MASTER README*  
*Project: Rust Portable Browser :::: Bro-mce*  
*Status: Active Development (v0.1.0 — Stage 1 Complete, Foundations Ready)*  
*Version: 1.0.1*  
*Last Updated: 2026-12-30*

