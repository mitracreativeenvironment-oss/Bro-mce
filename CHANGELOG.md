# Changelog

All notable changes to **Rust Portable Browser (`Bro-mce`)** are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- **Documentation & Governance:** Added `CHANGELOG.md`, `LICENSE` (MIT), `ADR-006` (Process Isolation), and `ADR-010` (AI Provider Architecture).
- **Portable Runtime Diagnostics (`ADR-008`):** `rpb-app` detects bundled Fixed Version WebView2 (`runtime/webview2/`) vs Evergreen at startup and exposes runtime/storage diagnostics via `system.runtime_info` in Settings → *About & Diagnostics*.
- **Dual Portable ZIP Packaging:** `packaging/build-portable-zip.ps1` now supports `-Variant standard|offline` (with `-FixedRuntimeDir` for offline Fixed Version WebView2) and includes `CHANGELOG.md` and `LICENSE`.
- **Frontend Unit Tests:** Added `vitest` and unit tests for IPC helpers (`frontend/src/types/ipc.test.ts`).

## [0.1.0] - 2026-12-30

### Added
- **Stage 0 & 1 Foundation (`6a37379` → `c25a887`):** Documentation baseline (`docs/00`–`14`), ADRs (`ADR-001`..`005`, `008`), PoCs (`poc-01-shell`, `poc-02-multitab`, `poc-04-profile`, `poc-06-storage`), 7-crate Cargo Workspace (`rpb-core`, `rpb-storage`, `rpb-engine`, `rpb-security`, `rpb-ai`, `rpb-plugins`, `rpb-app`), React 19 + TypeScript + Tailwind v4 shell, and 5 domain SQLite databases (`system.db`, `browser.db`, `security.db`, `workspace.db`, `intelligence.db`).
- **Profile Isolation & Correlated IPC (`c9e8d41`):** Per-profile `profile_id` validation (`sanitize_profile_id`), isolated `WebContext` per profile, `PrivateSession` cleanup on close/exit, canonical `TabManager` tab IDs, `IpcResponse` correlated by `request_id`, Unicode-safe multi-match `redact_evidence`, and live WAL checkpoint + UTC timestamp in `BackupManager`.
- **Security, Vault, Downloads, Workspace & AI Panels (`c08bf1c`):** Wired `rpb-security` (`PassiveScanner`, `TrackerClassifier`, metadata-only `PortableVault`), `rpb-engine` (`DownloadTracker`), `rpb-storage` (Notes & Tasks CRUD), and `rpb-ai` (`ModelRouter`, *AI Off Mode*, consent preview) into `rpb-app` IPC and React UI panels (`SecurityPanel`, `AiPanel`, `WorkspacePanel`).

### Changed
- **Documentation Sync (`3d8c3b6`):** Aligned `README.md`, `design.md`, `tasks.md`, `docs/03`, `docs/05`–`07`, `docs/13`, and `ADR-001`/`003`/`004`/`005`/`008` with actual `v0.1.0` codebase state.
