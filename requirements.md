# Requirements Specification — Rust Portable Browser

Dokumen ini merangkum seluruh kebutuhan fungsional, non-fungsional, keamanan, portabilitas, dan kriteria penerimaan **Rust Portable Browser (`Bro-mce`)** sebagai pelengkap [README.md](README.md). Rincian lengkap per modul dan fitur dikelola di direktori [docs/](docs/).

---

## 1. Scope & Product Identity

- **Platform Target:** Windows 10 / Windows 11 x64 (`x86_64`).
- **Distribusi:** Portable ZIP (tanpa installer konvensional, tanpa hak administrator untuk fungsi inti).
- **Mode Operasi:** Online & Offline (*Local-first*), Normal Browsing, Private Browsing, Developer Mode, Security Research Mode, AI Workspace Mode.
- **Referensi Utama:** [00-PROJECT-CHARTER.md](docs/00-PROJECT-CHARTER.md), [01-MASTERPLAN.md](docs/01-MASTERPLAN.md), [02-MASTER-FEATURE-CATALOGUE.md](docs/02-MASTER-FEATURE-CATALOGUE.md).

---

## 2. Functional Requirements (FR)

### FR-01 — Browser Core & Workspace (Stage 1 MVP: `RB-01`, `RB-02`, `RB-16`, `RB-17`)
- **FR-01.1:** Mengelola window desktop, multi-tab browsing, navigasi (`back`, `forward`, `reload`, `stop`), omnibox, tab groups, tab pinning, restore closed tab, dan smart tab suspension (`RB-01`).
- **FR-01.2:** Menyediakan pemisahan *Browser Profiles* dan *Session Restoration* yang tersimpan lokal (`RB-01-011`, `RB-01-012`).
- **FR-01.3:** Menyediakan *Smart Dashboard*, *Quick Access*, *Workspace Manager*, dan *Universal Command Center* (`RB-02`).
- **FR-01.4:** Menyimpan bookmarks, history, konfigurasi, notes, dan tasks secara lokal di SQLite dengan dukungan mode offline (`RB-16`).
- **FR-01.5:** Menyediakan *Full Backup*, *Selective Backup*, validasi checksum, enkripsi backup, dan *Restore* dengan konfirmasi (`RB-17`).

### FR-02 — Privacy, Identity & Browser-Only VPN (Stage 2: `RB-05`, `RB-06`, `RB-07`)
- **FR-02.1:** Isolasi penuh cookies, local storage, cache, dan history antar-profil; *Private Session* wajib membersihkan seluruh data sementara saat ditutup (`RB-05`).
- **FR-02.2:** *Password Vault* terenkripsi portabel yang dapat dibawa antar-PC via USB (`RB-05-006`).
- **FR-02.3:** *Browser-Only VPN* untuk *Private Session* dengan kebijakan **Fail-Closed**: jika tunnel gagal atau terputus, seluruh trafik sesi privat wajib diblokir tanpa fallback ke koneksi langsung (`RB-06`).
- **FR-02.4:** *Website Security Scanner* pasif otomatis (HTTPS/TLS, sertifikat, security headers, reputasi domain, tracker, indikator phishing) yang membedakan status `Safe / No Known Threats`, `Suspicious`, `Dangerous`, dan `Unknown` (`RB-07`).

### FR-03 — Security Testing & Network Intelligence (Stage 3: `RB-08`, `RB-09`)
- **FR-03.1:** *Passive Scan* diizinkan secara default pada website publik secara non-invasif (`RB-07`, `RB-08`).
- **FR-03.2:** *Active Assessment* dan *Deep Authorized Assessment* **terkunci secara default** dan hanya berjalan jika target masuk **Scope Allowlist**, memiliki catatan otorisasi eksplisit/lab lokal, melewati *Preflight Validation*, dan tunduk pada *rate limit*, *timeout*, *audit log*, serta tombol *Stop* (`RB-08`, [07-SECURITY-TESTING-ENGINE.md](docs/07-SECURITY-TESTING-ENGINE.md)).
- **FR-03.3:** Diagnostik jaringan (latensi, jitter, packet loss, DNS diagnostics, leak detection) tanpa mengubah konfigurasi jaringan Windows secara global (`RB-09`).

### FR-04 — Developer, Research & Knowledge (Stage 4: `RB-10`, `RB-11`, `RB-12`)
- **FR-04.1:** *Developer & API Workbench* (DOM/CSS/Network/Storage Inspector, REST/GraphQL/WebSocket client, local website testing) (`RB-10`).
- **FR-04.2:** *Research Workspace* (multi-source search, verifikasi sumber, citation manager, arsip halaman offline) (`RB-11`).
- **FR-04.3:** *Personal Knowledge Management* (knowledge base lokal, indexing dokumen/website, semantic search lokal, knowledge graph) (`RB-12`).

