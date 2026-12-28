# 08 — AI & AGENT ARCHITECTURE

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-08 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Modul terkait | RB-03, RB-04, RB-11, RB-12, RB-20 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan arsitektur kecerdasan buatan (AI), *Model Router*, *Context Manager*, dan sistem *AI Agent & Automation* pada Rust Portable Browser.

Tujuannya:

1. Menyediakan integrasi AI yang independen dari *Browser Core Engine* (`RB-01`).
2. Mendukung eksekusi **Local AI** (Ollama), **External API AI**, **Hybrid AI**, dan *task-based routing*.
3. Menegakkan batas keamanan terhadap *prompt injection* dan akses data sensitif.
4. Mengatur *AI Agent* dan *Workflow Automation* dengan prinsip *least privilege* dan *human-in-the-loop*.
5. Memastikan *graceful degradation* saat penyedia AI tidak tersedia atau offline.

---

# 2. POSISI MODUL DALAM SISTEM

| Modul | Peran |
|---|---|
| RB-03 AI Browser Intelligence | Asisten kontekstual, ringkasan, Q&A, terjemahan, analisis dokumen |
| RB-04 AI Agent & Automation | Browser agent, DOM interaction, workflow recorder/editor, scheduler |
| RB-11 Research & Information Intelligence | Deep research, verifikasi sumber, fact-checking |
| RB-12 Personal Knowledge Management | Indexing lokal, semantic search, knowledge retrieval |
| RB-05 Privacy & Identity Management | Isolasi profil dan persetujuan akses konteks |
| RB-16 Offline Workspace & Local Storage | Penyimpanan riwayat percakapan, template, dan indeks lokal |

**Prinsip Kemandirian:** Kegagalan atau ketiadaan modul AI tidak boleh memengaruhi stabilitas browsing inti (`RB-01`).

---

# 3. AI EXECUTION MODES

| Mode | Deskripsi | Ketersediaan Offline |
|---|---|---|
| Local AI | Inferensi melalui model lokal (mis. Ollama di `127.0.0.1:11434`) | Full (jika model tersedia lokal) |
| External API AI | Inferensi melalui adapter API eksternal (HTTPS + TLS tervalidasi) | Online-only |
| Hybrid AI | Tugas sensitif/ringan diarahkan ke lokal; tugas penalaran berat ke API | Partial |
| Task-Based Routing | Pemilihan model otomatis berdasarkan kategori tugas dan kebijakan privasi | Partial |

---

# 4. ARSITEKTUR KOMPONEN AI

```text
User / Browser UI (AI Panel / Command Center)
        │
        ▼
AI Context Manager (Consent & Redaction)
        │
        ▼
AI Model Router (Policy, Timeout, Cost, Privacy)
        │
        ├──► Local AI Adapter (Ollama / Local Runtime)
        │
        └──► External API Adapter (Reqwest + Rustls + Vault Key)
```

## 4.1 AI Provider Interface

Setiap penyedia AI wajib mengimplementasikan kontrak seragam di backend Rust:

- `list_models() -> Vec<ModelDescriptor>`
- `health_check() -> ProviderHealth`
- `complete(request: AiRequest, cancel: CancellationToken) -> Result<AiResponse, AiError>`
- `stream_complete(...)` untuk respons progresif ke UI.

## 4.2 AI Model Router

Tanggung jawab *Model Router*:

- Memilih provider berdasarkan preferensi pengguna, sensitivitas data, dan ketersediaan jaringan.
- Mengelola *context window limit* agar tidak melebihi batas token model.
- Menerapkan *timeout*, *retry* terkontrol, dan *circuit breaker* saat provider gagal.
- Mencatat penggunaan token dan estimasi biaya untuk API eksternal.
- Mengarahkan analisis dokumen sensitif ke model lokal sebagai preferensi default.

---

# 5. CONTEXT MANAGEMENT & PRIVACY CONSENT

## 5.1 Sumber Konteks

AI hanya dapat membaca konteks yang secara eksplisit diizinkan pengguna:

- Teks terseleksi pada halaman aktif.
- Konten tab aktif atau beberapa tab yang dipilih (*multi-tab*).
- Dokumen lokal atau halaman yang sedang dibuka.
- Catatan dan item *Knowledge Base* pada profil yang sama.

## 5.2 Aturan Persetujuan (*Explicit Consent*)

- Sebelum mengirim konten halaman atau dokumen ke **External API**, UI wajib menampilkan ringkasan konteks yang akan dikirim (domain/judul, ukuran teks, dan tujuan provider).
- Konten dari **Private Session** tidak boleh dikirim ke layanan AI eksternal secara otomatis atau disimpan ke riwayat AI permanen tanpa persetujuan eksplisit.
- Kredensial, cookie, token sesi, dan isi *Credential Vault* dilarang keras dimasukkan ke dalam *AI Context*.

