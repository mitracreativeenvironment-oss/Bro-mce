# ADR-003: Frontend Stack (React + TypeScript + shadcn/ui)

| Field | Value |
|---|---|
| ADR ID | ADR-003 |
| Title | React 19 + TypeScript + Vite + Tailwind CSS v4 |
| Status | Accepted |
| Date | 2026-12-28 |

## Context
UI Chrome, Dashboard, Security Center, dan panel AI membutuhkan ekosistem komponen modular yang type-safe dan ringan.

## Decision
Menggunakan **React 19 + TypeScript + Vite + Tailwind CSS v4** di `frontend/`, dibundel ke aset statis (`frontend/dist`) dan disajikan ke UI WebView2 melalui custom protocol internal (`http://rpb.localhost/` via skema `rpb`). Penambahan komponen `shadcn/ui` dan test runner `vitest` bersifat opsional/terjadwal berikutnya.

## Validation
Build aset `frontend/dist` disajikan oleh `crates/rpb-app` melalui custom protocol `rpb://`. *(Catatan: `poc/poc-02-multitab` menguji IPC/overlay memakai HTML/JS inline; validasi React berjalan langsung di `rpb-app`.)*

