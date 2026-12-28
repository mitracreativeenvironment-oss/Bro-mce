# ADR-003: Frontend Stack (React + TypeScript + shadcn/ui)

| Field | Value |
|---|---|
| ADR ID | ADR-003 |
| Title | React + TypeScript + Tailwind CSS + shadcn/ui |
| Status | Accepted (Validated by PoC-02) |
| Date | 2026-12-28 |

## Context
UI Chrome, Dashboard, Security Center, dan panel AI membutuhkan ekosistem komponen modular yang type-safe dan ringan.

## Decision
Menggunakan **React + TypeScript + Tailwind CSS + shadcn/ui** di `frontend/`, dibundel ke aset statis dan disajikan ke UI WebView2 melalui custom protocol internal (bukan `data:` / `about:blank`, agar `localStorage` dan origin internal aman).

## Validation
Aset frontend tervalidasi di `PoC-02` (`poc-02-multitab`) dengan Node `v24.16.0` & npm `12.2.3`.

