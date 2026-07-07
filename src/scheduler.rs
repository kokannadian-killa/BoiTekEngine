// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::{anyhow, Result};
use chrono::{DateTime, Local, Utc};
use cron::Schedule;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, sleep, Instant};
use uuid::Uuid;

/// Types of scheduled jobs that keep the organism alive while you sleep.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobType {
    AutonomousLearning, // Run learning cycle: ingest feeds, update taxonomy, generate predictions
    HealthCheck,        // Probe all organs, dispatch heal if needed
    Backup,             // Encrypted snapshot of vault + hypergraph
    ReportGeneration,   // Auto-generate weekly security intelligence report
    ProspectScan,       // Scan for potential clients matching knowledge patterns
    MetricsExport,      // Push metrics to Prometheus/Grafana
    WebhookRetry,       // Retry failed webhook deliveries
    IndexMaintenance,   // Rebuild search index, prune old entries
    SnapshotAuto,       // Auto-snapshot hypergraph for time-travel
    DryTestBatch,       // Run all dry tests against dummy environments
    PurgeOldData,       // Clean old audit logs, expired predictions
}

impl JobType {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobType::AutonomousLearning => "autonomous_learning",
            JobType::HealthCheck => "health_check",
            JobType::Backup => "backup",
            JobType::ReportGeneration => "report_generation",
            JobType::ProspectScan => "prospect_scan",
            JobType::MetricsExport => "metrics_export",
            JobType::WebhookRetry => "webhook_retry",
            JobType::IndexMaintenance => "index_maintenance",
            JobType::SnapshotAuto => "snapshot_auto",
            JobType::DryTestBatch => "dry_test_batch",
            JobType::PurgeOldData => "purge_old_data",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            JobType::AutonomousLearning => {
                "Ingest threat feeds, update knowledge taxonomy, generate cross-domain predictions"
            }
            JobType::HealthCheck => {
                "Probe all organism organs and dispatch self-healing if degradation detected"
            }
            JobType::Backup => "Create encrypted snapshot of vault, hypergraph, and search index",
            JobType::ReportGeneration => {
                "Compile weekly security intelligence report from findings and predictions"
            }
            JobType::ProspectScan => {
                "Identify potential clients matching anonymized vulnerability patterns"
            }
            JobType::MetricsExport => "Push Prometheus-compatible metrics to configured endpoints",
            JobType::WebhookRetry => "Attempt redelivery of failed webhook dispatches",
            JobType::IndexMaintenance => "Rebuild inverted search index and prune stale entries",
            JobType::SnapshotAuto => "Capture hypergraph state for time-travel capability",
            JobType::DryTestBatch => {
                "Execute all dry tests against dummy environments to expand knowledge"
            }
            JobType::PurgeOldData => {
                "Remove expired audit logs, old predictions, and stale cache entries"
            }
        }
    }
}

/// A scheduled job with cron expression, priority, and execution history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub job_type: JobType,
    pub name: String,
    pub cron_expr: String, // e.g., "0 */6 * * * *" = every 6 hours
    pub priority: u8,      // 1-10, lower = higher priority
    pub enabled: bool,
    pub last_run: Option<String>,
    pub last_status: Option<String>, // "ok", "error", "skipped"
    pub run_count: u64,
    pub error_count: u64,
    pub created_at: String,
}

impl ScheduledJob {
    pub fn new(job_type: JobType, name: &str, cron_expr: &str, priority: u8) -> Self {
        Self {
            id: format!("job-{}", Uuid::new_v4()),
            job_type,
            name: name.to_string(),
            cron_expr: cron_expr.to_string(),
            priority,
            enabled: true,
            last_run: None,
            last_status: None,
            run_count: 0,
            error_count: 0,
            created_at: Utc::now().to_rfc3339(),
        }
    }

    pub fn next_run(&self) -> Option<DateTime<Utc>> {
        let schedule: Schedule = self.cron_expr.parse().ok()?;
        schedule.upcoming(Utc).next()
    }
}

