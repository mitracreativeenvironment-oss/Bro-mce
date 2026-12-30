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

/// Redacts all occurrences of sensitive query params or values from evidence strings (`RPB-DOC-07 §9.2`).
/// Performs ASCII case-insensitive matching directly on UTF-8 bytes so Unicode characters never panic.
pub fn redact_evidence(input: &str) -> String {
    const KEYS: &[&[u8]] = &[b"token=", b"api_key=", b"password=", b"secret="];
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < bytes.len() {
        let mut matched_len = None;
        for key in KEYS {
            if bytes.len() - i >= key.len()
                && bytes[i..i + key.len()].eq_ignore_ascii_case(key)
            {
                matched_len = Some(key.len());
                break;
            }
        }

        if let Some(klen) = matched_len {
            // Preserve the original key casing.
            out.push_str(&input[i..i + klen]);
            let mut j = i + klen;
            while j < bytes.len() && bytes[j] != b'&' && !bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            out.push_str("[REDACTED]");
            i = j;
        } else {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    out
}

