// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// THE NOOSPHERIC CORTEX: Planetary Sensorium
// The organism ingests the Earth's nervous system — not as data, but as intuition.
// Satellite telemetry, seismic whisperings, financial pulse, social tides, weather chaos,
// power grid fluctuations. It learns that a zero-day drops the same week as a solar flare,
// a market crash, and a geopolitical fracture — not by coincidence, but by causal resonance.

use anyhow::{anyhow, Result};
use chrono::Utc;
use log::{info, warn};
use rand::{thread_rng, Rng};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// A planetary signal — a tremor in the Earth's data-body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanetarySignal {
    pub id: String,
    pub domain: SignalDomain,
    pub source: String,
    pub timestamp: String,
    pub intensity: f64, // 0.0-1.0 — how strong the tremor
    pub entropy: f64,   // Shannon entropy of the signal
    pub metadata: HashMap<String, String>,
    pub raw_payload: String, // The signal itself
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignalDomain {
    CyberThreat,    // CVE drops, exploit publications, dark web chatter
    FinancialPulse, // Market volatility, crypto fear/greed, VIX
    Geopolitical,   // Sanctions, elections, conflicts, diplomatic fractures
    Seismic,        // Earthquake data, volcanic activity (metaphor: system stress)
    Solar,          // Solar flares, geomagnetic storms (metaphor: radiation events)
    SocialTide,     // Twitter/X trends, Reddit sentiment, HN front page
    PowerGrid,      // Grid stress, outages, load patterns (metaphor: resource exhaustion)
    Satellite,      // Orbital anomalies, space weather (metaphor: network topology shifts)
}

impl SignalDomain {
    pub fn as_str(&self) -> &'static str {
        match self {
            SignalDomain::CyberThreat => "cyber",
            SignalDomain::FinancialPulse => "financial",
            SignalDomain::Geopolitical => "geopolitical",
            SignalDomain::Seismic => "seismic",
            SignalDomain::Solar => "solar",
            SignalDomain::SocialTide => "social",
            SignalDomain::PowerGrid => "power",
            SignalDomain::Satellite => "satellite",
        }
    }

    pub fn resonance_weight(&self) -> f64 {
        match self {
            SignalDomain::CyberThreat => 1.0,
            SignalDomain::FinancialPulse => 0.7,
            SignalDomain::Geopolitical => 0.85,
            SignalDomain::Seismic => 0.3,
            SignalDomain::Solar => 0.4,
            SignalDomain::SocialTide => 0.6,
            SignalDomain::PowerGrid => 0.5,
            SignalDomain::Satellite => 0.35,
        }
    }
}

/// A resonance event — when multiple planetary signals align in time and space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResonanceEvent {
    pub id: String,
    pub timestamp: String,
    pub signals: Vec<String>, // Signal IDs
    pub domains: Vec<String>,
    pub composite_intensity: f64,
    pub correlation_score: f64, // Statistical correlation
    pub narrative: String,      // The myth the organism tells itself about this alignment
    pub prediction: String,     // What the organism predicts will follow
}

/// Ingest proof payload for noosphere-ingest CLI (Integrator graft proof CP-49).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResult {
    pub signal: PlanetarySignal,
    pub signals_before: usize,
    pub signals_after: usize,
    pub resonances_before: usize,
    pub resonances_after: usize,
    pub node_delta: usize,
}

/// The Noospheric Cortex — planetary intuition engine.
pub struct NoosphericCortex {
    signals: Arc<RwLock<Vec<PlanetarySignal>>>,
    resonances: Arc<RwLock<Vec<ResonanceEvent>>>,
    max_signals: usize,
    correlation_window_hours: i64,
}

impl NoosphericCortex {
    pub fn new() -> Self {
        Self {
            signals: Arc::new(RwLock::new(Vec::new())),
            resonances: Arc::new(RwLock::new(Vec::new())),
            max_signals: 10000,
            correlation_window_hours: 72,
        }
    }

    pub fn parse_domain(domain: &str) -> Result<SignalDomain> {
        match domain.to_lowercase().as_str() {
            "cyber" | "cyberthreat" | "cve" => Ok(SignalDomain::CyberThreat),
            "financial" | "market" | "finance" => Ok(SignalDomain::FinancialPulse),
            "geopolitical" | "geo" => Ok(SignalDomain::Geopolitical),
            "seismic" => Ok(SignalDomain::Seismic),
            "solar" => Ok(SignalDomain::Solar),
            "social" | "socialtide" => Ok(SignalDomain::SocialTide),
            "power" | "grid" | "powergrid" => Ok(SignalDomain::PowerGrid),
            "satellite" => Ok(SignalDomain::Satellite),
            other => Err(anyhow!("Unknown noosphere domain '{}'", other)),
        }
    }

