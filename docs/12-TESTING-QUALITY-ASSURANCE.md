# 12 — TESTING & QUALITY ASSURANCE

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-12 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Hardware Baseline | Intel Core i5-12400, 16 GB RAM, RTX 3050 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan strategi pengujian, kategori verifikasi, *Proof of Concept (PoC) Gates*, metrik performa baseline, serta *Definition of Done (DoD)* untuk seluruh modul Rust Portable Browser.

---

# 2. STRATEGI PENGUJIAN BERLAPIS

| Level | Fokus Pengujian | Otomatisasi |
|---|---|---|
| Unit Testing | Logika murni Rust (`rpb-core`, parser, crypto, scope guard) & komponen React | `cargo test` / `vitest` |
| Integration Testing | Interaksi antar-service (Data Service + SQLite, IPC command validation, Event Bus) | `cargo test --test *` |
| Browser & E2E Testing | Siklus tab WebView2, navigasi, isolasi cookie/storage antar-profil | Harness integrasi Windows |
| Security Testing | Validasi IPC, *prompt injection*, plugin sandbox, vault crypto, scope allowlist | Skenario adversarial & `cargo audit` |
| Network & VPN Testing | DNS leak, WebRTC leak, IPv6 leak, QUIC bypass, dan verifikasi **Fail-Closed** | Uji trafik lokal/terkontrol |
| Portability Testing | Eksekusi dari folder ZIP baru, perpindahan drive USB, tanpa admin/installer | Uji mesin bersih Windows 10/11 |
| Performance & Endurance | Startup time, idle RAM, RAM per tab, CPU/GPU load, stabilitas jangka panjang | Profiling pada baseline hardware |

---

# 3. MANDATORY PROOF OF CONCEPT (PoC) GATES

Implementasi fitur terkait **dilarang** masuk tahap produksi sebelum PoC berikut lulus dan terdokumentasi dalam ADR:

| PoC ID | Area | Kriteria Lulus Minimum |
|---|---|---|
| PoC-01 | Desktop Shell (`Tao + Wry + WebView2`) | Window tampil, resize mulus, lifecycle tutup bersih |
| PoC-02 | Frontend & IPC | React ter-load, command tervalidasi, website tidak bisa memanggil IPC |
| PoC-03 | Multi-Tab & Overlay UI | Banyak tab berjalan, perpindahan fokus & z-order dropdown/modal aman |
| PoC-04 | Profile Isolation | Cookies & storage antar-profil terpisah, cleanup private session bersih |
| PoC-05 | Portable Runtime | Jalan dari folder portable tanpa admin dan tanpa path absolut |
| PoC-06 | SQLite & Vault Portabel | `rusqlite` WAL, migrasi, `integrity_check`, vault Argon2id buka di PC lain |
| PoC-07 | Browser-Only VPN & Fail-Closed | DNS/WebRTC/IPv6/QUIC teruji; trafik berhenti total saat tunnel putus |
| PoC-08 | WASM Plugin Sandbox | Batas memori/CPU bekerja, akses file & jaringan di luar izin ditolak |
| PoC-09 | AI Provider Abstraction | Local (Ollama) & External adapter terdaftar, API key tersensor di log |

---

# 4. PENGUKURAN PERFORMA BASELINE

Pengujian dilakukan pada perangkat referensi (`i5-12400`, `16 GB RAM`, `RTX 3050`, `SSD`, `Windows 11`). Setiap rilis milestone wajib mencatat:

- **Cold Startup Time:** Waktu dari eksekusi `.exe` hingga UI siap digunakan.
- **Idle Memory:** Konsumsi RAM dengan 1 tab kosong/dashboard.
- **Active Multi-Tab Memory:** Konsumsi RAM dengan 10 tab aktif + *Smart Tab Suspension* aktif.
- **AI / Scanner Impact:** Delta CPU/RAM saat Passive Scan atau Local AI berjalan.

---

# 5. DEFINITION OF DONE (DoD) MODUL

Sebuah modul atau fitur hanya boleh berstatus **Released** apabila:

1. Spesifikasi fungsional dan dependensi (`RPB-DOC-02`) terpenuhi.
2. Seluruh unit test dan integration test lulus tanpa assertion yang dilewati.
3. Tidak ada temuan keamanan berstatus *Critical* atau *High* yang terbuka.
4. Perilaku saat **Offline** dan error handling (`Loading`, `Empty`, `Error`, `Offline`) tervalidasi.
5. Konsumsi resource diukur dan tidak menyebabkan degradasi pada *Browser Core*.
6. Dokumentasi modul dan catatan perubahan diperbarui.

**STATUS: FINAL v1.0.0**

