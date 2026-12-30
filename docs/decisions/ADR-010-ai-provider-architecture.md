# ADR-010: AI Provider Architecture & Privacy-First Routing

| Field | Value |
|---|---|
| ADR ID | ADR-010 |
| Title | Provider-Agnostic `ModelRouter`, Consent Gates & Human Approval |
| Status | Accepted |
| Date | 2026-12-30 |

## Context
Rust Portable Browser supports local models (e.g., Ollama) and optional external AI APIs without forcing cloud dependency or risking silent leakage of private browsing content (`RB-03`, `RB-04`, `RPB-DOC-08`).

## Decision
1. **Browser Core Independence:** Core browsing, storage, and security features operate cleanly even when AI is disabled (*AI Off Mode*: `ModelRouter::ai_enabled = false`).
2. **Privacy-First Model Routing:** `rpb-ai::ModelRouter` routes `AiTaskPrivacy::Sensitive` and offline tasks to `ProviderLocality::Local` models whenever available, and returns `AiError::NoModelAvailable` offline if no local model exists.
3. **Explicit Consent for External Context:** Sending browsing/document context to `ProviderLocality::External` requires explicit user consent (`check_context_consent`); `PrivateSession` context is blocked from external transmission by default.
4. **Human Approval Gate for Agents:** Consequential actions (`SubmitForm`, `DeleteFile`, `UploadDocument`, `ChangeSecuritySettings`, `RunActiveScan`) require explicit human approval via `authorize_agent_action`.
5. **Credential Safety:** External API keys must be stored encrypted inside `vault.rpbvault` (`ADR-004`) and never logged in plaintext (`redact_secret` / `redact_evidence`).

## Alternatives
- Hardcoding a single cloud LLM provider (rejected: violates *No Forced Cloud*, *Offline Capable*, and *Privacy First* principles).

## Consequences
- Users can choose Local, External, Hybrid, or AI Off Mode per task.
- Live HTTP adapters (`Ollama` / external provider REST clients) remain decoupled from `rpb-app` and will be added behind the provider interface.

## Validation
Enforced by unit tests in `crates/rpb-ai/src/lib.rs` and exposed via `ai.status` / `ai.set_enabled` / `ai.route_preview` in `crates/rpb-app` and `frontend/src/components/AiPanel.tsx`.
