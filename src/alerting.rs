// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::{anyhow, Result};
use chrono::Utc;
use lettre::message::{Message, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::AsyncSmtpTransport;
use lettre::AsyncTransport;
use lettre::Tokio1Executor;
use log::{debug, error, info, warn};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::{interval, sleep};

/// Severity levels for alerting. Critical = wake people up.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlertSeverity {
    Info,     // Daily digest, no urgency
    Warning,  // Anomaly detected, investigate within 24h
    Critical, // Immediate response required — page the on-call
}

impl AlertSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlertSeverity::Info => "INFO",
            AlertSeverity::Warning => "WARNING",
            AlertSeverity::Critical => "CRITICAL",
        }
    }

    pub fn emoji(&self) -> &'static str {
        match self {
            AlertSeverity::Info => "🔵",
            AlertSeverity::Warning => "🟡",
            AlertSeverity::Critical => "🔴",
        }
    }
}

/// An alert that needs to be delivered across channels.
#[derive(Debug, Clone)]
pub struct Alert {
    pub id: String,
    pub severity: AlertSeverity,
    pub component: String,
    pub title: String,
    pub body: String,
    pub timestamp: String,
    pub metadata: HashMap<String, String>,
}

impl Alert {
    pub fn new(severity: AlertSeverity, component: &str, title: &str, body: &str) -> Self {
        Self {
            id: format!("alert-{}", uuid::Uuid::new_v4()),
            severity,
            component: component.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            metadata: HashMap::new(),
        }
    }

    pub fn with_metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }
}

/// SMTP configuration for email alerting.
#[derive(Debug, Clone)]
pub struct SmtpConfig {
    pub server: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_address: String,
    pub from_name: String,
    pub use_tls: bool,
}

/// SMS configuration via generic HTTP API (Twilio-compatible).
#[derive(Debug, Clone)]
pub struct SmsConfig {
    pub api_url: String, // e.g., https://api.twilio.com/2010-04-01/Accounts/XXX/Messages.json
    pub account_sid: String,
    pub auth_token: String,
    pub from_number: String,
}

/// Alert routing rules: which severity goes to which channels.
#[derive(Debug, Clone)]
pub struct AlertRouting {
    pub email_recipients: Vec<String>,
    pub sms_recipients: Vec<String>,
    pub min_severity_email: AlertSeverity,
    pub min_severity_sms: AlertSeverity,
    pub rate_limit_secs: u64, // Minimum seconds between identical alerts
}

impl Default for AlertRouting {
    fn default() -> Self {
        Self {
            email_recipients: Vec::new(),
            sms_recipients: Vec::new(),
            min_severity_email: AlertSeverity::Warning,
            min_severity_sms: AlertSeverity::Critical,
            rate_limit_secs: 300,
        }
    }
}

/// The central alerting nervous system.
pub struct AlertingSystem {
    smtp_config: Option<SmtpConfig>,
    sms_config: Option<SmsConfig>,
    routing: AlertRouting,
    history: Arc<RwLock<Vec<Alert>>>,
    sent_count: Arc<AtomicU64>,
    failed_count: Arc<AtomicU64>,
    rate_limit_cache: Arc<RwLock<HashMap<String, chrono::DateTime<Utc>>>>,
}

