use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Website security status (`RPB-DOC-05 §10.1`).
/// `SafeNoKnownThreats` must NEVER be presented as guaranteed 100% safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityStatus {
    SafeNoKnownThreats,
    Suspicious,
    Dangerous,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanFinding {
    pub module_id: String,
    pub title: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub evidence: String,
    pub remediation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub target: String,
    pub status: SecurityStatus,
    pub findings: Vec<ScanFinding>,
}

/// Passive, non-invasive Website Security Scanner (`RB-07`, `ST-P01`–`ST-P15`).
pub struct PassiveScanner;

impl PassiveScanner {
    pub fn scan_response_headers(
        target_url: &str,
        headers: &HashMap<String, String>,
    ) -> ScanReport {
        let mut findings = Vec::new();
        let lower: HashMap<String, &str> = headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.as_str()))
            .collect();

        let is_https = target_url.to_ascii_lowercase().starts_with("https://");
        if !is_https {
            findings.push(ScanFinding {
                module_id: "ST-P01".into(),
                title: "Connection is not using HTTPS".into(),
                severity: Severity::High,
                confidence: Confidence::High,
                evidence: format!("Scheme observed on target: {target_url}"),
                remediation: "Serve the site exclusively over HTTPS with valid TLS.".into(),
            });
        }

        if is_https && !lower.contains_key("strict-transport-security") {
            findings.push(ScanFinding {
                module_id: "ST-P02".into(),
                title: "Missing Strict-Transport-Security (HSTS) header".into(),
                severity: Severity::Low,
                confidence: Confidence::High,
                evidence: "Header `strict-transport-security` not present.".into(),
                remediation: "Add HSTS with an appropriate max-age directive.".into(),
            });
        }

        if !lower.contains_key("content-security-policy") {
            findings.push(ScanFinding {
                module_id: "ST-P10".into(),
                title: "Missing Content-Security-Policy (CSP) header".into(),
                severity: Severity::Medium,
                confidence: Confidence::Medium,
                evidence: "Header `content-security-policy` not present.".into(),
                remediation: "Define a restrictive Content-Security-Policy.".into(),
            });
        }

        if !lower.contains_key("x-content-type-options") {
            findings.push(ScanFinding {
                module_id: "ST-P02".into(),
                title: "Missing X-Content-Type-Options header".into(),
                severity: Severity::Low,
                confidence: Confidence::High,
                evidence: "Header `x-content-type-options` not present.".into(),
                remediation: "Set `X-Content-Type-Options: nosniff`.".into(),
            });
        }

        let status = if findings.iter().any(|f| f.severity == Severity::Critical) {
            SecurityStatus::Dangerous
        } else if findings
            .iter()
            .any(|f| matches!(f.severity, Severity::High | Severity::Medium))
        {
            SecurityStatus::Suspicious
        } else if headers.is_empty() {
            SecurityStatus::Unknown
        } else {
            SecurityStatus::SafeNoKnownThreats
        };

        ScanReport {
            target: target_url.to_string(),
            status,
            findings,
        }
    }
}

