# ADR-004: Database Strategy & Portable Vault Encryption

| Field | Value |
|---|---|
| ADR ID | ADR-004 |
| Title | SQLite (`rusqlite`) & Portable Argon2id + AEAD Vault |
| Status | Accepted (Validated by PoC-06) |
| Date | 2026-12-28 |

## Context
Aplikasi membutuhkan database lokal offline-first yang portabel (`RB-16`) serta penyimpanan rahasia (`Credential Vault`, API keys) yang tetap bisa dibuka ketika folder aplikasi dipindahkan antar-komputer via USB (`Portable Mode`). Windows DPAPI terikat ke mesin/akun Windows sehingga tidak portabel.

## Decision
1. Menggunakan **SQLite** melalui crate `rusqlite` (bundled) di `crates/rpb-storage` dengan mode `WAL`, *foreign keys*, dan `PRAGMA quick_check` saat startup, dipisahkan ke 5 domain (`browser.db`, `workspace.db`, `security.db`, `intelligence.db`, `system.db`).
2. Menggunakan format vault portabel berbasis **Argon2id + XChaCha20-Poly1305** (`crates/rpb-security/src/vault.rs`) dari *Master Password* sebagai mekanisme enkripsi utama.
3. Menempatkan Windows DPAPI hanya sebagai opsi *Convenience Quick Unlock* pada *Local Mode* di satu mesin.

## Alternatives
- `SQLx` async SQLite (dapat dievaluasi ulang jika kebutuhan kueri asinkron kompleks meningkat).
- DPAPI-only encryption (ditolak karena merusak portabilitas USB).

## Consequences
- Data dapat dipindahkan antar-PC tanpa kehilangan akses vault.
- Pengguna wajib menyimpan *Master Password* dan *Recovery Key* offline dengan aman.

## Validation
Tervalidasi melalui `poc/poc-06-storage` serta unit test di `crates/rpb-storage` dan `crates/rpb-security` (`vault.rpbvault`). Uji buka vault di mesin Windows terpisah masih menjadi bagian verifikasi rilis portable.

