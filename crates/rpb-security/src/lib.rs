pub mod assessment;
pub mod network;
pub mod privacy;
pub mod report;
pub mod scanner;
pub mod vault;
pub mod vpn;

pub use assessment::{
    redact_evidence, AssessmentMode, AuthorizationRecord, PreflightResult, ScopeGuard,
};
pub use network::{compute_latency_stats, LatencyStats};
pub use privacy::{PrivateSession, TrackerClassifier};
pub use report::{compute_risk_score, render_html, render_json, render_markdown, AssessmentReport};
pub use scanner::{Confidence, PassiveScanner, ScanFinding, ScanReport, SecurityStatus, Severity};
pub use vault::{PortableVault, VaultEntry, VaultError};
pub use vpn::{VpnController, VpnState};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn private_session_creates_and_cleans_temp_storage() {
        let base = std::env::temp_dir().join("rpb_sec_test_base");
        let _ = std::fs::remove_dir_all(&base);
        let mut session = PrivateSession::start("sess-01", base.clone()).unwrap();
        assert!(session.temp_dir.exists());
        assert!(session.active);

        std::fs::write(session.temp_dir.join("cookies.tmp"), b"secret").unwrap();
        session.close_and_cleanup().unwrap();
        assert!(!session.active);
        assert!(!session.temp_dir.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn tracker_classifier_detects_known_trackers() {
        assert!(TrackerClassifier::is_known_tracker("stats.doubleclick.net"));
        assert!(TrackerClassifier::is_known_tracker("google-analytics.com"));
        assert!(!TrackerClassifier::is_known_tracker("example.com"));
    }

    #[test]
    fn portable_vault_save_unlock_and_lock() {
        let dir = std::env::temp_dir().join("rpb_vault_test_01");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("vault.rpbvault");

        let mut vault = PortableVault::new();
        assert!(!vault.is_unlocked());
        vault.unlock_new();
        vault
            .add_entry(VaultEntry {
                id: "openai".into(),
                label: "OpenAI API".into(),
                username: None,
                secret: "sk-test-secret-key".into(),
            })
            .unwrap();
        vault.save_to_file(&path, "MasterPass#2026").unwrap();
        vault.lock();
        assert!(vault.list_entries().is_err());

        // Wrong password fails cleanly
        assert!(vault.unlock_from_file(&path, "WrongPass").is_err());
        assert!(!vault.is_unlocked());

        // Correct password restores entries
        vault.unlock_from_file(&path, "MasterPass#2026").unwrap();
        assert_eq!(vault.list_entries().unwrap().len(), 1);
        assert_eq!(vault.list_entries().unwrap()[0].secret, "sk-test-secret-key");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn vpn_controller_enforces_fail_closed_policy() {
        let mut vpn = VpnController::new();
        assert_eq!(vpn.state(), VpnState::Disconnected);

        vpn.begin_private_session("gw-sg-01");
        assert_eq!(vpn.state(), VpnState::Connecting);
        assert!(!vpn.is_private_traffic_allowed());

        vpn.mark_tunnel_up_pending_verification();
        assert_eq!(vpn.state(), VpnState::Verifying);
        assert!(!vpn.is_private_traffic_allowed());

        // Verification failure -> Blocked
        vpn.complete_verification(true, false, true);
        assert_eq!(vpn.state(), VpnState::Blocked);
        assert!(!vpn.is_private_traffic_allowed());

        // Verification passes -> Connected
        vpn.complete_verification(true, true, true);
        assert_eq!(vpn.state(), VpnState::Connected);
        assert!(vpn.is_private_traffic_allowed());

        // Disconnect during private session -> immediately Blocked (fail-closed)
        vpn.on_tunnel_disconnected();
        assert_eq!(vpn.state(), VpnState::Blocked);
        assert!(!vpn.is_private_traffic_allowed());

        vpn.end_private_session();
        assert_eq!(vpn.state(), VpnState::Disconnected);
    }

    #[test]
    fn passive_scanner_evaluates_headers_and_scheme() {
        let mut good_headers = HashMap::new();
        good_headers.insert("Strict-Transport-Security".into(), "max-age=31536000".into());
        good_headers.insert("Content-Security-Policy".into(), "default-src 'self'".into());
        good_headers.insert("X-Content-Type-Options".into(), "nosniff".into());

        let report_ok = PassiveScanner::scan_response_headers("https://example.com", &good_headers);
        assert_eq!(report_ok.status, SecurityStatus::SafeNoKnownThreats);
        assert!(report_ok.findings.is_empty());

        let report_http = PassiveScanner::scan_response_headers("http://example.com", &HashMap::new());
        assert_eq!(report_http.status, SecurityStatus::Suspicious);
        assert!(!report_http.findings.is_empty());
    }

    #[test]
    fn scope_guard_enforces_authorization_allowlist_redirect_and_stop() {
        use std::collections::HashSet;

        // No authorization: Passive allowed, Active blocked
        let guard_none = ScopeGuard::new(None);
        assert_eq!(
            guard_none.preflight(AssessmentMode::Passive, "public.example.com"),
            PreflightResult::Allowed
        );
        assert!(matches!(
            guard_none.preflight(AssessmentMode::Active, "public.example.com"),
            PreflightResult::Blocked(_)
        ));

        let mut allowed = HashSet::new();
        allowed.insert("lab.local".to_string());
        let mut guard = ScopeGuard::new(Some(AuthorizationRecord {
            project_id: "proj-1".into(),
            declared_owner: "Owner".into(),
            allowed_hosts: allowed,
            user_confirmed: true,
            max_requests_per_second: 2,
            max_total_requests: 2,
            active: true,
        }));

        assert_eq!(
            guard.preflight(AssessmentMode::Active, "lab.local"),
            PreflightResult::Allowed
        );
        // Redirect outside allowlist must be blocked
        assert!(matches!(
            guard.allow_redirect(AssessmentMode::Active, "other.example.com"),
            PreflightResult::Blocked(_)
        ));

        // Budget exhausted
        guard.record_request();
        guard.record_request();
        assert!(matches!(
            guard.preflight(AssessmentMode::Active, "lab.local"),
            PreflightResult::Blocked(_)
        ));

        // Stop control blocks even passive checks
        guard.stop();
        assert!(guard.is_stopped());
        assert!(matches!(
            guard.preflight(AssessmentMode::Passive, "public.example.com"),
            PreflightResult::Blocked(_)
        ));
    }

    #[test]
    fn redact_evidence_masks_sensitive_params() {
        let raw = "https://lab.local/cb?token=secret123&ok=1&TOKEN=second456&api_key=abc#";
        let redacted = redact_evidence(raw);
        assert_eq!(
            redacted,
            "https://lab.local/cb?token=[REDACTED]&ok=1&TOKEN=[REDACTED]&api_key=[REDACTED]"
        );

        let unicode = "café token=pa55 word=ok";
        assert_eq!(redact_evidence(unicode), "café token=[REDACTED] word=ok");
    }

    #[test]
    fn assessment_report_redacts_scores_and_escapes_html() {
        let report = AssessmentReport::build(
            "proj-1",
            "https://lab.local",
            AssessmentMode::Active,
            Some("Owner".into()),
            "2026-12-30T15:00:00Z",
            vec![ScanFinding {
                module_id: "ST-A01".into(),
                title: "Reflected <script>alert(1)</script>".into(),
                severity: Severity::High,
                confidence: Confidence::High,
                evidence: "GET /x?token=topsecret&q=<b>1</b>".into(),
                remediation: "Escape output.".into(),
            }],
        );
        assert_eq!(report.risk_score, 25);
        assert!(report.findings[0].evidence.contains("token=[REDACTED]"));
        assert!(!report.findings[0].evidence.contains("topsecret"));

        let md = render_markdown(&report);
        assert!(md.contains("25/100"));

        let json = render_json(&report).unwrap();
        assert!(json.contains("proj-1"));

        let html = render_html(&report);
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn network_latency_stats_computes_loss_and_jitter() {
        let stats = compute_latency_stats(&[Some(10.0), Some(20.0), None, Some(30.0)]);
        assert_eq!(stats.sample_count, 4);
        assert_eq!(stats.loss_count, 1);
        assert!((stats.packet_loss_pct - 25.0).abs() < 1e-6);
        assert_eq!(stats.min_ms, Some(10.0));
        assert_eq!(stats.max_ms, Some(30.0));
        assert_eq!(stats.avg_ms, Some(20.0));
        assert_eq!(stats.jitter_ms, Some(10.0));

        let empty = compute_latency_stats(&[]);
        assert_eq!(empty.sample_count, 0);
        assert!(empty.avg_ms.is_none());
    }
}
