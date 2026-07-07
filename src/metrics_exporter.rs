// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
// Unauthorized access, use, or distribution is strictly prohibited.
// Violators will be prosecuted to the fullest extent of the law.

use anyhow::Result;
use chrono::Utc;
use log::{error, info, warn};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tokio::time::interval;

/// Prometheus-compatible metrics exporter.
/// Serves /metrics in text format for scraping by Prometheus, Grafana, Datadog, etc.
/// Also serves /health for load balancer probes.
pub struct MetricsExporter {
    addr: SocketAddr,
    registry: Arc<MetricsRegistry>,
    start_time: Instant,
}

#[derive(Default)]
pub struct MetricsRegistry {
    // Counters
    pub commands_executed: AtomicU64,
    pub findings_discovered: AtomicU64,
    pub predictions_generated: AtomicU64,
    pub ai_queries_total: AtomicU64,
    pub ai_queries_failed: AtomicU64,
    pub errors_total: AtomicU64,
    pub webhooks_dispatched: AtomicU64,
    pub webhooks_failed: AtomicU64,
    pub alerts_sent: AtomicU64,
    pub patches_applied: AtomicU64,
    pub patches_rolled_back: AtomicU64,
    pub dry_tests_run: AtomicU64,
    pub learning_cycles: AtomicU64,
    pub snapshots_created: AtomicU64,
    pub backups_completed: AtomicU64,

    // Gauges (stored as AtomicU64 for integer metrics, scaled where needed)
    pub hypergraph_nodes: AtomicU64,
    pub hypergraph_edges: AtomicU64,
    pub vault_entries: AtomicU64,
    pub pending_approvals: AtomicU64,
    pub swarm_agents_active: AtomicU64,
    pub cpu_load_percent: AtomicU64, // scaled by 100 (e.g., 1234 = 12.34%)
    pub memory_used_mb: AtomicU64,
    pub disk_used_gb: AtomicU64,

    // Histogram buckets (simplified as counters for duration ranges)
    pub cmd_duration_under_1s: AtomicU64,
    pub cmd_duration_1s_to_5s: AtomicU64,
    pub cmd_duration_5s_to_30s: AtomicU64,
    pub cmd_duration_over_30s: AtomicU64,

    // Metadata
    pub version: RwLock<String>,
    pub last_scrape: RwLock<String>,
}

