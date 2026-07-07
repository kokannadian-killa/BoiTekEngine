// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::{anyhow, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::Utc;
use log::{debug, error, info, warn};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{sleep, timeout};

/// Events that can trigger webhooks across the nervous system.
#[derive(Debug, Clone)]
pub enum WebhookEvent {
    FindingDiscovered {
        finding_id: String,
        target: String,
        severity: String,
        title: String,
        description: String,
        confidence: f64,
    },
    PredictionGenerated {
        prediction_id: String,
        technique: String,
        target: String,
        confidence: f64,
        description: String,
    },
    PatchApplied {
        patch_id: String,
        target: String,
        status: String,
        rollback_available: bool,
    },
    PatchRolledBack {
        patch_id: String,
        reason: String,
    },
    ApprovalRequired {
        approval_id: String,
        action: String,
        risk_level: String,
        requested_by: String,
    },
    ApprovalResolved {
        approval_id: String,
        approved: bool,
        resolved_by: String,
    },
    SystemAlert {
        level: AlertLevel,
        component: String,
        message: String,
        metric_value: Option<f64>,
    },
    LearningCycleComplete {
        cycle_id: String,
        patterns_learned: usize,
        predictions_generated: usize,
    },
    BackupComplete {
        backup_id: String,
        size_mb: u64,
        integrity_hash: String,
    },
    SnapshotCreated {
        snapshot_id: String,
        node_count: usize,
        edge_count: usize,
    },
}

#[derive(Debug, Clone)]
pub enum AlertLevel {
    Info,
    Warning,
    Critical,
}

impl AlertLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertLevel::Info => "info",
            AlertLevel::Warning => "warning",
            AlertLevel::Critical => "critical",
        }
    }
}

/// A configured webhook endpoint with retry and circuit breaker logic.
#[derive(Debug, Clone)]
pub struct WebhookEndpoint {
    pub name: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub event_filter: Vec<String>, // "finding_discovered", "system_alert", etc. or ["*"] for all
    pub retry_count: u32,
    pub timeout_secs: u64,
    pub circuit_state: Arc<RwLock<CircuitState>>,
    pub failure_count: Arc<AtomicU64>,
    pub success_count: Arc<AtomicU64>,
}

#[derive(Debug, Clone)]
pub enum CircuitState {
    Closed,   // Normal operation
    Open,     // Failing, rejecting requests
    HalfOpen, // Testing if recovered
}

