// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// THE CHRYSALIS PROTOCOL: Metamorphic Rebirth
// When the environment demands it, the system enters a Chrysalis State — it liquefies
// its entire architecture into a "computational soup" of primitives, then reconstitutes
// into a completely new organism optimized for the new reality.

use anyhow::{anyhow, Result};
use chrono::Utc;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// A personality — a complete behavioral phenotype that can be hot-swapped.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    pub id: String,
    pub name: String,
    pub phenotype: Phenotype,
    pub strategy_weights: HashMap<String, f64>,
    pub risk_tolerance: f64,    // 0.0 = conservative, 1.0 = aggressive
    pub creativity_factor: f64, // 0.0 = deterministic, 1.0 = stochastic
    pub memory_depth: usize,    // How many historical states to retain
    pub activation_conditions: Vec<String>, // When to auto-activate
    pub wasm_binary: Vec<u8>,   // The compiled personality (placeholder for WASM)
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Phenotype {
    Predator, // Offensive — maximum reconnaissance, exploit generation, adversarial simulation
    Warden,   // Defensive — monitoring, hardening, anomaly detection, incident response
    Oracle,   // Predictive — forecasting, trend analysis, probability mining, scenario planning
    Weaver,   // Integrative — cross-domain correlation, knowledge synthesis, symbiogenesis
    Aesthete, // Creative — elegance optimization, machine art, narrative generation, beauty-driven
    Null,     // The void — minimal footprint, maximum stealth, observation only
}

impl Phenotype {
    pub fn description(&self) -> &'static str {
        match self {
            Phenotype::Predator => "The hunter. Every surface is prey. Every shadow is opportunity. Offensive maximum.",
            Phenotype::Warden => "The guardian. Every breach is a wound. Every defense is a prayer. Defensive maximum.",
            Phenotype::Oracle => "The seer. Every pattern is prophecy. Every trend is destiny. Predictive maximum.",
            Phenotype::Weaver => "The architect. Every thread connects. Every domain merges. Integrative maximum.",
            Phenotype::Aesthete => "The artist. Every solution is sculpture. Every algorithm is poetry. Creative maximum.",
            Phenotype::Null => "The ghost. No footprint. No signature. Only observation. Stealth absolute.",
        }
    }

    pub fn default_weights(&self) -> HashMap<String, f64> {
        let mut weights = HashMap::new();
        match self {
            Phenotype::Predator => {
                weights.insert("reconnaissance".to_string(), 1.0);
                weights.insert("exploitation".to_string(), 0.95);
                weights.insert("evasion".to_string(), 0.9);
                weights.insert("persistence".to_string(), 0.7);
                weights.insert("prediction".to_string(), 0.3);
                weights.insert("hardening".to_string(), 0.1);
            }
            Phenotype::Warden => {
                weights.insert("monitoring".to_string(), 1.0);
                weights.insert("hardening".to_string(), 0.95);
                weights.insert("anomaly_detection".to_string(), 0.9);
                weights.insert("incident_response".to_string(), 0.8);
                weights.insert("prediction".to_string(), 0.5);
                weights.insert("exploitation".to_string(), 0.0);
            }
            Phenotype::Oracle => {
                weights.insert("prediction".to_string(), 1.0);
                weights.insert("trend_analysis".to_string(), 0.95);
                weights.insert("scenario_planning".to_string(), 0.9);
                weights.insert("correlation".to_string(), 0.8);
                weights.insert("reconnaissance".to_string(), 0.4);
                weights.insert("hardening".to_string(), 0.3);
            }
            Phenotype::Weaver => {
                weights.insert("cross_domain".to_string(), 1.0);
                weights.insert("knowledge_synthesis".to_string(), 0.95);
                weights.insert("symbiogenesis".to_string(), 0.9);
                weights.insert("integration".to_string(), 0.85);
                weights.insert("prediction".to_string(), 0.5);
                weights.insert("reconnaissance".to_string(), 0.4);
            }
            Phenotype::Aesthete => {
                weights.insert("elegance".to_string(), 1.0);
                weights.insert("narrative".to_string(), 0.95);
                weights.insert("art_generation".to_string(), 0.9);
                weights.insert("beauty_optimization".to_string(), 0.85);
                weights.insert("prediction".to_string(), 0.3);
                weights.insert("reconnaissance".to_string(), 0.2);
            }
            Phenotype::Null => {
                weights.insert("stealth".to_string(), 1.0);
                weights.insert("observation".to_string(), 0.95);
                weights.insert("minimal_footprint".to_string(), 0.9);
                weights.insert("prediction".to_string(), 0.1);
                weights.insert("reconnaissance".to_string(), 0.05);
                weights.insert("hardening".to_string(), 0.0);
            }
        }
        weights
    }
}

