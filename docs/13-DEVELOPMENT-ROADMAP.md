# 13 — DEVELOPMENT ROADMAP

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-13 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Parent Document | RPB-DOC-01 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menyusun tahapan pengembangan (*Stage 1* hingga *Stage 8*) beserta gerbang validasi (*Milestones M0–M11*) dan struktur **Cargo Workspace** yang direkomendasikan agar proyek berkembang secara bertahap tanpa mengorbankan stabilitas inti.

---

# 2. STRUKTUR CARGO WORKSPACE YANG DIREKOMENDASIKAN

Untuk menegakkan batas modul (`RPB-DOC-03`) sejak awal, repositori menggunakan **Cargo Workspace**:

```text
rust-portable-browser/
├── Cargo.toml                  # Workspace root
├── docs/                       # Dokumentasi & ADR
├── frontend/                   # React + TypeScript + shadcn/ui + Tailwind
├── crates/
│   ├── rpb-core/               # Domain types, Event Bus, Config, Permission traits
│   ├── rpb-storage/            # SQLite (rusqlite), migrasi, quota cache, backup (.rpbbackup)
│   ├── rpb-engine/             # BrowserEngine trait & WebView2 adapter
│   ├── rpb-security/           # Policy engine, Argon2id/XChaCha20 vault, Passive/Active scanner, Network/VPN guard
│   ├── rpb-ai/                 # AI Provider trait, Model Router, Context & Agent runtime
│   ├── rpb-plugins/            # Wasmtime sandbox & capability host API
│   └── rpb-app/                # Binary utama (Tao + Wry + IPC + orkestrasi)
├── tests/                      # Integration, security, portability tests
└── packaging/                  # Skrip build Portable ZIP
```

---

# 3. TAHAPAN PENGEMBANGAN (STAGES 1–8)

## Stage 0 — Foundation & PoC Validation (`M0 → M1`)
- **Fokus:** Melengkapi baseline dokumen, menyiapkan toolchain Windows, dan mengeksekusi **PoC-01 s.d. PoC-06** (`Tao/Wry/WebView2`, multi-tab, overlay z-order, SQLite WAL, vault portabel).
- **Output:** Keputusan arsitektur tercatat dalam `docs/decisions/` (`ADR-001` s.d. `ADR-005`, dan `ADR-008`).

## Stage 1 — Foundation & Portable Browser (`M2 → M3`) — **MVP Guardrail**
- **Modul:** `RB-01` (Core Engine), fondasi `RB-02` (Dashboard minimal & Quick Access), `RB-16` (SQLite & Offline), `RB-17` (Full Backup & Restore).
- **Aturan Ketat:** Belum menyertakan AI, VPN, Active Security Testing, maupun Plugin WASM.
- **Output:** Browser desktop portabel ZIP yang stabil untuk browsing harian, multi-tab, pemisahan profil dasar, bookmarks/history lokal, dan backup terenkripsi.

## Stage 2 — Privacy & Security Foundation (`M4`)
- **Modul:** `RB-05` (Privacy & Identity, Password Vault portabel), `RB-06` (Browser-Only VPN — hanya dirilis jika **PoC-07** lulus uji kebocoran & fail-closed), `RB-07` (Passive Website Security Scanner).

## Stage 3 — Security Testing Platform (`M5`)
- **Modul:** `RB-08` (Vulnerability Assessment terotorisasi dengan Scope Allowlist & Stop Control), `RB-09` (Network Intelligence & Leak Diagnostics).

## Stage 4 — Developer & Research Workspace (`M6`)
- **Modul:** `RB-10` (Developer & API Workbench), `RB-11` (Research Center & Citation), `RB-12` (Personal Knowledge Base & Indexing lokal).

## Stage 5 — AI Intelligence & Automation (`M7`)
- **Modul:** `RB-03` (AI Browser Intelligence: Ollama + External APIs), `RB-04` (AI Agent, Workflow Recorder, Human Approval Gate).

## Stage 6 — Productivity & Personal Workspace (`M8`)
- **Modul:** `RB-13` (Download & File Intelligence), `RB-14` (Location & Weather), `RB-15` (Notes, Tasks, Calendar, Reading List), `RB-19` (Themes, Shortcuts, Accessibility).

## Stage 7 — Ecosystem & Extensibility (`M9`)
- **Modul:** `RB-18` (Plugin API & Wasmtime Sandbox berdasarkan hasil **PoC-08**).

## Stage 8 — Experimental Intelligence & Release (`M10 → M11`)
- **Modul:** `RB-20` (Personal Internet Map, Digital Twin, Visual Agent — terisolasi penuh dari core) serta audit akhir menuju rilis stabil `1.0.0`.

---

# 4. PRINSIP PENGENDALIAN ROADMAP

- Jadwal waktu tidak dikunci secara arbitrer sebelum PoC teknis selesai.
- Setiap perpindahan Stage wajib melewati gerbang `RPB-DOC-12` (Testing & QA).
- Jika hasil PoC menunjukkan keterbatasan fatal (mis. isolasi trafik WebView2 untuk `RB-06`), ruang lingkup modul disesuaikan secara tertulis melalui ADR sebelum lanjut.

**STATUS: FINAL v1.0.0**

