# ADR-002: Browser Engine Abstraction & WebView2 Adapter

| Field | Value |
|---|---|
| ADR ID | ADR-002 |
| Title | `BrowserEngine` Trait & Microsoft WebView2 (`wry 0.47`) |
| Status | Accepted (Validated by PoC-01, PoC-03, PoC-04) |
| Date | 2026-12-28 |

## Context
Aplikasi membutuhkan rendering web modern di Windows 10/11 x64 sekaligus tetap membuka peluang evaluasi engine alternatif di masa depan.

## Decision
Menggunakan **Microsoft WebView2** melalui `wry` di balik trait `BrowserEngine` pada crate `rpb-engine`.
- Setiap profil menggunakan `WebContext` / `UserDataFolder` terpisah (`PoC-04`).
- Operasi yang belum tersedia langsung di `wry` (mis. `reload`) dienkapsulasi di `WebView2Adapter` (`evaluate_script("window.location.reload()")`).

## Validation
Terbukti pada `poc-01-shell`, `poc-02-multitab`, dan `poc-04-profile`.