impl WebhookEndpoint {
    pub fn new(name: &str, url: &str, event_filter: Vec<String>) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        headers.insert(
            "User-Agent".to_string(),
            "BIOTEKENGINE-Webhook/1.0.0".to_string(),
        );
        Self {
            name: name.to_string(),
            url: url.to_string(),
            headers,
            event_filter,
            retry_count: 3,
            timeout_secs: 10,
            circuit_state: Arc::new(RwLock::new(CircuitState::Closed)),
            failure_count: Arc::new(AtomicU64::new(0)),
            success_count: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn with_header(mut self, key: &str, value: &str) -> Self {
        self.headers.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_auth_token(mut self, token: &str) -> Self {
        self.headers
            .insert("Authorization".to_string(), format!("Bearer {}", token));
        self
    }

    pub fn with_basic_auth(mut self, user: &str, pass: &str) -> Self {
        let creds = STANDARD.encode(format!("{}:{}", user, pass));
        self.headers
            .insert("Authorization".to_string(), format!("Basic {}", creds));
        self
    }

    pub fn accepts_event(&self, event_type: &str) -> bool {
        self.event_filter.contains(&"*".to_string())
            || self.event_filter.contains(&event_type.to_string())
    }
}

/// Jira webhook factory: creates issues for findings and alerts.
pub fn jira_endpoint(base_url: &str, project_key: &str, auth_token: &str) -> WebhookEndpoint {
    let url = format!("{}/rest/api/2/issue", base_url.trim_end_matches('/'));
    WebhookEndpoint::new(
        "jira",
        &url,
        vec![
            "finding_discovered".to_string(),
            "approval_required".to_string(),
        ],
    )
    .with_auth_token(auth_token)
    .with_header("X-Project-Key", project_key)
}

/// ServiceNow webhook factory: creates incidents.
pub fn servicenow_endpoint(instance: &str, auth_token: &str) -> WebhookEndpoint {
    let url = format!(
        "https://{}.service-now.com/api/now/table/incident",
        instance
    );
    WebhookEndpoint::new(
        "servicenow",
        &url,
        vec!["finding_discovered".to_string(), "system_alert".to_string()],
    )
    .with_auth_token(auth_token)
}

/// Slack webhook factory: posts to channels.
pub fn slack_endpoint(webhook_url: &str) -> WebhookEndpoint {
    WebhookEndpoint::new("slack", webhook_url, vec!["*".to_string()])
}

/// Generic JSON webhook.
pub fn generic_endpoint(name: &str, url: &str, secret: &str) -> WebhookEndpoint {
    WebhookEndpoint::new(name, url, vec!["*".to_string()])
        .with_header("X-Biotekengine-Secret", secret)
}

/// The central webhook dispatcher with circuit breaker protection.
pub struct WebhookDispatcher {
    endpoints: Arc<RwLock<Vec<WebhookEndpoint>>>,
    event_tx: mpsc::Sender<WebhookEvent>,
    event_rx: Arc<RwLock<mpsc::Receiver<WebhookEvent>>>,
    dispatch_count: Arc<AtomicU64>,
}

impl WebhookDispatcher {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel(1000);
        Self {
            endpoints: Arc::new(RwLock::new(Vec::new())),
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(rx)),
            dispatch_count: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn add_endpoint(&self, endpoint: WebhookEndpoint) {
        info!(
            "Webhook endpoint registered: {} -> {}",
            endpoint.name, endpoint.url
        );
        self.endpoints.write().await.push(endpoint);
    }

    pub fn sender(&self) -> mpsc::Sender<WebhookEvent> {
        self.event_tx.clone()
    }

    pub async fn dispatch(&self, event: WebhookEvent) -> Result<()> {
        self.event_tx
            .send(event)
            .await
            .map_err(|e| anyhow!("Webhook channel closed: {}", e))
    }

    pub async fn start_processor(&self) {
        let rx = self.event_rx.clone();
        let endpoints = self.endpoints.clone();
        let count = self.dispatch_count.clone();

        tokio::spawn(async move {
            let mut rx = rx.write().await;
            while let Some(event) = rx.recv().await {
                let event_type = event_type_string(&event);
                let payload = serialize_event(&event);
                let eps = endpoints.read().await.clone();

                for ep in eps {
                    let event_type = event_type.clone();
                    if !ep.accepts_event(&event_type) {
                        continue;
                    }
                    let payload = payload.clone();
                    let count = count.clone();
                    tokio::spawn(async move {
                        match execute_webhook(&ep, &payload).await {
                            Ok(_) => {
                                ep.success_count.fetch_add(1, Ordering::Relaxed);
                                debug!("Webhook {} succeeded for {}", ep.name, event_type);
                            }
                            Err(e) => {
                                let fails = ep.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
                                error!("Webhook {} failed ({} failures): {}", ep.name, fails, e);
                                if fails >= 5 {
                                    let mut state = ep.circuit_state.write().await;
                                    *state = CircuitState::Open;
                                    warn!("Circuit breaker OPEN for webhook {}", ep.name);
                                }
                            }
                        }
                        count.fetch_add(1, Ordering::Relaxed);
                    });
                }
            }
        });
    }

    pub async fn status(&self) -> Vec<WebhookStatus> {
        let eps = self.endpoints.read().await;
        let mut statuses = Vec::new();
        for ep in eps.iter() {
            let state = ep.circuit_state.read().await.clone();
            statuses.push(WebhookStatus {
                name: ep.name.clone(),
                url: ep.url.clone(),
                circuit: format!("{:?}", state),
                successes: ep.success_count.load(Ordering::Relaxed),
                failures: ep.failure_count.load(Ordering::Relaxed),
            });
        }
        statuses
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WebhookStatus {
    pub name: String,
    pub url: String,
    pub circuit: String,
    pub successes: u64,
    pub failures: u64,
}

fn event_type_string(event: &WebhookEvent) -> String {
    match event {
        WebhookEvent::FindingDiscovered { .. } => "finding_discovered",
        WebhookEvent::PredictionGenerated { .. } => "prediction_generated",
        WebhookEvent::PatchApplied { .. } => "patch_applied",
        WebhookEvent::PatchRolledBack { .. } => "patch_rolled_back",
        WebhookEvent::ApprovalRequired { .. } => "approval_required",
        WebhookEvent::ApprovalResolved { .. } => "approval_resolved",
        WebhookEvent::SystemAlert { .. } => "system_alert",
        WebhookEvent::LearningCycleComplete { .. } => "learning_cycle_complete",
        WebhookEvent::BackupComplete { .. } => "backup_complete",
        WebhookEvent::SnapshotCreated { .. } => "snapshot_created",
    }
    .to_string()
}

fn serialize_event(event: &WebhookEvent) -> serde_json::Value {
    match event {
        WebhookEvent::FindingDiscovered {
            finding_id,
            target,
            severity,
            title,
            description,
            confidence,
        } => json!({
            "event": "finding_discovered",
            "timestamp": Utc::now().to_rfc3339(),
            "finding_id": finding_id,
            "target": target,
            "severity": severity,
            "title": title,
            "description": description,
            "confidence": confidence,
        }),
        WebhookEvent::PredictionGenerated {
            prediction_id,
            technique,
            target,
            confidence,
            description,
        } => json!({
            "event": "prediction_generated",
            "timestamp": Utc::now().to_rfc3339(),
            "prediction_id": prediction_id,
            "technique": technique,
            "target": target,
            "confidence": confidence,
            "description": description,
        }),
        WebhookEvent::PatchApplied {
            patch_id,
            target,
            status,
            rollback_available,
        } => json!({
            "event": "patch_applied",
            "timestamp": Utc::now().to_rfc3339(),
            "patch_id": patch_id,
            "target": target,
            "status": status,
            "rollback_available": rollback_available,
        }),
        WebhookEvent::PatchRolledBack { patch_id, reason } => json!({
            "event": "patch_rolled_back",
            "timestamp": Utc::now().to_rfc3339(),
            "patch_id": patch_id,
            "reason": reason,
        }),
        WebhookEvent::ApprovalRequired {
            approval_id,
            action,
            risk_level,
            requested_by,
        } => json!({
            "event": "approval_required",
            "timestamp": Utc::now().to_rfc3339(),
            "approval_id": approval_id,
            "action": action,
            "risk_level": risk_level,
            "requested_by": requested_by,
        }),
        WebhookEvent::ApprovalResolved {
            approval_id,
            approved,
            resolved_by,
        } => json!({
            "event": "approval_resolved",
            "timestamp": Utc::now().to_rfc3339(),
            "approval_id": approval_id,
            "approved": approved,
            "resolved_by": resolved_by,
        }),
        WebhookEvent::SystemAlert {
            level,
            component,
            message,
            metric_value,
        } => json!({
            "event": "system_alert",
            "timestamp": Utc::now().to_rfc3339(),
            "level": level.as_str(),
            "component": component,
            "message": message,
            "metric_value": metric_value,
        }),
        WebhookEvent::LearningCycleComplete {
            cycle_id,
            patterns_learned,
            predictions_generated,
        } => json!({
            "event": "learning_cycle_complete",
            "timestamp": Utc::now().to_rfc3339(),
            "cycle_id": cycle_id,
            "patterns_learned": patterns_learned,
            "predictions_generated": predictions_generated,
        }),
        WebhookEvent::BackupComplete {
            backup_id,
            size_mb,
            integrity_hash,
        } => json!({
            "event": "backup_complete",
            "timestamp": Utc::now().to_rfc3339(),
            "backup_id": backup_id,
            "size_mb": size_mb,
            "integrity_hash": integrity_hash,
        }),
        WebhookEvent::SnapshotCreated {
            snapshot_id,
            node_count,
            edge_count,
        } => json!({
            "event": "snapshot_created",
            "timestamp": Utc::now().to_rfc3339(),
            "snapshot_id": snapshot_id,
            "node_count": node_count,
            "edge_count": edge_count,
        }),
    }
}

async fn execute_webhook(endpoint: &WebhookEndpoint, payload: &serde_json::Value) -> Result<()> {
    // Check circuit breaker
    {
        let state = endpoint.circuit_state.read().await;
        match *state {
            CircuitState::Open => {
                return Err(anyhow!("Circuit breaker OPEN for {}", endpoint.name));
            }
            CircuitState::HalfOpen => {
                // Allow one test request through
            }
            CircuitState::Closed => {}
        }
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(endpoint.timeout_secs))
        .build()?;

    let mut req = client.post(&endpoint.url).json(payload);
    for (k, v) in &endpoint.headers {
        req = req.header(k, v);
    }

    let response = req.send().await?;
    let status = response.status();

    if status.is_success() {
        // On success, reset circuit breaker if it was half-open
        let mut state = endpoint.circuit_state.write().await;
        if matches!(*state, CircuitState::HalfOpen) {
            *state = CircuitState::Closed;
            info!("Circuit breaker CLOSED for webhook {}", endpoint.name);
        }
        Ok(())
    } else {
        let body = response.text().await.unwrap_or_default();
        Err(anyhow!("HTTP {}: {}", status, body))
    }
}
