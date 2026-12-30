use serde::{Deserialize, Serialize};

/// Aggregated network diagnostic metrics (`RB-09`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatencyStats {
    pub sample_count: usize,
    pub loss_count: usize,
    pub packet_loss_pct: f64,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
}

/// Computes min/avg/max latency, mean consecutive jitter, and packet loss percentage.
/// `None` represents a timed-out or dropped probe sample.
pub fn compute_latency_stats(samples_ms: &[Option<f64>]) -> LatencyStats {
    let sample_count = samples_ms.len();
    if sample_count == 0 {
        return LatencyStats {
            sample_count: 0,
            loss_count: 0,
            packet_loss_pct: 0.0,
            min_ms: None,
            avg_ms: None,
            max_ms: None,
            jitter_ms: None,
        };
    }

    let ok: Vec<f64> = samples_ms
        .iter()
        .filter_map(|s| s.filter(|v| v.is_finite() && *v >= 0.0))
        .collect();
    let loss_count = sample_count.saturating_sub(ok.len());
    let packet_loss_pct = (loss_count as f64 / sample_count as f64) * 100.0;

    if ok.is_empty() {
        return LatencyStats {
            sample_count,
            loss_count,
            packet_loss_pct,
            min_ms: None,
            avg_ms: None,
            max_ms: None,
            jitter_ms: None,
        };
    }

    let min_ms = ok.iter().copied().fold(f64::INFINITY, f64::min);
    let max_ms = ok.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = ok.iter().sum();
    let avg_ms = sum / ok.len() as f64;

    let jitter_ms = if ok.len() >= 2 {
        let diff_sum: f64 = ok.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        Some(diff_sum / (ok.len() - 1) as f64)
    } else {
        Some(0.0)
    };

    LatencyStats {
        sample_count,
        loss_count,
        packet_loss_pct,
        min_ms: Some(min_ms),
        avg_ms: Some(avg_ms),
        max_ms: Some(max_ms),
        jitter_ms,
    }
}