impl AlertingSystem {
    pub fn new(routing: AlertRouting) -> Self {
        Self {
            smtp_config: None,
            sms_config: None,
            routing,
            history: Arc::new(RwLock::new(Vec::new())),
            sent_count: Arc::new(AtomicU64::new(0)),
            failed_count: Arc::new(AtomicU64::new(0)),
            rate_limit_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn with_smtp(mut self, config: SmtpConfig) -> Self {
        self.smtp_config = Some(config);
        self
    }

    pub fn with_sms(mut self, config: SmsConfig) -> Self {
        self.sms_config = Some(config);
        self
    }

    /// Send an alert across all configured channels respecting severity thresholds.
    pub async fn send(&self, alert: Alert) -> Result<()> {
        // Rate limiting: check if identical alert was sent recently
        let cache_key = format!(
            "{}:{}:{}",
            alert.component,
            alert.severity.as_str(),
            alert.title
        );
        {
            let cache = self.rate_limit_cache.read().await;
            if let Some(last_sent) = cache.get(&cache_key) {
                let elapsed = Utc::now().signed_duration_since(*last_sent);
                if elapsed.num_seconds() < self.routing.rate_limit_secs as i64 {
                    debug!("Alert rate-limited: {}", alert.title);
                    return Ok(());
                }
            }
        }

        // Store in history
        self.history.write().await.push(alert.clone());

        let mut errors = Vec::new();

        // Email channel
        if self.should_send_email(&alert.severity) {
            if let Err(e) = self.send_email(&alert).await {
                error!("Email alert failed: {}", e);
                errors.push(format!("email:{}", e));
            } else {
                self.sent_count.fetch_add(1, Ordering::Relaxed);
            }
        }

        // SMS channel
        if self.should_send_sms(&alert.severity) {
            if let Err(e) = self.send_sms(&alert).await {
                error!("SMS alert failed: {}", e);
                errors.push(format!("sms:{}", e));
            } else {
                self.sent_count.fetch_add(1, Ordering::Relaxed);
            }
        }

        // Update rate limit cache
        {
            let mut cache = self.rate_limit_cache.write().await;
            cache.insert(cache_key, Utc::now());
        }

        if !errors.is_empty() {
            self.failed_count
                .fetch_add(errors.len() as u64, Ordering::Relaxed);
            return Err(anyhow!("Alert delivery failed: {}", errors.join(", ")));
        }

        info!(
            "Alert dispatched: [{}] {} — {}",
            alert.severity.as_str(),
            alert.component,
            alert.title
        );
        Ok(())
    }

    fn should_send_email(&self, severity: &AlertSeverity) -> bool {
        self.smtp_config.is_some()
            && self.severity_rank(severity) >= self.severity_rank(&self.routing.min_severity_email)
    }

    fn should_send_sms(&self, severity: &AlertSeverity) -> bool {
        self.sms_config.is_some()
            && self.severity_rank(severity) >= self.severity_rank(&self.routing.min_severity_sms)
    }

    fn severity_rank(&self, severity: &AlertSeverity) -> u8 {
        match severity {
            AlertSeverity::Info => 0,
            AlertSeverity::Warning => 1,
            AlertSeverity::Critical => 2,
        }
    }

    async fn send_email(&self, alert: &Alert) -> Result<()> {
        let cfg = self
            .smtp_config
            .as_ref()
            .ok_or_else(|| anyhow!("SMTP not configured"))?;

        let subject = format!(
            "{} [{}] {} — {}",
            alert.severity.emoji(),
            alert.severity.as_str(),
            alert.component,
            alert.title
        );

        let body_html = format!(
            r#"
<!DOCTYPE html>
<html>
<head><style>
body {{ font-family: 'Segoe UI', monospace; background: #0a0a0f; color: #e0e0e0; padding: 20px; }}
.header {{ padding: 20px; border-radius: 4px; font-size: 24px; font-weight: bold; }}
.critical {{ background: #2d0008; border-left: 4px solid #ff0033; color: #ff0033; }}
.warning {{ background: #2d1a00; border-left: 4px solid #ffaa00; color: #ffaa00; }}
.info {{ background: #001a2d; border-left: 4px solid #00f0ff; color: #00f0ff; }}
.body {{ background: #15151f; padding: 20px; margin-top: 10px; border-radius: 4px; }}
.footer {{ margin-top: 20px; font-size: 10px; color: #445566; }}
</style></head>
<body>
<div class="header {}">{} {}</div>
<div class="body">
<h3>{}</h3>
<p>{}</p>
<p><strong>Component:</strong> {}</p>
<p><strong>Timestamp:</strong> {}</p>
<p><strong>Alert ID:</strong> {}</p>
</div>
<div class="footer">
BIOTEKENGINE Autonomous Security Platform v1.0.0-OMEGA<br>
PROPRIETARY & CONFIDENTIAL — AUTHORIZED USE ONLY<br>
This alert was generated automatically by the organism's nervous system.
</div>
</body>
</html>
"#,
            alert.severity.as_str().to_lowercase(),
            alert.severity.emoji(),
            subject,
            alert.title,
            alert.body.replace("\n", "<br>"),
            alert.component,
            alert.timestamp,
            alert.id
        );

        let email = Message::builder()
            .from(format!("{} <{}>", cfg.from_name, cfg.from_address).parse()?)
            .to(cfg.from_address.parse()?) // In production, iterate routing.email_recipients
            .subject(&subject)
            .multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::plain(format!(
                        "{}\n\n{}",
                        alert.title, alert.body
                    )))
                    .singlepart(SinglePart::html(body_html)),
            )?;

        let creds = Credentials::new(cfg.username.clone(), cfg.password.clone());
        let transport = if cfg.use_tls {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.server)?
                .credentials(creds)
                .port(cfg.port)
                .build()
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&cfg.server)
                .credentials(creds)
                .port(cfg.port)
                .build()
        };

        transport.send(email).await?;
        Ok(())
    }

    async fn send_sms(&self, alert: &Alert) -> Result<()> {
        let cfg = self
            .sms_config
            .as_ref()
            .ok_or_else(|| anyhow!("SMS not configured"))?;

        let body = format!(
            "{} [{}] {}: {} — {}",
            alert.severity.emoji(),
            alert.severity.as_str(),
            alert.component,
            alert.title,
            alert.id.split('-').last().unwrap_or(""),
        );

        let client = reqwest::Client::new();
        for recipient in &self.routing.sms_recipients {
            let params = json!({
                "To": recipient,
                "From": cfg.from_number,
                "Body": body,
            });

            let resp = client
                .post(&cfg.api_url)
                .basic_auth(&cfg.account_sid, Some(&cfg.auth_token))
                .form(&params)
                .send()
                .await?;

            if !resp.status().is_success() {
                return Err(anyhow!("SMS API error: {}", resp.text().await?));
            }
        }
        Ok(())
    }

    pub async fn history(&self, limit: usize) -> Vec<Alert> {
        let hist = self.history.read().await;
        hist.iter().rev().take(limit).cloned().collect()
    }

    pub async fn stats(&self) -> AlertStats {
        AlertStats {
            sent: self.sent_count.load(Ordering::Relaxed),
            failed: self.failed_count.load(Ordering::Relaxed),
            history_size: self.history.read().await.len(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AlertStats {
    pub sent: u64,
    pub failed: u64,
    pub history_size: usize,
}