---

# 6. AI SECURITY & PROMPT INJECTION DEFENSE

Website, PDF, hasil pencarian, dan dokumen eksternal adalah **data tidak tepercaya (*untrusted data*)**.

## 6.1 Pemisahan Instruksi dan Data

- Sistem wajib memisahkan *system instructions* dan *user prompt* dari *untrusted page content* menggunakan batas struktur yang tegas.
- Konten halaman tidak boleh diperlakukan sebagai perintah untuk mengubah konfigurasi browser, memanggil *privileged IPC*, atau mengeksekusi aksi agent.

## 6.2 Validasi Output AI

- Output model yang berbentuk rencana aksi (*tool call*) wajib divalidasi oleh **Permission Service** sebelum dijalankan.
- Jika output mengandung URL tujuan baru atau aksi di luar domain/profil yang diizinkan, sistem wajib menolak atau meminta konfirmasi ulang.

---

# 7. AI AGENT & AUTOMATION ARCHITECTURE (`RB-04`)

```text
User Goal
   │
   ▼
Agent Manager & Task Planner
   │
   ▼
Permission Service & Scope Check
   │
   ├──► Low-Risk Tool (Read DOM / Extract / Summarize) ──► Execute
   │
   └──► High-Risk Action (Submit / Delete / Upload / Auth) ──► Human Approval Gate
                                                                    │
                                                             [Approved / Denied]
```

## 7.1 Kemampuan Agent

- **DOM-based Interaction (`RB-04-003`):** Navigasi, klik elemen, pengisian formulir berbantuan (*form assistance*), ekstraksi terstruktur.
- **Workflow Recorder & Editor (`RB-04-005`, `RB-04-006`):** Merekam langkah pengguna menjadi workflow deterministik yang dapat diedit dan dijalankan ulang tanpa harus memanggil LLM setiap langkah.
- **Scheduled Tasks (`RB-04-008`):** Tugas terjadwal lokal dengan batas concurrency dan log eksekusi.
- **Visual Browser Agent (`RB-04-004`):** Berstatus eksperimental (`P3`), hanya diaktifkan secara opsional karena beban resource tinggi.

## 7.2 Human Approval Workflow (`RB-04-014`)

Agent **wajib** berhenti dan meminta persetujuan eksplisit pengguna sebelum:

1. Mengirim (*submit*) formulir atau transaksi.
2. Menghapus data atau file lokal.
3. Mengunggah dokumen atau mengirim pesan/email.
4. Mengubah pengaturan keamanan, izin situs, atau konfigurasi jaringan/VPN.
5. Menjalankan pengujian keamanan aktif atau mengakses profil berbeda.

## 7.3 Stop & Audit Control

- Tombol **Stop Agent** harus tersedia secara permanen selama agent berjalan dan langsung membatalkan `CancellationToken` terkait.
- Setiap langkah agent dicatat dalam `Agent Execution History` (tanpa mencatat password atau token).

---

# 8. SKILL SYSTEM (`RB-04-011`)

- Skill adalah paket kemampuan terstruktur (deklarasi tujuan, skema input/output, daftar tool yang dibutuhkan, dan izin minimum).
- Skill pihak ketiga diperlakukan seperti plugin tidak tepercaya: wajib melalui *Permission Review* dan tidak memperoleh akses otomatis ke seluruh data browser.

---

# 9. RESOURCE & PERFORMANCE GOVERNANCE

- Pada perangkat target (`i5-12400`, `16 GB RAM`, `RTX 3050`), model lokal tidak boleh dimuat otomatis saat startup browser.
- Gunakan *on-demand loading* untuk adapter AI lokal dan batasi *concurrent AI tasks* agar tidak mengganggu responsivitas tab.
- Sediakan tombol cepat untuk menonaktifkan seluruh layanan AI secara instan (*AI Off Mode*).

---

# 10. ACCEPTANCE CRITERIA

1. Browser inti tetap berjalan normal saat Ollama atau API eksternal offline/gagal.
2. UI selalu menampilkan indikator apakah model berjalan secara **Local** atau **Cloud**, beserta konteks yang dibagikan.
3. Tidak ada *API key* yang muncul dalam log atau plaintext config.
4. Agent berhenti dan meminta persetujuan pengguna pada seluruh aksi berisiko tinggi.
5. *Prompt injection* dari konten halaman uji tidak dapat memicu aksi privileged di luar izin.

**STATUS: FINAL v1.0.0**

