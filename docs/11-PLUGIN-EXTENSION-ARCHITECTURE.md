# 11 — PLUGIN & EXTENSION ARCHITECTURE

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-11 |
| Version | 1.0.0 |
| Status | FINAL |
| Date | 2026-12-28 |
| Platform | Windows 10/11 x64 |
| Modul terkait | RB-18 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan arsitektur ekosistem plugin dan ekstensi (`RB-18`) pada Rust Portable Browser dengan fokus pada **keamanan sandbox**, **model izin berbasis kapabilitas (*capability-based permissions*)**, serta **isolasi kegagalan**.

---

# 2. PRINSIP KEAMANAN PLUGIN

1. **Untrusted by Default:** Seluruh plugin pihak ketiga diperlakukan sebagai kode tidak tepercaya.
2. **No Arbitrary Native DLLs:** Sistem tidak memulai dengan pemuatan native DLL/EXE bebas tanpa sandbox. Kandidat runtime utama adalah **WebAssembly (WASM / Wasmtime)**.
3. **Capability-Based Access:** Plugin hanya dapat mengakses API yang secara eksplisit dideklarasikan dalam manifest dan disetujui pengguna.
4. **Fault Isolation:** Crash, *panic*, atau *infinite loop* pada plugin hanya menghentikan plugin tersebut dan tidak boleh menjatuhkan *Browser Core*.

---

# 3. ARSITEKTUR RUNTIME PLUGIN

```text
Plugin Package (plugins/<plugin-id>/)
   ├── manifest.json
   └── plugin.wasm
          │
          ▼
Plugin Manager & Manifest Validator
          │
          ▼
Permission Enforcement Gate
          │
          ▼
Wasmtime Sandbox (Memory Limit + Fuel/Timeout)
          │
          ▼
Host Capability API (Tabs / Notes / Storage / Network Terbatas)
```

---

# 4. PLUGIN MANIFEST (`manifest.json`)

Setiap plugin wajib menyertakan `manifest.json` dengan skema tervalidasi:

- `id`: Identifier unik (mis. `vendor.plugin-name`).
- `name`, `version`, `author`, `description`.
- `api_version`: Versi kontrak Host API yang didukung (mis. `"1"`).
- `entrypoint`: Path relatif ke file `.wasm`.
- `permissions`: Daftar izin granular, misalnya:
  - `browser.read_current_tab`
  - `workspace.notes.read` / `workspace.notes.write`
  - `storage.plugin_kv` (terisolasi khusus plugin tersebut)
  - `network.domain:<allowed-domain>`
- `checksum`: Hash SHA-256 `plugin.wasm` untuk verifikasi integritas lokal.

Plugin tanpa izin yang valid atau memiliki `api_version` tidak kompatibel ditolak saat *Discovery*.

---

# 5. RESOURCE LIMITS & SANDBOXING

Setiap instansi plugin WASM dibatasi oleh:

- **Memory Cap:** Batas alokasi linear memory WASM per plugin (mis. default 64 MB).
- **Execution Budget (*Fuel / Epoch Interruption*):** Mencegah *infinite loop* membekukan worker thread.
- **Filesystem Isolation:** Plugin tidak mendapat akses filesystem bebas; hanya ruang *key-value* atau direktori data milik plugin sendiri.
- **Network Restriction:** Akses jaringan hanya melalui Host HTTP Adapter yang memeriksa allowlist domain pada manifest dan mematuhi kebijakan VPN/Private Session.
- **Larangan Mutlak:** Plugin tidak pernah diberikan akses ke `Credential Vault`, `Security Policy Engine`, `Profile Manager` lintas profil, atau `Private Session`.

---

# 6. LIFECYCLE & GOVERNANCE

Tahapan siklus hidup plugin (`RB-18-005`):

1. **Discovery & Verification:** Pemindaian folder `plugins/` dan verifikasi manifest + hash.
2. **Permission Review:** Pengguna meninjau daftar izin sebelum aktivasi pertama.
3. **Activation & Monitoring:** Runtime memantau penggunaan memori dan error count.
4. **Disable / Quarantine:** Jika plugin melampaui batas resource atau error berulang, sistem menonaktifkan plugin otomatis dan memberi notifikasi.
5. **Removal:** Menghapus paket plugin beserta opsi membersihkan data penyimpanan plugin.

---

# 7. ACCEPTANCE CRITERIA

1. Plugin tidak dapat membaca file sistem di luar ruang penyimpanan miliknya.
2. Plugin tidak dapat menghubungi domain yang tidak tercantum di manifest.
3. *Infinite loop* atau *panic* di dalam plugin dihentikan oleh *resource limiter* tanpa membuat browser crash.
4. Pencabutan izin langsung memblokir panggilan Host API terkait.

**STATUS: FINAL v1.0.0**

