//! Analytics engine for scrape operation insights.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Serialize, Deserialize)]
pub struct DomainStats {
    pub domain: String,
    pub total_requests: u64,
    pub successful: u64,
    pub failed: u64,
    pub avg_response_ms: f64,
    pub total_bytes: u64,
    pub error_codes: HashMap<u16, u64>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsReport {
    pub generated_at: DateTime<Utc>,
    pub total_pages: u64,
    pub success_rate: f64,
    pub top_domains: Vec<DomainStats>,
    pub error_summary: HashMap<String, u64>,
    pub bandwidth_mb: f64,
}

pub struct Analytics { domain_stats: HashMap<String, DomainStats> }

impl Analytics {
    pub fn new() -> Self { Self { domain_stats: HashMap::new() } }

    pub fn record(&mut self, domain: &str, success: bool, latency_ms: u64, bytes: u64, status: u16) {
        let entry = self.domain_stats.entry(domain.to_string()).or_insert_with(|| DomainStats {
            domain: domain.to_string(), total_requests: 0, successful: 0, failed: 0,
            avg_response_ms: 0.0, total_bytes: 0, error_codes: HashMap::new(),
            first_seen: Utc::now(), last_seen: Utc::now(),
        });
        entry.total_requests += 1;
        if success { entry.successful += 1; } else { entry.failed += 1; entry.error_codes.entry(status).and_modify(|c| *c += 1).or_insert(1); }
        entry.total_bytes += bytes;
        entry.avg_response_ms = (entry.avg_response_ms * (entry.total_requests - 1) as f64 + latency_ms as f64) / entry.total_requests as f64;
        entry.last_seen = Utc::now();
    }

    pub fn report(&self) -> AnalyticsReport {
        let total: u64 = self.domain_stats.values().map(|d| d.total_requests).sum();
        let success: u64 = self.domain_stats.values().map(|d| d.successful).sum();
        let bytes: u64 = self.domain_stats.values().map(|d| d.total_bytes).sum();
        let mut domains: Vec<_> = self.domain_stats.values().cloned().collect();
        domains.sort_by(|a, b| b.total_requests.cmp(&a.total_requests));
        AnalyticsReport {
            generated_at: Utc::now(), total_pages: total,
            success_rate: if total > 0 { success as f64 / total as f64 } else { 0.0 },
            top_domains: domains.into_iter().take(20).collect(),
            error_summary: HashMap::new(), bandwidth_mb: bytes as f64 / 1_048_576.0,
        }
    }
}