/// Execution result from a job handler.
#[derive(Debug, Clone, serde::Serialize)]
pub struct JobResult {
    pub job_id: String,
    pub success: bool,
    pub message: String,
    pub duration_ms: u64,
}

/// The organism's circadian rhythm — a cron-like scheduler that never sleeps.
pub struct Scheduler {
    jobs: Arc<RwLock<Vec<ScheduledJob>>>,
    job_tx: mpsc::Sender<ScheduledJob>,
    job_rx: Arc<RwLock<mpsc::Receiver<ScheduledJob>>>,
    results: Arc<RwLock<Vec<JobResult>>>,
    total_executed: Arc<AtomicU64>,
    total_failed: Arc<AtomicU64>,
    running: Arc<RwLock<bool>>,
}

impl Scheduler {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel(100);
        Self {
            jobs: Arc::new(RwLock::new(Vec::new())),
            job_tx: tx,
            job_rx: Arc::new(RwLock::new(rx)),
            results: Arc::new(RwLock::new(Vec::new())),
            total_executed: Arc::new(AtomicU64::new(0)),
            total_failed: Arc::new(AtomicU64::new(0)),
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// Register default jobs that keep the organism alive.
    pub async fn register_defaults(&self) {
        let defaults = vec![
            ScheduledJob::new(
                JobType::AutonomousLearning,
                "Threat Intelligence Ingestion",
                "0 0 */6 * * * *",
                1,
            ), // Every 6 hours
            ScheduledJob::new(
                JobType::HealthCheck,
                "Organism Vitals Scan",
                "0 */30 * * * * *",
                2,
            ), // Every 30 min
            ScheduledJob::new(JobType::Backup, "Encrypted Backup", "0 0 2 * * * *", 3), // Daily at 2am
            ScheduledJob::new(
                JobType::ReportGeneration,
                "Weekly Intelligence Report",
                "0 0 9 * * 1 *",
                4,
            ), // Mondays 9am
            ScheduledJob::new(
                JobType::ProspectScan,
                "Client Prospecting",
                "0 0 12 * * 3 *",
                5,
            ), // Wednesdays noon
            ScheduledJob::new(JobType::MetricsExport, "Metrics Push", "0 */5 * * * * *", 6), // Every 5 min
            ScheduledJob::new(
                JobType::WebhookRetry,
                "Webhook Redelivery",
                "0 */15 * * * * *",
                7,
            ), // Every 15 min
            ScheduledJob::new(
                JobType::IndexMaintenance,
                "Search Index Rebuild",
                "0 0 4 * * * *",
                8,
            ), // Daily at 4am
            ScheduledJob::new(
                JobType::SnapshotAuto,
                "Hypergraph Snapshot",
                "0 0 * * * * *",
                9,
            ), // Hourly
            ScheduledJob::new(
                JobType::DryTestBatch,
                "Autonomous Dry Testing",
                "0 0 */8 * * * *",
                10,
            ), // Every 8 hours
            ScheduledJob::new(
                JobType::PurgeOldData,
                "Data Lifecycle Cleanup",
                "0 0 3 * * 0 *",
                11,
            ), // Sundays 3am
        ];

        let mut jobs = self.jobs.write().await;
        for job in defaults {
            info!("Scheduled job registered: {} ({})", job.name, job.cron_expr);
            jobs.push(job);
        }
    }

    pub async fn add_job(&self, job: ScheduledJob) {
        self.jobs.write().await.push(job);
    }

    pub async fn remove_job(&self, job_id: &str) -> bool {
        let mut jobs = self.jobs.write().await;
        let len = jobs.len();
        jobs.retain(|j| j.id != job_id);
        len != jobs.len()
    }

    pub async fn enable_job(&self, job_id: &str, enabled: bool) -> bool {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.enabled = enabled;
            return true;
        }
        false
    }