### FR-05 — AI Intelligence & Automation (Stage 5: `RB-03`, `RB-04`)
- **FR-05.1:** *AI Model Router* yang mendukung **Local AI** (Ollama), **External API AI**, dan **Hybrid AI** dengan pemisahan tegas antara *Browser Core* dan layanan AI (`RB-03`, [08-AI-AGENT-ARCHITECTURE.md](docs/08-AI-AGENT-ARCHITECTURE.md)).
- **FR-05.2:** Persetujuan eksplisit pengguna sebelum mengirim konteks halaman/dokumen ke provider AI eksternal (`RB-03-013`).
- **FR-05.3:** *AI Agent & Workflow Automation* berbasis DOM/recorder dengan **Human Approval Gate** wajib untuk aksi berisiko tinggi (submit form, transaksi, hapus file, unggah dokumen, ubah izin/jaringan) (`RB-04-014`).

### FR-06 — Productivity, Extensibility & Experimental (Stage 6–8: `RB-13`–`RB-15`, `RB-18`–`RB-20`)
- **FR-06.1:** *Download & File Intelligence* (pause/resume, metadata, reputasi file, tanpa eksekusi otomatis) (`RB-13`).
- **FR-06.2:** *Location & Weather Intelligence* dengan pemisahan jelas antara lokasi OS, estimasi IP, dan lokasi virtual gateway (`RB-14`).
- **FR-06.3:** *Productivity Organizer* offline-first (Notes, Tasks, Calendar, Reminders, Reading List) (`RB-15`) dan kustomisasi UI/aksesibilitas (`RB-19`).
- **FR-06.4:** *Extension & Plugin Ecosystem* berbasis sandbox WASM dengan izin berbasis kapabilitas (`RB-18`, [11-PLUGIN-EXTENSION-ARCHITECTURE.md](docs/11-PLUGIN-EXTENSION-ARCHITECTURE.md)).
- **FR-06.5:** Fitur eksperimental (`RB-20`) terisolasi penuh dan tidak boleh menjadi prasyarat stabilitas *Browser Core*.

---

## 3. Non-Functional Requirements (NFR)

| Kategori | Persyaratan | Referensi |
|---|---|---|
| **Portability** | Berjalan dari folder ZIP / USB tanpa installer, tanpa hak Admin untuk fungsi inti, menggunakan path relatif (`portable.marker`) | [10-OFFLINE-PORTABLE-DISTRIBUTION.md](docs/10-OFFLINE-PORTABLE-DISTRIBUTION.md) |
| **Offline Capability** | Fungsi lokal (`RB-02`, `RB-05`, `RB-12`, `RB-13`, `RB-15`, `RB-16`, `RB-17`, `RB-19`) berjalan penuh tanpa internet; fitur online gagal secara *graceful* | [01-MASTERPLAN.md](docs/01-MASTERPLAN.md) |
| **Security & Privacy** | *Zero Trust* terhadap konten web/plugin/AI output, tanpa telemetri tersembunyi, tanpa *plaintext secrets*, *log redaction* wajib | [06-SECURITY-PRIVACY-ARCHITECTURE.md](docs/06-SECURITY-PRIVACY-ARCHITECTURE.md) |
| **Performance** | Terukur pada baseline hardware `Intel Core i5-12400 / 16 GB RAM / RTX 3050 / SSD`; *lazy module loading*, *on-demand AI*, *tab suspension* | [04-TECHNICAL-STACK-FEASIBILITY.md](docs/04-TECHNICAL-STACK-FEASIBILITY.md) |
| **UI/UX & A11y** | Navigasi keyboard penuh, *visible focus*, screen reader labels, DPI scaling, dan 4 state wajib per modul (`Loading`, `Empty`, `Error`, `Offline`) | [05-UI-UX-DESIGN-SPECIFICATION.md](docs/05-UI-UX-DESIGN-SPECIFICATION.md) |
| **Maintainability** | *Documentation-first*, *Cargo Workspace* modular, `Cargo.lock` & `package-lock.json` terkunci, audit `cargo audit` / `npm audit` | [14-DEPLOYMENT-MAINTENANCE-UPDATES.md](docs/14-DEPLOYMENT-MAINTENANCE-UPDATES.md) |

---

## 4. Verification & Acceptance Gates

Tidak ada fitur yang dianggap selesai hanya karena UI-nya telah dibuat. Setiap modul wajib melewati:

1. **Proof of Concept Gates (`PoC-01` s.d. `PoC-09`):** Validasi kelayakan teknis sebelum implementasi skala penuh (lihat [12-TESTING-QUALITY-ASSURANCE.md](docs/12-TESTING-QUALITY-ASSURANCE.md)).
2. **Definition of Done (DoD):** Spesifikasi terpenuhi, automated tests lulus (`cargo test`, `vitest`), tidak ada temuan keamanan *Critical/High* terbuka, perilaku offline & recovery tervalidasi, serta konsumsi resource terukur.

