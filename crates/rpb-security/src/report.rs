use crate::assessment::{redact_evidence, AssessmentMode};
use crate::scanner::{Confidence, ScanFinding, Severity};
use serde::{Deserialize, Serialize};

/// Structured security assessment report (`RB-08`, `RPB-DOC-07 §10`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentReport {
    pub project_id: String,
    pub target: String,
    pub mode: AssessmentMode,
    pub authorized_by: Option<String>,
    pub created_at: String,
    pub risk_score: u32,
    pub findings: Vec<ScanFinding>,
}

impl AssessmentReport {
    /// Builds a report while enforcing evidence redaction on every finding.
    pub fn build(
        project_id: impl Into<String>,
        target: impl Into<String>,
        mode: AssessmentMode,
        authorized_by: Option<String>,
        created_at: impl Into<String>,
        raw_findings: Vec<ScanFinding>,
    ) -> Self {
        let findings: Vec<ScanFinding> = raw_findings
            .into_iter()
            .map(|mut f| {
                f.evidence = redact_evidence(&f.evidence);
                f
            })
            .collect();
        let score = compute_risk_score(&findings);
        Self {
            project_id: project_id.into(),
            target: target.into(),
            mode,
            authorized_by,
            created_at: created_at.into(),
            risk_score: score,
            findings,
        }
    }
}

/// Computes a bounded risk score (0..=100) weighted by severity and confidence.
pub fn compute_risk_score(findings: &[ScanFinding]) -> u32 {
    let mut total: f64 = 0.0;
    for f in findings {
        let base = match f.severity {
            Severity::Critical => 40.0,
            Severity::High => 25.0,
            Severity::Medium => 12.0,
            Severity::Low => 5.0,
            Severity::Informational => 1.0,
        };
        let weight = match f.confidence {
            Confidence::High => 1.0,
            Confidence::Medium => 0.7,
            Confidence::Low => 0.4,
        };
        total += base * weight;
    }
    total.round().clamp(0.0, 100.0) as u32
}

/// Serializes the report as pretty JSON.
pub fn render_json(report: &AssessmentReport) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report)
}

/// Renders a human-readable Markdown report.
pub fn render_markdown(report: &AssessmentReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Security Assessment Report — {}\n\n", report.target));
    out.push_str(&format!("- **Project ID:** `{}`\n", report.project_id));
    out.push_str(&format!("- **Mode:** `{:?}`\n", report.mode));
    out.push_str(&format!(
        "- **Authorized By:** {}\n",
        report.authorized_by.as_deref().unwrap_or("Passive (public scope)")
    ));
    out.push_str(&format!("- **Created At:** `{}`\n", report.created_at));
    out.push_str(&format!("- **Risk Score:** **{}/100**\n\n", report.risk_score));
    out.push_str("## Findings\n\n");

    if report.findings.is_empty() {
        out.push_str("No known findings observed during this assessment.\n");
        return out;
    }

    for (idx, f) in report.findings.iter().enumerate() {
        out.push_str(&format!(
            "### {}. [{}] {} (`{:?}` / `{:?}`)\n\n",
            idx + 1,
            f.module_id,
            f.title,
            f.severity,
            f.confidence
        ));
        out.push_str(&format!("- **Evidence:** `{}`\n", f.evidence));
        out.push_str(&format!("- **Remediation:** {}\n\n", f.remediation));
    }
    out
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Renders a standalone HTML report with strict escaping against XSS in untrusted evidence.
pub fn render_html(report: &AssessmentReport) -> String {
    let mut body = String::new();
    for f in &report.findings {
        body.push_str(&format!(
            "<article class=\"finding\"><h3>[{}] {}</h3><p><strong>Severity:</strong> {:?} &middot; <strong>Confidence:</strong> {:?}</p><pre>{}</pre><p><strong>Remediation:</strong> {}</p></article>\n",
            escape_html(&f.module_id),
            escape_html(&f.title),
            f.severity,
            f.confidence,
            escape_html(&f.evidence),
            escape_html(&f.remediation)
        ));
    }
    if body.is_empty() {
        body.push_str("<p>No known findings observed during this assessment.</p>");
    }

    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Assessment Report - {target}</title></head><body><h1>Security Assessment Report</h1><p><strong>Target:</strong> {target} | <strong>Project:</strong> {project} | <strong>Mode:</strong> {mode:?} | <strong>Risk Score:</strong> {score}/100 | <strong>Created:</strong> {created}</p><section>{body}</section></body></html>",
        target = escape_html(&report.target),
        project = escape_html(&report.project_id),
        mode = report.mode,
        score = report.risk_score,
        created = escape_html(&report.created_at),
        body = body
    )
}