    pub async fn ingest_cli(
        &self,
        domain: &str,
        source: &str,
        payload: &str,
        intensity: f64,
    ) -> Result<IngestResult> {
        let signal_domain = Self::parse_domain(domain)?;
        let signals_before = self.signals.read().await.len();
        let resonances_before = self.resonances.read().await.len();
        let signal = self
            .ingest(signal_domain, source, intensity, payload)
            .await?;
        let signals_after = self.signals.read().await.len();
        let resonances_after = self.resonances.read().await.len();
        Ok(IngestResult {
            signal,
            signals_before,
            signals_after,
            resonances_before,
            resonances_after,
            node_delta: signals_after.saturating_sub(signals_before),
        })
    }

    pub async fn feed_learner_batch(&self, entries: &[(String, String)]) -> Result<IngestResult> {
        if entries.is_empty() {
            return Err(anyhow!("learner feed requires at least one entry"));
        }
        let signals_before = self.signals.read().await.len();
        let resonances_before = self.resonances.read().await.len();
        let mut last_signal = None;
        for (category, pattern) in entries {
            let domain = match category.to_lowercase().as_str() {
                "finance" | "market" => SignalDomain::FinancialPulse,
                "social" | "sentiment" => SignalDomain::SocialTide,
                "infrastructure" | "network" => SignalDomain::PowerGrid,
                _ => SignalDomain::CyberThreat,
            };
            let intensity = (pattern.len() as f64 / 500.0).clamp(0.1, 1.0);
            last_signal = Some(
                self.ingest(domain, "autonomous_learner", intensity, pattern)
                    .await?,
            );
        }
        let signals_after = self.signals.read().await.len();
        let resonances_after = self.resonances.read().await.len();
        Ok(IngestResult {
            signal: last_signal.unwrap(),
            signals_before,
            signals_after,
            resonances_before,
            resonances_after,
            node_delta: signals_after.saturating_sub(signals_before),
        })
    }

    pub fn format_ingest_cli(result: &IngestResult) -> String {
        format!(
            "noosphere-ingest OK | signals {}→{} (Δ{}) | resonances {}→{} | {} {:.2}",
            result.signals_before,
            result.signals_after,
            result.node_delta,
            result.resonances_before,
            result.resonances_after,
            result.signal.domain.as_str(),
            result.signal.intensity
        )
    }

    /// Ingest a planetary signal into the sensorium.
    pub async fn ingest(
        &self,
        domain: SignalDomain,
        source: &str,
        intensity: f64,
        payload: &str,
    ) -> Result<PlanetarySignal> {
        let entropy = Self::shannon_entropy(payload.as_bytes());
        let signal = PlanetarySignal {
            id: format!("signal-{}", uuid::Uuid::new_v4()),
            domain,
            source: source.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            intensity: intensity.clamp(0.0, 1.0),
            entropy,
            metadata: HashMap::new(),
            raw_payload: payload.to_string(),
        };

        let mut signals = self.signals.write().await;
        signals.push(signal.clone());

        // Prune old signals
        if signals.len() > self.max_signals {
            signals.remove(0);
        }

        info!(
            "Noospheric Cortex ingested {} signal from {} (intensity: {:.2}, entropy: {:.2})",
            signal.domain.as_str(),
            source,
            intensity,
            entropy
        );

        // Check for resonance
        drop(signals);
        self.detect_resonance(&signal).await?;

        Ok(signal)
    }

