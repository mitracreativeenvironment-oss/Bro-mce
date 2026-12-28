use std::path::PathBuf;

/// Isolated Private Session state (`RB-05-004`, `RB-05-013`).
/// Never writes history, cookies, or cache to permanent `browser.db`.
#[derive(Debug, Clone)]
pub struct PrivateSession {
    pub session_id: String,
    pub temp_dir: PathBuf,
    pub active: bool,
}

impl PrivateSession {
    pub fn start(session_id: &str, base_temp: PathBuf) -> std::io::Result<Self> {
        let temp_dir = base_temp.join(format!("rpb_private_{session_id}"));
        std::fs::create_dir_all(&temp_dir)?;
        Ok(Self {
            session_id: session_id.to_string(),
            temp_dir,
            active: true,
        })
    }

    /// Cleans up all temporary session storage on close (`RB-05-013`).
    pub fn close_and_cleanup(&mut self) -> std::io::Result<()> {
        self.active = false;
        if self.temp_dir.exists() {
            std::fs::remove_dir_all(&self.temp_dir)?;
        }
        Ok(())
    }
}

/// Basic tracker domain identification (`RB-05-008`).
pub struct TrackerClassifier;

impl TrackerClassifier {
    const KNOWN_TRACKER_PATTERNS: &'static [&'static str] = &[
        "doubleclick.net",
        "googletagmanager.com",
        "google-analytics.com",
        "connect.facebook.net",
        "analytics.tiktok.com",
        "ads.twitter.com",
    ];

    pub fn is_known_tracker(host: &str) -> bool {
        let h = host.to_ascii_lowercase();
        Self::KNOWN_TRACKER_PATTERNS
            .iter()
            .any(|p| h == *p || h.ends_with(&format!(".{p}")))
    }
}

