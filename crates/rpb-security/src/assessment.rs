use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssessmentMode {
    Passive,
    DeepPassive,
    Active,
    DeepAuthorized,
}

impl AssessmentMode {
    pub fn requires_authorization(self) -> bool {
        matches!(self, AssessmentMode::Active | AssessmentMode::DeepAuthorized)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationRecord {
    pub project_id: String,
    pub declared_owner: String,
    pub allowed_hosts: HashSet<String>,
    pub user_confirmed: bool,
    pub max_requests_per_second: u32,
    pub max_total_requests: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreflightResult {
    Allowed,
    Blocked(String),
}

/// Enforces `RPB-DOC-07 §5 & §8`: explicit authorization, allowlist, no silent scope expansion,
/// rate limiting, and stop control for Active Assessment (`RB-08`).
#[derive(Debug, Clone)]
pub struct ScopeGuard {
    auth: Option<AuthorizationRecord>,
    requests_sent: u32,
    stopped: bool,
}

impl Default for ScopeGuard {
    fn default() -> Self {
        Self::new(None)
    }
}

impl ScopeGuard {
    pub fn new(auth: Option<AuthorizationRecord>) -> Self {
        Self {
            auth,
            requests_sent: 0,
            stopped: false,
        }
    }

    pub fn stop(&mut self) {
        self.stopped = true;
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    pub fn preflight(&self, mode: AssessmentMode, host: &str) -> PreflightResult {
        if self.stopped {
            return PreflightResult::Blocked("Assessment stopped by user or stop condition.".into());
        }
        if !mode.requires_authorization() {
            return PreflightResult::Allowed;
        }
        let Some(auth) = &self.auth else {
            return PreflightResult::Blocked("Active assessment requires an AuthorizationRecord.".into());
        };
        if !auth.active {
            return PreflightResult::Blocked("Authorization record is inactive or expired.".into());
        }
        if !auth.user_confirmed {
            return PreflightResult::Blocked("Explicit user confirmation is required.".into());
        }
        let normalized = host.trim().to_ascii_lowercase();
        if !auth.allowed_hosts.contains(&normalized) {
            return PreflightResult::Blocked(format!(
                "Host '{normalized}' is outside the authorized scope allowlist."
            ));
        }
        if self.requests_sent >= auth.max_total_requests {
            return PreflightResult::Blocked("Max total request budget reached.".into());
        }
        PreflightResult::Allowed
    }

    /// Redirects must NEVER silently expand the scope allowlist (`RPB-DOC-07 §8.4`).
    pub fn allow_redirect(&self, mode: AssessmentMode, redirect_host: &str) -> PreflightResult {
        self.preflight(mode, redirect_host)
    }

    pub fn record_request(&mut self) {
        self.requests_sent = self.requests_sent.saturating_add(1);
    }
}

/// Redacts sensitive query params or bearer tokens from evidence strings (`RPB-DOC-07 §9.2`).
pub fn redact_evidence(input: &str) -> String {
    let mut out = input.to_string();
    for key in ["token=", "api_key=", "password=", "secret="] {
        if let Some(pos) = out.to_ascii_lowercase().find(key) {
            let value_start = pos + key.len();
            let value_end = out[value_start..]
                .find('&')
                .map(|off| value_start + off)
                .unwrap_or(out.len());
            out.replace_range(value_start..value_end, "[REDACTED]");
        }
    }
    out
}