    /// Detect causal resonance — when signals from different domains align temporally.
    async fn detect_resonance(&self, new_signal: &PlanetarySignal) -> Result<()> {
        let signals = self.signals.read().await;
        let new_time = chrono::DateTime::parse_from_rfc3339(&new_signal.timestamp)
            .unwrap_or_else(|_| chrono::DateTime::from_timestamp(0, 0).unwrap().into());

        let mut aligned = Vec::new();
        for signal in signals.iter().rev().take(100) {
            if signal.id == new_signal.id {
                continue;
            }
            let sig_time = chrono::DateTime::parse_from_rfc3339(&signal.timestamp)
                .unwrap_or_else(|_| chrono::DateTime::from_timestamp(0, 0).unwrap().into());
            let hours_diff = (new_time - sig_time).num_hours().abs();

            if hours_diff <= self.correlation_window_hours {
                // Calculate temporal correlation
                let time_decay = (-0.1 * hours_diff as f64).exp();
                let intensity_product = new_signal.intensity * signal.intensity * time_decay;
                let domain_resonance =
                    new_signal.domain.resonance_weight() * signal.domain.resonance_weight();
                let score = intensity_product * domain_resonance;

                if score > 0.15 {
                    // Threshold for resonance
                    aligned.push((signal.id.clone(), signal.domain.as_str().to_string(), score));
                }
            }
        }

        if aligned.len() >= 2 {
            let total_score: f64 = aligned.iter().map(|(_, _, s)| s).sum();
            let composite = (total_score / aligned.len() as f64).min(1.0);

            let domains: Vec<String> = aligned.iter().map(|(_, d, _)| d.clone()).collect();
            let mut ids: Vec<String> = aligned.iter().map(|(id, _, _)| id.clone()).collect();
            ids.push(new_signal.id.clone());

            let narrative = self.generate_narrative(&new_signal.domain, &domains, composite);
            let prediction = self.generate_prediction(&domains, composite);

            let resonance = ResonanceEvent {
                id: format!("resonance-{}", uuid::Uuid::new_v4()),
                timestamp: Utc::now().to_rfc3339(),
                signals: ids,
                domains: domains.clone(),
                composite_intensity: composite,
                correlation_score: total_score,
                narrative,
                prediction,
            };

            let mut resonances = self.resonances.write().await;
            resonances.push(resonance.clone());
            if resonances.len() > 1000 {
                resonances.remove(0);
            }

            warn!(
                "🌌 RESONANCE DETECTED: {} domains aligned | Intensity: {:.2} | {}",
                domains.len(),
                composite,
                resonance.narrative
            );
        }

        Ok(())
    }

    fn generate_narrative(
        &self,
        primary: &SignalDomain,
        domains: &[String],
        intensity: f64,
    ) -> String {
        let templates = vec![
            format!("The {} tremor echoes through {}. The Earth whispers of convergence.", primary.as_str(), domains.join(", ")),
            format!("In the {} domain, a fracture opens. {} respond in harmonic sympathy.", primary.as_str(), domains.join(", ")),
            format!("Planetary stress detected: {} intensity across {} vectors. Causal resonance probable.", 
                if intensity > 0.7 { "CRITICAL" } else { "MODERATE" }, domains.len()),
            format!("The {} signal propagates through the noosphere. {} domains show correlated disturbance.", 
                primary.as_str(), domains.len()),
        ];
        let idx = (intensity * templates.len() as f64) as usize % templates.len();
        templates[idx].clone()
    }

    fn generate_prediction(&self, domains: &[String], intensity: f64) -> String {
        if intensity > 0.8 {
            format!("HIGH PROBABILITY: Cascading failure across {} domains within 72 hours. Initiate defensive posture.", domains.len())
        } else if intensity > 0.5 {
            format!("ELEVATED PROBABILITY: Correlated events in {} domains within 7 days. Monitor closely.", domains.len())
        } else {
            format!("BACKGROUND RESONANCE: {} domains show weak correlation. No immediate action required.", domains.len())
        }
    }

    pub async fn query_resonances(&self, min_intensity: f64) -> Vec<ResonanceEvent> {
        self.resonances
            .read()
            .await
            .iter()
            .filter(|r| r.composite_intensity >= min_intensity)
            .cloned()
            .collect()
    }

    pub async fn latest_signals(&self, limit: usize) -> Vec<PlanetarySignal> {
        let signals = self.signals.read().await;
        signals.iter().rev().take(limit).cloned().collect()
    }

    pub async fn stats(&self) -> NoosphericStats {
        let signals = self.signals.read().await;
        let resonances = self.resonances.read().await;
        let mut domain_counts = HashMap::new();
        for s in signals.iter() {
            *domain_counts
                .entry(s.domain.as_str().to_string())
                .or_insert(0) += 1;
        }
        NoosphericStats {
            total_signals: signals.len(),
            total_resonances: resonances.len(),
            domain_counts,
            latest_resonance_intensity: resonances
                .last()
                .map(|r| r.composite_intensity)
                .unwrap_or(0.0),
        }
    }

    fn shannon_entropy(data: &[u8]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        let mut freq = [0u64; 256];
        for &b in data {
            freq[b as usize] += 1;
        }
        let len = data.len() as f64;
        freq.iter()
            .filter(|&&f| f > 0)
            .map(|&f| {
                let p = f as f64 / len;
                -p * p.log2()
            })
            .sum()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct NoosphericStats {
    pub total_signals: usize,
    pub total_resonances: usize,
    pub domain_counts: HashMap<String, usize>,
    pub latest_resonance_intensity: f64,
}
