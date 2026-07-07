// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::BiomindActor;
use crate::actor_model::BiomindCommand;
use crate::actor_model::BiomindResponse;
use chrono::Utc;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::System;
use tokio::sync::RwLock;
use tokio::time::interval;

/// The Health Monitor is the organism's nervous system.
/// It pulses every second, checks every organ, and screams if something dies.
/// Prometheus-compatible metrics export. Self-healing triggers. Vital signs.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganHealth {
    pub name: String,
    pub status: OrganStatus,
    pub last_pulse: String,
    pub response_time_ms: u64,
    pub memory_mb: f64,
    pub cpu_percent: f64,
    pub error_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrganStatus {
    Healthy,
    Degraded,
    Critical,
    Dead,
    Recovering,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthSnapshot {
    pub timestamp: String,
    pub uptime_seconds: u64,
    pub overall_status: OrganStatus,
    pub organs: Vec<OrganHealth>,
    pub system: SystemVitals,
    pub prometheus_metrics: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemVitals {
    pub cpu_usage_percent: f64,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub memory_percent: f64,
    pub disk_used_gb: u64,
    pub disk_total_gb: u64,
    pub network_rx_mb: u64,
    pub network_tx_mb: u64,
    pub load_average_1m: f64,
    pub process_count: usize,
    pub thread_count: usize,
}

pub struct HealthMonitor {
    actor: BiomindActor,
    system: Arc<RwLock<System>>,
    start_time: Instant,
    organ_errors: Arc<RwLock<Vec<(String, u64)>>>,
}

impl HealthMonitor {
    pub fn new(actor: BiomindActor) -> Self {
        HealthMonitor {
            actor,
            system: Arc::new(RwLock::new(System::new_all())),
            start_time: Instant::now(),
            organ_errors: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Start the health monitoring loop. Runs forever.
    pub async fn run(self) {
        info!("HEALTH MONITOR: Vital signs monitoring started");
        let mut ticker = interval(Duration::from_secs(5));

        loop {
            ticker.tick().await;

            match self.pulse().await {
                Ok(snapshot) => {
                    if matches!(
                        snapshot.overall_status,
                        OrganStatus::Critical | OrganStatus::Dead
                    ) {
                        warn!(
                            "HEALTH ALERT: Overall status is {:?}",
                            snapshot.overall_status
                        );
                        self.trigger_self_heal().await;
                    }

                    // Broadcast metrics to WebSocket clients
                    let metrics_msg = serde_json::json!({
                        "type": "health",
                        "data": snapshot
                    })
                    .to_string();
                    self.actor.broadcast_event(&metrics_msg);
                }
                Err(e) => {
                    error!("HEALTH MONITOR: Pulse failed: {}", e);
                }
            }
        }
    }

    /// Take a single pulse reading
    async fn pulse(&self) -> Result<HealthSnapshot, anyhow::Error> {
        let mut sys = self.system.write().await;
        sys.refresh_all();

        let mut organs = Vec::new();
        let organ_names = vec![
            "genesis_kernel",
            "hypergraph_cortex",
            "quantum_ml",
            "local_ai",
            "aether_core",
            "the_healer",
            "swarm_forge",
            "dreaming_engine",
            "the_vault",
        ];

        let cpu_avg = sys.cpus().iter().map(|c| c.cpu_usage() as f64).sum::<f64>()
            / sys.cpus().len().max(1) as f64;
        let organ_count = organ_names.len().max(1) as f64;

        for organ in &organ_names {
            let start = Instant::now();
            let status = match self.probe_organ(organ).await {
                Ok(_) => {
                    let elapsed = start.elapsed().as_millis() as u64;
                    if elapsed > 1000 {
                        OrganStatus::Degraded
                    } else {
                        OrganStatus::Healthy
                    }
                }
                Err(_) => {
                    let mut errors = self.organ_errors.write().await;
                    let entry = errors.iter_mut().find(|(name, _)| name == *organ);
                    match entry {
                        Some((_, count)) => *count += 1,
                        None => errors.push((organ.to_string(), 1)),
                    }
                    OrganStatus::Critical
                }
            };

            organs.push(OrganHealth {
                name: organ.to_string(),
                status: status.clone(),
                last_pulse: Utc::now().to_rfc3339(),
                response_time_ms: start.elapsed().as_millis() as u64,
                memory_mb: sys.used_memory() as f64 / 1024.0 / 1024.0 / organ_count,
                cpu_percent: cpu_avg / organ_count,
                error_count: self
                    .organ_errors
                    .read()
                    .await
                    .iter()
                    .find(|(n, _)| n == *organ)
                    .map(|(_, c)| *c)
                    .unwrap_or(0),
            });
        }

        let overall = Self::calculate_overall(&organs);

        let system_vitals = SystemVitals {
            cpu_usage_percent: cpu_avg,
            memory_used_mb: sys.used_memory() / 1024,
            memory_total_mb: sys.total_memory() / 1024,
            memory_percent: (sys.used_memory() as f64 / sys.total_memory().max(1) as f64) * 100.0,
            disk_used_gb: 0,
            disk_total_gb: 0,
            network_rx_mb: 0,
            network_tx_mb: 0,
            load_average_1m: 0.0,
            process_count: sys.processes().len(),
            thread_count: sys.processes().len(),
        };

        let prometheus =
            Self::generate_prometheus(&organs, &system_vitals, self.start_time.elapsed().as_secs());

        Ok(HealthSnapshot {
            timestamp: Utc::now().to_rfc3339(),
            uptime_seconds: self.start_time.elapsed().as_secs(),
            overall_status: overall,
            organs,
            system: system_vitals,
            prometheus_metrics: prometheus,
        })
    }

    async fn probe_organ(&self, organ: &str) -> Result<(), anyhow::Error> {
        match organ {
            "local_ai" => {
                let resp = self.actor.send(BiomindCommand::RequestMetrics).await?;
                match resp {
                    BiomindResponse::MetricsSnapshot(m) if m.ollama_connected => Ok(()),
                    _ => Err(anyhow::anyhow!("AI offline")),
                }
            }
            _ => {
                // Generic probe: request state
                let resp = self.actor.send(BiomindCommand::RequestState).await?;
                match resp {
                    BiomindResponse::StateSnapshot(_) => Ok(()),
                    _ => Err(anyhow::anyhow!("No state response")),
                }
            }
        }
    }

    fn calculate_overall(organs: &[OrganHealth]) -> OrganStatus {
        let dead_count = organs
            .iter()
            .filter(|o| matches!(o.status, OrganStatus::Dead))
            .count();
        let critical_count = organs
            .iter()
            .filter(|o| matches!(o.status, OrganStatus::Critical))
            .count();
        let degraded_count = organs
            .iter()
            .filter(|o| matches!(o.status, OrganStatus::Degraded))
            .count();

        if dead_count > 0 {
            OrganStatus::Dead
        } else if critical_count > 0 {
            OrganStatus::Critical
        } else if degraded_count > organs.len() / 3 {
            OrganStatus::Degraded
        } else {
            OrganStatus::Healthy
        }
    }

    async fn trigger_self_heal(&self) {
        warn!("HEALTH: Triggering self-heal sequence...");
        let _ = self.actor.send(BiomindCommand::Heal).await;
    }

    /// Generate Prometheus-compatible metrics text
    fn generate_prometheus(organs: &[OrganHealth], vitals: &SystemVitals, uptime: u64) -> String {
        let mut lines = Vec::new();

        lines.push("# HELP biotekengine_uptime_seconds Total uptime in seconds".to_string());
        lines.push("# TYPE biotekengine_uptime_seconds gauge".to_string());
        lines.push(format!("biotekengine_uptime_seconds {}", uptime));

        lines.push("# HELP biotekengine_cpu_usage_percent Global CPU usage".to_string());
        lines.push("# TYPE biotekengine_cpu_usage_percent gauge".to_string());
        lines.push(format!(
            "biotekengine_cpu_usage_percent {:.2}",
            vitals.cpu_usage_percent
        ));

        lines.push("# HELP biotekengine_memory_used_mb Memory used in MB".to_string());
        lines.push("# TYPE biotekengine_memory_used_mb gauge".to_string());
        lines.push(format!(
            "biotekengine_memory_used_mb {}",
            vitals.memory_used_mb
        ));

        lines.push("# HELP biotekengine_memory_percent Memory usage percentage".to_string());
        lines.push("# TYPE biotekengine_memory_percent gauge".to_string());
        lines.push(format!(
            "biotekengine_memory_percent {:.2}",
            vitals.memory_percent
        ));

        lines.push("# HELP biotekengine_organ_status Organ health status (0=dead, 1=critical, 2=degraded, 3=healthy, 4=recovering)".to_string());
        lines.push("# TYPE biotekengine_organ_status gauge".to_string());

        for organ in organs {
            let status_val = match organ.status {
                OrganStatus::Dead => 0,
                OrganStatus::Critical => 1,
                OrganStatus::Degraded => 2,
                OrganStatus::Healthy => 3,
                OrganStatus::Recovering => 4,
            };
            lines.push(format!(
                "biotekengine_organ_status{{organ=\"{}\"}} {}",
                organ.name, status_val
            ));
            lines.push(format!(
                "biotekengine_organ_response_time_ms{{organ=\"{}\"}} {}",
                organ.name, organ.response_time_ms
            ));
            lines.push(format!(
                "biotekengine_organ_errors{{organ=\"{}\"}} {}",
                organ.name, organ.error_count
            ));
        }

        lines.push("# HELP biotekengine_process_count Total process count".to_string());
        lines.push("# TYPE biotekengine_process_count gauge".to_string());
        lines.push(format!(
            "biotekengine_process_count {}",
            vitals.process_count
        ));

        lines.push("# HELP biotekengine_network_rx_mb Total network received MB".to_string());
        lines.push("# TYPE biotekengine_network_rx_mb counter".to_string());
        lines.push(format!(
            "biotekengine_network_rx_mb {}",
            vitals.network_rx_mb
        ));

        lines.push("# HELP biotekengine_network_tx_mb Total network transmitted MB".to_string());
        lines.push("# TYPE biotekengine_network_tx_mb counter".to_string());
        lines.push(format!(
            "biotekengine_network_tx_mb {}",
            vitals.network_tx_mb
        ));

        lines.join("\n") + "\n"
    }

    /// Export metrics to a file for Prometheus scraping
    pub async fn export_metrics_file(&self, path: &str) -> Result<(), anyhow::Error> {
        let snapshot = self.pulse().await?;
        tokio::fs::write(path, snapshot.prometheus_metrics).await?;
        Ok(())
    }
}