impl MetricsRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn record_command(&self, duration_secs: f64) {
        self.commands_executed.fetch_add(1, Ordering::Relaxed);
        if duration_secs < 1.0 {
            self.cmd_duration_under_1s.fetch_add(1, Ordering::Relaxed);
        } else if duration_secs < 5.0 {
            self.cmd_duration_1s_to_5s.fetch_add(1, Ordering::Relaxed);
        } else if duration_secs < 30.0 {
            self.cmd_duration_5s_to_30s.fetch_add(1, Ordering::Relaxed);
        } else {
            self.cmd_duration_over_30s.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_finding(&self) {
        self.findings_discovered.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_prediction(&self) {
        self.predictions_generated.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_ai_query(&self, success: bool) {
        self.ai_queries_total.fetch_add(1, Ordering::Relaxed);
        if !success {
            self.ai_queries_failed.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_error(&self) {
        self.errors_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_webhook(&self, success: bool) {
        self.webhooks_dispatched.fetch_add(1, Ordering::Relaxed);
        if !success {
            self.webhooks_failed.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_alert(&self) {
        self.alerts_sent.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_patch(&self, rollback: bool) {
        if rollback {
            self.patches_rolled_back.fetch_add(1, Ordering::Relaxed);
        } else {
            self.patches_applied.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn record_dry_test(&self) {
        self.dry_tests_run.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_learning_cycle(&self) {
        self.learning_cycles.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_snapshot(&self) {
        self.snapshots_created.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_backup(&self) {
        self.backups_completed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn set_hypergraph_size(&self, nodes: usize, edges: usize) {
        self.hypergraph_nodes.store(nodes as u64, Ordering::Relaxed);
        self.hypergraph_edges.store(edges as u64, Ordering::Relaxed);
    }

    pub fn set_vault_entries(&self, count: usize) {
        self.vault_entries.store(count as u64, Ordering::Relaxed);
    }

    pub fn set_pending_approvals(&self, count: usize) {
        self.pending_approvals
            .store(count as u64, Ordering::Relaxed);
    }

    pub fn set_swarm_active(&self, count: usize) {
        self.swarm_agents_active
            .store(count as u64, Ordering::Relaxed);
    }

    pub fn set_system_vitals(&self, cpu_percent: f64, memory_mb: u64, disk_gb: u64) {
        self.cpu_load_percent
            .store((cpu_percent * 100.0) as u64, Ordering::Relaxed);
        self.memory_used_mb.store(memory_mb, Ordering::Relaxed);
        self.disk_used_gb.store(disk_gb, Ordering::Relaxed);
    }

    /// Generate Prometheus text format exposition
    pub async fn render_prometheus(&self, version: &str, uptime_secs: u64) -> String {
        let mut out = String::with_capacity(4096);
        let ts = Utc::now().to_rfc3339();
        *self.last_scrape.write().await = ts.clone();

        // HELP and TYPE lines
        macro_rules! metric {
            ($name:expr, $help:expr, $type:expr, $value:expr) => {
                out.push_str(&format!("# HELP {} {}\n", $name, $help));
                out.push_str(&format!("# TYPE {} {}\n", $name, $type));
                out.push_str(&format!("{} {}\n", $name, $value));
            };
        }

        metric!(
            "biotekengine_build_info",
            "Build metadata",
            "gauge",
            format!("1\nversion=\"{}\"", version)
        );
        metric!(
            "biotekengine_uptime_seconds",
            "Process uptime",
            "counter",
            uptime_secs
        );

        // Counters
        metric!(
            "biotekengine_commands_executed_total",
            "Total commands processed",
            "counter",
            self.commands_executed.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_findings_discovered_total",
            "Total findings discovered",
            "counter",
            self.findings_discovered.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_predictions_generated_total",
            "Total predictions generated",
            "counter",
            self.predictions_generated.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_ai_queries_total",
            "Total AI queries",
            "counter",
            self.ai_queries_total.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_ai_queries_failed_total",
            "Failed AI queries",
            "counter",
            self.ai_queries_failed.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_errors_total",
            "Total errors",
            "counter",
            self.errors_total.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_webhooks_dispatched_total",
            "Webhooks dispatched",
            "counter",
            self.webhooks_dispatched.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_webhooks_failed_total",
            "Failed webhooks",
            "counter",
            self.webhooks_failed.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_alerts_sent_total",
            "Alerts sent",
            "counter",
            self.alerts_sent.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_patches_applied_total",
            "Patches applied",
            "counter",
            self.patches_applied.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_patches_rolled_back_total",
            "Patches rolled back",
            "counter",
            self.patches_rolled_back.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_dry_tests_run_total",
            "Dry tests executed",
            "counter",
            self.dry_tests_run.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_learning_cycles_total",
            "Autonomous learning cycles",
            "counter",
            self.learning_cycles.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_snapshots_created_total",
            "Hypergraph snapshots",
            "counter",
            self.snapshots_created.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_backups_completed_total",
            "Encrypted backups",
            "counter",
            self.backups_completed.load(Ordering::Relaxed)
        );

        // Gauges
        metric!(
            "biotekengine_hypergraph_nodes",
            "Knowledge graph nodes",
            "gauge",
            self.hypergraph_nodes.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_hypergraph_edges",
            "Knowledge graph edges",
            "gauge",
            self.hypergraph_edges.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_vault_entries",
            "Audit vault entries",
            "gauge",
            self.vault_entries.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_pending_approvals",
            "Pending human approvals",
            "gauge",
            self.pending_approvals.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_swarm_agents_active",
            "Active swarm agents",
            "gauge",
            self.swarm_agents_active.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_cpu_load_percent",
            "CPU load percentage",
            "gauge",
            format!(
                "{:.2}",
                self.cpu_load_percent.load(Ordering::Relaxed) as f64 / 100.0
            )
        );
        metric!(
            "biotekengine_memory_used_mb",
            "Memory used in MB",
            "gauge",
            self.memory_used_mb.load(Ordering::Relaxed)
        );
        metric!(
            "biotekengine_disk_used_gb",
            "Disk used in GB",
            "gauge",
            self.disk_used_gb.load(Ordering::Relaxed)
        );

        // Histogram (simplified as separate counters with le labels)
        out.push_str("# HELP biotekengine_command_duration_seconds Command duration buckets\n");
        out.push_str("# TYPE biotekengine_command_duration_seconds histogram\n");
        let b1 = self.cmd_duration_under_1s.load(Ordering::Relaxed);
        let b2 = b1 + self.cmd_duration_1s_to_5s.load(Ordering::Relaxed);
        let b3 = b2 + self.cmd_duration_5s_to_30s.load(Ordering::Relaxed);
        let b4 = b3 + self.cmd_duration_over_30s.load(Ordering::Relaxed);
        out.push_str(&format!(
            "biotekengine_command_duration_seconds_bucket{{le=\"1\"}} {}\n",
            b1
        ));
        out.push_str(&format!(
            "biotekengine_command_duration_seconds_bucket{{le=\"5\"}} {}\n",
            b2
        ));
        out.push_str(&format!(
            "biotekengine_command_duration_seconds_bucket{{le=\"30\"}} {}\n",
            b3
        ));
        out.push_str(&format!(
            "biotekengine_command_duration_seconds_bucket{{le=\"+Inf\"}} {}\n",
            b4
        ));
        out.push_str(&format!(
            "biotekengine_command_duration_seconds_count {}\n",
            b4
        ));

        // Timestamp
        out.push_str(&format!("\n# Scrape timestamp: {}\n", ts));
        out
    }
}

impl MetricsExporter {
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            addr,
            registry: MetricsRegistry::new(),
            start_time: Instant::now(),
        }
    }

    pub fn registry(&self) -> Arc<MetricsRegistry> {
        self.registry.clone()
    }

    pub async fn start(&self) -> Result<()> {
        let listener = TcpListener::bind(self.addr).await?;
        info!("MetricsExporter listening on http://{}/metrics", self.addr);

        let registry = self.registry.clone();
        let start = self.start_time;
        let version = env!("CARGO_PKG_VERSION").to_string();

        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, _)) => {
                        let reg = registry.clone();
                        let ver = version.clone();
                        let st = start;
                        tokio::spawn(async move {
                            if let Err(e) = handle_connection(stream, reg, ver, st).await {
                                error!("Metrics connection error: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        error!("Metrics accept error: {}", e);
                    }
                }
            }
        });

        Ok(())
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    registry: Arc<MetricsRegistry>,
    version: String,
    start_time: Instant,
) -> Result<()> {
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf).await?;
    let req = String::from_utf8_lossy(&buf[..n]);

    let uptime = start_time.elapsed().as_secs();
    let (status, body, content_type) =
        if req.starts_with("GET /metrics") || req.starts_with("GET /metrics ") {
            let body = registry.render_prometheus(&version, uptime).await;
            ("200 OK", body, "text/plain; version=0.0.4; charset=utf-8")
        } else if req.starts_with("GET /health") {
            let body = format!(
                "{{\"status\":\"ok\",\"uptime\":{},\"version\":\"{}\"}}",
                uptime, version
            );
            ("200 OK", body, "application/json")
        } else {
            ("404 Not Found", "Not Found".to_string(), "text/plain")
        };

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        content_type,
        body.len(),
        body
    );
    stream.write_all(response.as_bytes()).await?;
    Ok(())
}