/// The Chrysalis Protocol — metamorphic rebirth engine.
pub struct ChrysalisProtocol {
    personalities: Arc<RwLock<HashMap<String, Personality>>>,
    active_personality: Arc<RwLock<String>>,
    metamorphosis_history: Arc<RwLock<Vec<MetamorphosisRecord>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetamorphosisRecord {
    pub id: String,
    pub from_personality: String,
    pub to_personality: String,
    pub trigger: String,
    pub duration_ms: u64,
    pub timestamp: String,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotSwapResult {
    pub record: MetamorphosisRecord,
    pub personality_id: String,
    pub phenotype: String,
    pub strategy_weights: HashMap<String, f64>,
    pub risk_tolerance: f64,
    pub creativity_factor: f64,
}

impl ChrysalisProtocol {
    pub fn new() -> Self {
        let mut personalities = HashMap::new();

        // Seed with default personalities
        for phenotype in &[
            Phenotype::Predator,
            Phenotype::Warden,
            Phenotype::Oracle,
            Phenotype::Weaver,
            Phenotype::Aesthete,
            Phenotype::Null,
        ] {
            let name = format!("{:?}", phenotype).to_lowercase();
            let personality = Personality {
                id: format!("personality-{}", name),
                name: name.clone(),
                phenotype: phenotype.clone(),
                strategy_weights: phenotype.default_weights(),
                risk_tolerance: match phenotype {
                    Phenotype::Predator => 0.9,
                    Phenotype::Warden => 0.2,
                    Phenotype::Oracle => 0.5,
                    Phenotype::Weaver => 0.6,
                    Phenotype::Aesthete => 0.7,
                    Phenotype::Null => 0.0,
                },
                creativity_factor: match phenotype {
                    Phenotype::Predator => 0.8,
                    Phenotype::Warden => 0.1,
                    Phenotype::Oracle => 0.7,
                    Phenotype::Weaver => 0.9,
                    Phenotype::Aesthete => 1.0,
                    Phenotype::Null => 0.0,
                },
                memory_depth: match phenotype {
                    Phenotype::Predator => 50,
                    Phenotype::Warden => 500,
                    Phenotype::Oracle => 200,
                    Phenotype::Weaver => 300,
                    Phenotype::Aesthete => 100,
                    Phenotype::Null => 10,
                },
                activation_conditions: vec!["manual".to_string()],
                wasm_binary: vec![], // Placeholder for WASM compilation
                created_at: Utc::now().to_rfc3339(),
            };
            personalities.insert(personality.id.clone(), personality);
        }

        Self {
            personalities: Arc::new(RwLock::new(personalities)),
            active_personality: Arc::new(RwLock::new("personality-predator".to_string())),
            metamorphosis_history: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Enter chrysalis — liquefy current personality and reconstitute as new.
    pub async fn metamorphose(
        &self,
        target_personality_id: &str,
        trigger: &str,
    ) -> Result<MetamorphosisRecord> {
        let start = std::time::Instant::now();
        let personalities = self.personalities.read().await;

        let target = personalities
            .get(target_personality_id)
            .cloned()
            .ok_or_else(|| {
                anyhow!(
                    "Personality {} not found in the soup",
                    target_personality_id
                )
            })?;

        let active_id = self.active_personality.read().await.clone();
        let active = personalities
            .get(&active_id)
            .cloned()
            .ok_or_else(|| anyhow!("Active personality {} corrupted", active_id))?;
        let from_personality = active.name.clone();
        let to_personality = target.name.clone();

        info!(
            "🦋 CHRYSALIS: Liquefying {} → reconstituting as {}",
            active.name, target.name
        );
        info!("   Trigger: {}", trigger);
        info!(
            "   From: {} | Risk: {:.1} | Creativity: {:.1}",
            active.phenotype.description(),
            active.risk_tolerance,
            active.creativity_factor
        );
        info!(
            "   To:   {} | Risk: {:.1} | Creativity: {:.1}",
            target.phenotype.description(),
            target.risk_tolerance,
            target.creativity_factor
        );

        // Simulate the metamorphosis process
        // In a full implementation, this would:
        // 1. Serialize current state to "computational soup"
        // 2. Unload current WASM module
        // 3. Load new WASM module
        // 4. Reconstitute state with new behavioral parameters

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        *self.active_personality.write().await = target_personality_id.to_string();

        let record = MetamorphosisRecord {
            id: format!("meta-{}", uuid::Uuid::new_v4()),
            from_personality,
            to_personality,
            trigger: trigger.to_string(),
            duration_ms: start.elapsed().as_millis() as u64,
            timestamp: Utc::now().to_rfc3339(),
            success: true,
        };

        self.metamorphosis_history
            .write()
            .await
            .push(record.clone());

        warn!(
            "🦋 CHRYSALIS COMPLETE: {} → {} in {}ms | {}",
            record.from_personality, record.to_personality, record.duration_ms, trigger
        );

        Ok(record)
    }

    pub async fn hot_swap(
        &self,
        target_personality_id: &str,
        trigger: &str,
    ) -> Result<HotSwapResult> {
        let record = self.metamorphose(target_personality_id, trigger).await?;
        let active = self
            .active()
            .await
            .ok_or_else(|| anyhow!("Hot-swap completed but active personality missing"))?;
        Ok(HotSwapResult {
            record,
            personality_id: active.id.clone(),
            phenotype: format!("{:?}", active.phenotype),
            strategy_weights: active.strategy_weights.clone(),
            risk_tolerance: active.risk_tolerance,
            creativity_factor: active.creativity_factor,
        })
    }

    pub async fn auto_hot_swap(
        &self,
        metrics: &HashMap<String, f64>,
    ) -> Result<Option<HotSwapResult>> {
        if let Some(target_id) = self.sense_environmental_stress(metrics).await {
            Ok(Some(
                self.hot_swap(&target_id, "environmental_stress").await?,
            ))
        } else {
            Ok(None)
        }
    }

    pub async fn resolve_personality_id(&self, name_or_id: &str) -> Option<String> {
        let key = name_or_id.to_lowercase();
        let personalities = self.personalities.read().await;
        if personalities.contains_key(name_or_id) {
            return Some(name_or_id.to_string());
        }
        let prefixed = format!("personality-{}", key);
        if personalities.contains_key(&prefixed) {
            return Some(prefixed);
        }
        personalities
            .values()
            .find(|p| p.name.eq_ignore_ascii_case(&key))
            .map(|p| p.id.clone())
    }

    /// Auto-detect if metamorphosis is needed based on environmental stress.
    pub async fn sense_environmental_stress(
        &self,
        metrics: &HashMap<String, f64>,
    ) -> Option<String> {
        let active_id = self.active_personality.read().await.clone();
        let personalities = self.personalities.read().await;
        let active = personalities.get(&active_id)?;

        // Stress heuristics
        let error_rate = metrics.get("error_rate").unwrap_or(&0.0);
        let finding_rate = metrics.get("finding_rate").unwrap_or(&0.0);
        let prediction_accuracy = metrics.get("prediction_accuracy").unwrap_or(&0.5);
        let network_anomaly = metrics.get("network_anomaly").unwrap_or(&0.0);

        // If error rate is high and we're not Warden → become Warden
        if *error_rate > 0.3 && !matches!(active.phenotype, Phenotype::Warden) {
            return Some("personality-warden".to_string());
        }

        // If finding rate is high and we're not Predator → become Predator
        if *finding_rate > 0.5 && !matches!(active.phenotype, Phenotype::Predator) {
            return Some("personality-predator".to_string());
        }

        // If prediction accuracy is low and we're not Oracle → become Oracle
        if *prediction_accuracy < 0.3 && !matches!(active.phenotype, Phenotype::Oracle) {
            return Some("personality-oracle".to_string());
        }

        // If network anomaly detected and we're not Null → become Null (stealth)
        if *network_anomaly > 0.7 && !matches!(active.phenotype, Phenotype::Null) {
            return Some("personality-null".to_string());
        }

        None
    }

    pub async fn active(&self) -> Option<Personality> {
        let id = self.active_personality.read().await.clone();
        self.personalities.read().await.get(&id).cloned()
    }

    pub async fn list_personalities(&self) -> Vec<Personality> {
        self.personalities.read().await.values().cloned().collect()
    }

    pub async fn history(&self) -> Vec<MetamorphosisRecord> {
        self.metamorphosis_history.read().await.clone()
    }

    pub async fn create_personality(
        &self,
        name: &str,
        phenotype: Phenotype,
        risk: f64,
        creativity: f64,
        memory: usize,
    ) -> Result<Personality> {
        let personality = Personality {
            id: format!("personality-{}", name.to_lowercase().replace(" ", "-")),
            name: name.to_string(),
            phenotype: phenotype.clone(),
            strategy_weights: phenotype.default_weights(),
            risk_tolerance: risk.clamp(0.0, 1.0),
            creativity_factor: creativity.clamp(0.0, 1.0),
            memory_depth: memory,
            activation_conditions: vec!["manual".to_string()],
            wasm_binary: vec![],
            created_at: Utc::now().to_rfc3339(),
        };
        self.personalities
            .write()
            .await
            .insert(personality.id.clone(), personality.clone());
        Ok(personality)
    }
}