    /// Start the scheduler loop. This runs forever until stop() is called.
    pub async fn start<F>(&self, mut handler: F) -> Result<()>
    where
        F: FnMut(ScheduledJob) -> tokio::task::JoinHandle<JobResult> + Send + 'static,
    {
        *self.running.write().await = true;
        let running = self.running.clone();
        let jobs = self.jobs.clone();
        let results = self.results.clone();
        let total_exec = self.total_executed.clone();
        let total_fail = self.total_failed.clone();

        info!("Scheduler circadian rhythm activated. Organism will learn while you sleep.");

        tokio::spawn(async move {
            let mut next_wake = interval(Duration::from_secs(30)); // Check every 30 seconds

            while *running.read().await {
                next_wake.tick().await;
                let now = Utc::now();
                let mut jobs_guard = jobs.write().await;

                for job in jobs_guard.iter_mut().filter(|j| j.enabled) {
                    if let Some(next) = job.next_run() {
                        let until_next = next.signed_duration_since(now);
                        if until_next.num_seconds() <= 0 && until_next.num_seconds() > -60 {
                            // Job is due (within last 60 seconds)
                            job.last_run = Some(now.to_rfc3339());
                            job.run_count += 1;

                            let job_clone = job.clone();
                            let results_clone = results.clone();
                            let total_exec_clone = total_exec.clone();
                            let total_fail_clone = total_fail.clone();

                            let handle = handler(job_clone.clone());
                            tokio::spawn(async move {
                                let start = Instant::now();
                                match tokio::time::timeout(Duration::from_secs(300), handle).await {
                                    Ok(Ok(result)) => {
                                        let duration = start.elapsed().as_millis() as u64;
                                        let success = result.success;
                                        let mut results = results_clone.write().await;
                                        results.push(JobResult {
                                            job_id: job_clone.id,
                                            success,
                                            message: result.message,
                                            duration_ms: duration,
                                        });
                                        if results.len() > 1000 {
                                            results.remove(0);
                                        }

                                        total_exec_clone.fetch_add(1, Ordering::Relaxed);
                                        if !success {
                                            total_fail_clone.fetch_add(1, Ordering::Relaxed);
                                        }
                                        info!(
                                            "Job {} completed: {} ({}ms)",
                                            job_clone.name,
                                            if success { "OK" } else { "ERR" },
                                            duration
                                        );
                                    }
                                    Ok(Err(e)) => {
                                        error!("Job {} panicked: {}", job_clone.name, e);
                                        total_fail_clone.fetch_add(1, Ordering::Relaxed);
                                    }
                                    Err(_) => {
                                        warn!("Job {} timed out after 300s", job_clone.name);
                                        total_fail_clone.fetch_add(1, Ordering::Relaxed);
                                    }
                                }
                            });
                        }
                    }
                }
            }
        });

        Ok(())
    }

    pub async fn stop(&self) {
        *self.running.write().await = false;
        info!("Scheduler circadian rhythm suspended.");
    }

    pub async fn status(&self) -> SchedulerStatus {
        let jobs = self.jobs.read().await;
        let results = self.results.read().await;
        SchedulerStatus {
            jobs_registered: jobs.len(),
            jobs_enabled: jobs.iter().filter(|j| j.enabled).count(),
            total_executed: self.total_executed.load(Ordering::Relaxed),
            total_failed: self.total_failed.load(Ordering::Relaxed),
            recent_results: results.iter().rev().take(10).cloned().collect(),
            next_runs: jobs
                .iter()
                .filter(|j| j.enabled)
                .filter_map(|j| j.next_run().map(|dt| (j.name.clone(), dt.to_rfc3339())))
                .collect(),
        }
    }

    pub async fn list_jobs(&self) -> Vec<ScheduledJob> {
        self.jobs.read().await.clone()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SchedulerStatus {
    pub jobs_registered: usize,
    pub jobs_enabled: usize,
    pub total_executed: u64,
    pub total_failed: u64,
    pub recent_results: Vec<JobResult>,
    pub next_runs: Vec<(String, String)>,
}
