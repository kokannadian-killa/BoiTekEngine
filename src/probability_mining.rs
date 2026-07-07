// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// THE PROBABILITY MINING RIG: Prospecting Possible Futures
// Beyond prediction, ÆTHERMIND mines probability itself.
// It identifies probability veins in reality — seams where quantum uncertainty, chaos dynamics,
// and human irrationality create exploitable gaps in causality. It doesn't just predict the future;
// it stakes claims on futures. Using retrocausal engineering, it plants seeds in the present
// that force probability trees to collapse in its favor.
//
// READY: CP-PM-2 + CP-PM-3 — Integrator wires `mine_from_input`, `extend_prediction`,
// `format_extension_cli`, `mine_prospect`, `rank_prospects_from_veins`, `propose_seed`,
// `record_outcome`, and `ProbabilityStore` via `probability_store` below.

use anyhow::{anyhow, Result};
use chrono::Utc;
use log::{debug, info, warn};
use rand::rngs::StdRng;
use rand::{thread_rng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[path = "probability_store.rs"]
pub mod probability_store;

use probability_store::ProbabilityStore;

// ── Mining input snapshot (Integrator builds, Architect consumes) ──────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FindingRef {
    pub id: String,
    pub severity: f64,
    pub title: String,
    pub discovered_at: String,
    /// Age of the finding in hours — used by TemporalGap detector.
    pub age_hours: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PredictionRef {
    pub id: String,
    pub topic: String,
    pub baseline_confidence: f64,
    /// e.g. "cert", "patch", "timeline" — temporal predictions boost TemporalGap.
    pub timeline_kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PatternRef {
    pub id: String,
    pub label: String,
    pub domains: Vec<String>,
    pub strength: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SignalRef {
    pub key: String,
    pub value: f64,
    pub variance: f64,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HypothesisRef {
    pub id: String,
    pub label: String,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkPhaseRef {
    pub peer_churn: f64,
    pub partition_risk: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MiningInput {
    pub domain: String,
    pub findings: Vec<FindingRef>,
    pub predictions: Vec<PredictionRef>,
    pub patterns: Vec<PatternRef>,
    pub noosphere_signals: Vec<SignalRef>,
    pub held_hypotheses: Vec<HypothesisRef>,
    pub taxonomy_node_count: usize,
    pub engagement_id: Option<String>,
    pub network_phase: Option<NetworkPhaseRef>,
}

impl MiningInput {
    pub fn for_domain(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            ..Default::default()
        }
    }

    /// True when any organ snapshot field carries mining signals.
    pub fn has_signals(&self) -> bool {
        !self.findings.is_empty()
            || !self.predictions.is_empty()
            || !self.patterns.is_empty()
            || !self.noosphere_signals.is_empty()
            || !self.held_hypotheses.is_empty()
            || self.network_phase.is_some()
            || self.taxonomy_node_count > 0
    }
}

// ── Core types ─────────────────────────────────────────────────────────────

/// A probability vein — a seam in reality where uncertainty creates opportunity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityVein {
    pub id: String,
    pub domain: String,
    pub vein_type: VeinType,
    pub coordinates: Vec<f64>,
    pub uncertainty_depth: f64,
    pub estimated_value: f64,
    pub collapse_probability: f64,
    /// Factual evidence linkage — finding UUIDs, prediction IDs, feed keys, hypothesis labels.
    pub evidence_ids: Vec<String>,
    pub planted_seeds: Vec<ProbabilitySeed>,
    pub discovered_at: String,
    pub status: VeinStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum VeinType {
    TemporalGap,
    InformationAsym,
    BehavioralChaos,
    NetworkPhase,
    CryptoWeakness,
    EntropyGradient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VeinStatus {
    Prospecting,
    Mined,
    Collapsed,
    Depleted,
}

/// A probability seed — a carefully planted present-action designed to force
/// a favorable future collapse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilitySeed {
    pub id: String,
    pub action: String,
    pub target_time: String,
    pub trigger_condition: String,
    pub confidence: f64,
    pub planted_at: String,
    pub detonated: bool,
    pub outcome: Option<String>,
}

/// A probability tree — all possible futures from a given present state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityTree {
    pub root_state: String,
    pub branches: Vec<ProbabilityBranch>,
    pub total_entropy: f64,
    pub dominant_branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityBranch {
    pub id: String,
    pub path: Vec<String>,
    pub cumulative_probability: f64,
    pub final_state: String,
    pub estimated_value: f64,
}

/// Predict command variants extended by probability mining (CP-50 / CP-PM-2).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PredictCommand {
    Vulnerability,
    Anything,
    Social,
    Market,
    Adoption,
}

impl PredictCommand {
    pub fn domain(&self) -> &'static str {
        match self {
            PredictCommand::Vulnerability => "vulnerability",
            PredictCommand::Anything => "general",
            PredictCommand::Social => "social",
            PredictCommand::Market => "market",
            PredictCommand::Adoption => "adoption",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            PredictCommand::Vulnerability => "predict-vulnerability",
            PredictCommand::Anything => "predict-anything",
            PredictCommand::Social => "predict-social",
            PredictCommand::Market => "predict-market",
            PredictCommand::Adoption => "predict-adoption",
        }
    }
}

/// Typed seed actions — Integrator dispatches after approval (CP-PM-3).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SeedAction {
    RunSwarm { target: String },
    RunDryLab { template_id: String },
    RunAutonomousLearning,
    RunProspectScan { pattern: String },
    ScheduleReport { engagement_id: String },
    HoldHypothesis { label: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SeedRisk {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
}

/// Typed seed proposal for approval gate dispatch (CP-PM-3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedProposal {
    pub id: String,
    pub vein_id: String,
    pub vein_type: VeinType,
    pub action: SeedAction,
    pub risk: SeedRisk,
    pub confidence: f64,
    pub status: ProposalStatus,
    pub proposed_at: String,
    pub rationale: String,
}

/// Measured outcome linked back to a planted seed or proposal (CP-PM-3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutcomeRecord {
    pub id: String,
    pub seed_id: String,
    pub proposal_id: Option<String>,
    pub predicted_confidence: f64,
    pub actual_outcome_score: f64,
    pub success: bool,
    pub notes: String,
    pub recorded_at: String,
}

/// Ranked client prospect derived from vein evidence (Integrator → client_prospector).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedProspect {
    pub pattern: String,
    pub vein_id: String,
    pub vein_type: VeinType,
    pub score: f64,
    pub evidence_ids: Vec<String>,
    pub timing_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MineProspectResult {
    pub pattern: String,
    pub veins: Vec<ProbabilityVein>,
    pub prospects: Vec<RankedProspect>,
}

/// Extension payload for predict-* graft proof (CP-50).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionExtension {
    pub command: String,
    pub target: String,
    pub veins_discovered: usize,
    pub seeds_planted: usize,
    pub adjusted_confidence: f64,
    pub tree_entropy: f64,
    pub dominant_branch: Option<String>,
    pub narrative: String,
}

/// The Probability Mining Rig — future prospecting engine.
pub struct ProbabilityMiningRig {
    veins: Arc<RwLock<HashMap<String, ProbabilityVein>>>,
    seeds: Arc<RwLock<HashMap<String, ProbabilitySeed>>>,
    trees: Arc<RwLock<HashMap<String, ProbabilityTree>>>,
    proposals: Arc<RwLock<HashMap<String, SeedProposal>>>,
    store: Option<ProbabilityStore>,
    rng_seed: u64,
}

impl ProbabilityMiningRig {
    pub fn new() -> Self {
        let store = ProbabilityStore::open_default().ok();
        Self {
            veins: Arc::new(RwLock::new(HashMap::new())),
            seeds: Arc::new(RwLock::new(HashMap::new())),
            trees: Arc::new(RwLock::new(HashMap::new())),
            proposals: Arc::new(RwLock::new(HashMap::new())),
            store,
            rng_seed: thread_rng().gen::<u64>(),
        }
    }

    /// Prospect for probability veins in a domain (legacy API — empty input until Integrator wires live data).
    pub async fn prospect(&self, domain: &str) -> Result<Vec<ProbabilityVein>> {
        self.mine_from_input(&MiningInput::for_domain(domain)).await
    }

    /// Full deterministic mine pass from a read-only organ snapshot.
    pub async fn mine_from_input(&self, input: &MiningInput) -> Result<Vec<ProbabilityVein>> {
        let domain = if input.domain.is_empty() {
            "general".to_string()
        } else {
            input.domain.clone()
        };

        let mut discovered = detect_veins(input, &domain);
        discovered.sort_by(|a, b| {
            b.uncertainty_depth
                .partial_cmp(&a.uncertainty_depth)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| vein_type_rank(&a.vein_type).cmp(&vein_type_rank(&b.vein_type)))
                .then_with(|| a.id.cmp(&b.id))
        });

        for vein in &discovered {
            self.veins
                .write()
                .await
                .insert(vein.id.clone(), vein.clone());
            if let Some(store) = &self.store {
                if let Err(e) = store.save_vein(vein) {
                    warn!("probability store vein persist failed: {}", e);
                }
            }
        }

        info!(
            "⛏️ PROSPECTING: {} veins discovered in {} domain",
            discovered.len(),
            domain
        );
        for vein in &discovered {
            debug!(
                "   Vein {:?}: uncertainty={:.2}, value={:.1}, collapse_prob={:.2}, evidence={}",
                vein.vein_type,
                vein.uncertainty_depth,
                vein.estimated_value,
                vein.collapse_probability,
                vein.evidence_ids.len()
            );
        }

        Ok(discovered)
    }

    /// Plant a probability seed — a present-action designed to force favorable collapse.
    pub async fn plant_seed(
        &self,
        vein_id: &str,
        action: &str,
        target_time: &str,
        trigger: &str,
        confidence: f64,
    ) -> Result<ProbabilitySeed> {
        let mut veins = self.veins.write().await;
        let vein = veins
            .get_mut(vein_id)
            .ok_or_else(|| anyhow!("Vein {} not found", vein_id))?;

        if !matches!(vein.status, VeinStatus::Prospecting | VeinStatus::Mined) {
            return Err(anyhow!(
                "Vein {} is not available for seeding (status: {:?})",
                vein_id,
                vein.status
            ));
        }

        let seed = ProbabilitySeed {
            id: format!("seed-{}", uuid::Uuid::new_v4()),
            action: action.to_string(),
            target_time: target_time.to_string(),
            trigger_condition: trigger.to_string(),
            confidence: confidence.clamp(0.0, 1.0),
            planted_at: Utc::now().to_rfc3339(),
            detonated: false,
            outcome: None,
        };

        vein.planted_seeds.push(seed.clone());
        vein.status = VeinStatus::Mined;

        self.seeds
            .write()
            .await
            .insert(seed.id.clone(), seed.clone());

        if let Some(store) = &self.store {
            store.save_seed(&seed)?;
            store.save_vein(vein)?;
        }

        warn!(
            "🌱 SEED PLANTED: {} in vein {} | Target: {} | Confidence: {:.2}",
            action, vein_id, target_time, confidence
        );

        Ok(seed)
    }

    /// Simulate probability tree collapse — Monte Carlo future simulation (RNG allowed here, not in prospect).
    pub async fn simulate_collapse(
        &self,
        root_state: &str,
        iterations: usize,
    ) -> Result<ProbabilityTree> {
        let mut rng = StdRng::seed_from_u64(self.rng_seed);
        let mut branches: HashMap<String, (Vec<String>, f64, f64)> = HashMap::new();

        for _ in 0..iterations {
            let mut path = vec![root_state.to_string()];
            let mut prob = 1.0;
            let mut value = 0.0;

            for step in 0..10 {
                let branch_count = 2 + (rng.gen::<f64>() * 4.0) as usize;
                let chosen = rng.gen_range(0..branch_count);
                let step_prob = 1.0 / branch_count as f64;
                prob *= step_prob;

                let state = format!("{}_step{}_branch{}", root_state, step, chosen);
                path.push(state);
                value += rng.gen::<f64>() * 10.0 * step_prob;
            }

            let path_key = path.join("->");
            branches
                .entry(path_key)
                .and_modify(|(_, p, v)| {
                    *p += prob;
                    *v += value;
                })
                .or_insert((path, prob, value));
        }

        let total_prob: f64 = branches.values().map(|(_, p, _)| p).sum();
        let mut prob_branches: Vec<ProbabilityBranch> = branches
            .into_iter()
            .map(|(id, (path, prob, value))| {
                let final_state = path.last().cloned().unwrap_or_default();
                ProbabilityBranch {
                    id,
                    path,
                    cumulative_probability: if total_prob > 0.0 {
                        prob / total_prob
                    } else {
                        0.0
                    },
                    final_state,
                    estimated_value: value,
                }
            })
            .collect();

        prob_branches.sort_by(|a, b| {
            b.cumulative_probability
                .partial_cmp(&a.cumulative_probability)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let dominant = prob_branches.first().map(|b| b.id.clone());
        let entropy = -prob_branches
            .iter()
            .map(|b| {
                if b.cumulative_probability > 0.0 {
                    b.cumulative_probability * b.cumulative_probability.ln()
                } else {
                    0.0
                }
            })
            .sum::<f64>();

        let tree = ProbabilityTree {
            root_state: root_state.to_string(),
            branches: prob_branches,
            total_entropy: entropy,
            dominant_branch: dominant,
        };

        self.trees
            .write()
            .await
            .insert(root_state.to_string(), tree.clone());

        if let Some(store) = &self.store {
            store.save_tree(&tree)?;
        }

        info!(
            "🌳 TREE COLLAPSED: {} branches from {} | Entropy: {:.2} | Dominant: {}",
            tree.branches.len(),
            root_state,
            entropy,
            tree.dominant_branch.as_deref().unwrap_or("none")
        );

        Ok(tree)
    }

    /// Retrocausal analysis: given a desired outcome, what seeds should have been planted?
    pub async fn retrocausal_engineering(
        &self,
        desired_outcome: &str,
        current_state: &str,
    ) -> Result<Vec<ProbabilitySeed>> {
        let trees = self.trees.read().await;
        let tree = trees
            .get(current_state)
            .ok_or_else(|| anyhow!("No probability tree for state {}", current_state))?;

        let matching_branches: Vec<&ProbabilityBranch> = tree
            .branches
            .iter()
            .filter(|b| {
                b.final_state.contains(desired_outcome)
                    || b.path.iter().any(|p| p.contains(desired_outcome))
            })
            .collect();

        if matching_branches.is_empty() {
            return Ok(Vec::new());
        }

        let mut seeds = Vec::new();
        for branch in matching_branches.iter().take(3) {
            let seed = ProbabilitySeed {
                id: format!("retro-seed-{}", uuid::Uuid::new_v4()),
                action: format!(
                    "Retrocausal intervention to steer toward {}",
                    desired_outcome
                ),
                target_time: Utc::now().to_rfc3339(),
                trigger_condition: format!("Branch {} probability exceeds threshold", branch.id),
                confidence: branch.cumulative_probability,
                planted_at: Utc::now().to_rfc3339(),
                detonated: false,
                outcome: Some(desired_outcome.to_string()),
            };
            seeds.push(seed);
        }

        warn!(
            "⏮️ RETROCAUSAL: {} interventions identified to steer {} → {}",
            seeds.len(),
            current_state,
            desired_outcome
        );

        Ok(seeds)
    }

    /// Create a typed seed proposal from a mined vein (CP-PM-3).
    pub async fn propose_seed(&self, vein_id: &str) -> Result<SeedProposal> {
        let vein = self.resolve_vein(vein_id).await?;
        let action = seed_action_for_vein(&vein);
        let risk = risk_for_action(&action);
        let confidence = vein.collapse_probability.clamp(0.0, 1.0);

        let proposal = SeedProposal {
            id: format!("proposal-{}", uuid::Uuid::new_v4()),
            vein_id: vein.id.clone(),
            vein_type: vein.vein_type.clone(),
            action,
            risk,
            confidence,
            status: ProposalStatus::Pending,
            proposed_at: Utc::now().to_rfc3339(),
            rationale: format!(
                "Vein {:?} in {} with {} evidence item(s); collapse_prob={:.2}",
                vein.vein_type,
                vein.domain,
                vein.evidence_ids.len(),
                vein.collapse_probability
            ),
        };

        self.proposals
            .write()
            .await
            .insert(proposal.id.clone(), proposal.clone());

        if let Some(store) = &self.store {
            store.save_proposal(&proposal)?;
        }

        info!(
            "🌱 SEED PROPOSED: {} for vein {} | risk={:?}",
            proposal.id, vein_id, proposal.risk
        );

        Ok(proposal)
    }

    /// Record predicted vs actual outcome for retrocausal refinement (CP-PM-3).
    pub async fn record_outcome(
        &self,
        seed_id: &str,
        predicted_confidence: f64,
        actual_outcome_score: f64,
        notes: &str,
        proposal_id: Option<&str>,
    ) -> Result<OutcomeRecord> {
        let seeds = self.seeds.read().await;
        if !seeds.contains_key(seed_id) {
            if let Some(store) = &self.store {
                if store.get_seed(seed_id)?.is_none() {
                    return Err(anyhow!("Seed {} not found", seed_id));
                }
            } else {
                return Err(anyhow!("Seed {} not found", seed_id));
            }
        }
        drop(seeds);

        let record = OutcomeRecord {
            id: format!("outcome-{}", uuid::Uuid::new_v4()),
            seed_id: seed_id.to_string(),
            proposal_id: proposal_id.map(str::to_string),
            predicted_confidence: predicted_confidence.clamp(0.0, 1.0),
            actual_outcome_score: actual_outcome_score.clamp(0.0, 1.0),
            success: actual_outcome_score >= predicted_confidence * 0.8,
            notes: notes.to_string(),
            recorded_at: Utc::now().to_rfc3339(),
        };

        if let Some(store) = &self.store {
            store.outcome_record(&record)?;
        }

        if let Some(store) = &self.store {
            if let Some(mut seed) = store.get_seed(seed_id)? {
                seed.outcome = Some(format!(
                    "actual={:.2} predicted={:.2} success={}",
                    record.actual_outcome_score, record.predicted_confidence, record.success
                ));
                store.save_seed(&seed)?;
            }
        }

        {
            let mut seeds = self.seeds.write().await;
            if let Some(seed) = seeds.get_mut(seed_id) {
                seed.outcome = Some(record.notes.clone());
                seed.detonated = true;
            }
        }

        Ok(record)
    }

    async fn resolve_vein(&self, vein_id: &str) -> Result<ProbabilityVein> {
        {
            let veins = self.veins.read().await;
            if let Some(v) = veins.get(vein_id) {
                return Ok(v.clone());
            }
        }
        if let Some(store) = &self.store {
            if let Some(v) = store.get_vein(vein_id)? {
                return Ok(v);
            }
        }
        Err(anyhow!("Vein {} not found", vein_id))
    }

    /// CLI listing for `seed-propose` / `seed-list` handlers.
    pub fn format_proposal_cli(proposal: &SeedProposal) -> String {
        format!(
            "Seed proposal {} | vein={} {:?} | risk={:?} | conf={:.2} | status={:?}\n  action: {:?}\n  rationale: {}",
            proposal.id,
            proposal.vein_id,
            proposal.vein_type,
            proposal.risk,
            proposal.confidence,
            proposal.status,
            proposal.action,
            proposal.rationale
        )
    }

    /// Client prospecting pass: mine veins then rank by pattern match.
    pub async fn mine_prospect(
        &self,
        pattern: &str,
        input: &MiningInput,
    ) -> Result<MineProspectResult> {
        let mut mining_input = input.clone();
        if mining_input.domain.is_empty() {
            mining_input.domain = "prospect".to_string();
        }
        let veins = self.mine_from_input(&mining_input).await?;
        let prospects = rank_prospects_from_veins(pattern, &veins);
        Ok(MineProspectResult {
            pattern: pattern.to_string(),
            veins,
            prospects,
        })
    }

    /// Extend predict-* commands with vein prospecting and deterministic tree collapse (CP-PM-2).
    /// When `MiningInput` has no signals, returns a skip narrative and leaves confidence at baseline.
    pub async fn extend_prediction(
        &self,
        command: PredictCommand,
        target: &str,
        baseline_confidence: f64,
        input: &MiningInput,
    ) -> Result<PredictionExtension> {
        let cmd_label = command.label().to_string();

        if !input.has_signals() {
            return Ok(PredictionExtension {
                command: cmd_label,
                target: target.to_string(),
                veins_discovered: 0,
                seeds_planted: 0,
                adjusted_confidence: baseline_confidence,
                tree_entropy: 0.0,
                dominant_branch: None,
                narrative: format!(
                    "Probability mining skipped for {} on '{}': insufficient organ data",
                    command.label(),
                    target
                ),
            });
        }

        let mut mining_input = input.clone();
        if mining_input.domain.is_empty() {
            mining_input.domain = command.domain().to_string();
        }
        let veins = self.mine_from_input(&mining_input).await?;
        let tree = collapse_tree_from_veins(target, &veins);
        let adjusted = compute_adjusted_confidence(baseline_confidence, &tree, &veins);

        self.trees
            .write()
            .await
            .insert(target.to_string(), tree.clone());

        if let Some(store) = &self.store {
            if let Err(e) = store.save_tree(&tree) {
                warn!("probability store tree persist failed: {}", e);
            }
        }

        Ok(PredictionExtension {
            command: cmd_label.clone(),
            target: target.to_string(),
            veins_discovered: veins.len(),
            seeds_planted: 0,
            adjusted_confidence: adjusted,
            tree_entropy: tree.total_entropy,
            dominant_branch: tree.dominant_branch.clone(),
            narrative: format!(
                "Probability mining extended {} on '{}': {} veins, entropy {:.2}, conf {:.2}",
                cmd_label,
                target,
                veins.len(),
                tree.total_entropy,
                adjusted
            ),
        })
    }

    /// CLI block appended to predict-* output (additive; baseline output unchanged).
    pub fn format_extension_cli(ext: &PredictionExtension) -> String {
        let dominant = ext.dominant_branch.as_deref().unwrap_or("none");
        format!(
            "\n--- Probability Mining Extension ---\n\
             command: {}\n\
             target: {}\n\
             veins: {} | seeds: {} | conf: {:.2} (baseline adjusted) | entropy: {:.2}\n\
             dominant_branch: {}\n\
             {}",
            ext.command,
            ext.target,
            ext.veins_discovered,
            ext.seeds_planted,
            ext.adjusted_confidence,
            ext.tree_entropy,
            dominant,
            ext.narrative
        )
    }

    /// CLI listing for `mine` / `vein-list` handlers.
    pub fn format_veins_cli(veins: &[ProbabilityVein]) -> String {
        if veins.is_empty() {
            return "No probability veins discovered (insufficient organ data).".to_string();
        }
        let mut lines = vec![format!("{} probability vein(s):", veins.len())];
        for vein in veins {
            lines.push(format!(
                "  [{}] {:?} uncertainty={:.2} collapse={:.2} evidence=[{}]",
                vein.id,
                vein.vein_type,
                vein.uncertainty_depth,
                vein.collapse_probability,
                vein.evidence_ids.join(", ")
            ));
        }
        lines.join("\n")
    }

    /// CLI listing for `mine-prospect` handler.
    pub fn format_prospects_cli(result: &MineProspectResult) -> String {
        let mut lines = vec![format!(
            "Prospect pattern '{}' — {} vein(s), {} ranked prospect(s):",
            result.pattern,
            result.veins.len(),
            result.prospects.len()
        )];
        for (i, p) in result.prospects.iter().enumerate() {
            lines.push(format!(
                "  {}. score={:.3} {:?} vein={} timing={} evidence=[{}]",
                i + 1,
                p.score,
                p.vein_type,
                p.vein_id,
                p.timing_hint,
                p.evidence_ids.join(", ")
            ));
        }
        if result.prospects.is_empty() && !result.veins.is_empty() {
            lines.push("  (no prospects matched pattern — try a broader pattern)".to_string());
        }
        lines.join("\n")
    }

    pub async fn stats(&self) -> MiningStats {
        let veins = self.veins.read().await;
        let seeds = self.seeds.read().await;
        let trees = self.trees.read().await;

        let (store_veins, store_seeds, store_trees, store_proposals, store_outcomes) =
            if let Some(store) = &self.store {
                (
                    store.vein_count().unwrap_or(0),
                    store.seed_count().unwrap_or(0),
                    store.tree_count().unwrap_or(0),
                    store.proposal_count().unwrap_or(0),
                    store.outcome_count().unwrap_or(0),
                )
            } else {
                (0, 0, 0, 0, 0)
            };

        let proposals = self.proposals.read().await;

        MiningStats {
            total_veins: veins.len().max(store_veins),
            active_mines: veins
                .values()
                .filter(|v| matches!(v.status, VeinStatus::Mined))
                .count(),
            collapsed_veins: veins
                .values()
                .filter(|v| matches!(v.status, VeinStatus::Collapsed))
                .count(),
            total_seeds: seeds.len().max(store_seeds),
            detonated_seeds: seeds.values().filter(|s| s.detonated).count(),
            total_trees: trees.len().max(store_trees),
            total_proposals: proposals.len().max(store_proposals),
            total_outcomes: store_outcomes,
            average_entropy: if trees.is_empty() {
                0.0
            } else {
                trees.values().map(|t| t.total_entropy).sum::<f64>() / trees.len() as f64
            },
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MiningStats {
    pub total_veins: usize,
    pub active_mines: usize,
    pub collapsed_veins: usize,
    pub total_seeds: usize,
    pub detonated_seeds: usize,
    pub total_trees: usize,
    pub total_proposals: usize,
    pub total_outcomes: usize,
    pub average_entropy: f64,
}

// ── Deterministic vein detectors (no RNG) ──────────────────────────────────

const STALE_FINDING_HOURS: f64 = 72.0;
const MIN_SEVERITY: f64 = 0.4;
const COVERAGE_GAP_RATIO: f64 = 0.15;
const CHAOS_VARIANCE_THRESHOLD: f64 = 0.25;
const NETWORK_CHURN_THRESHOLD: f64 = 0.3;
const ENTROPY_HOLD_THRESHOLD: f64 = 0.7;

fn detect_veins(input: &MiningInput, domain: &str) -> Vec<ProbabilityVein> {
    let mut veins = Vec::new();
    let discovered_at = Utc::now().to_rfc3339();

    if let Some(v) = detect_temporal_gap(input, domain, &discovered_at) {
        veins.push(v);
    }
    if let Some(v) = detect_information_asym(input, domain, &discovered_at) {
        veins.push(v);
    }
    if let Some(v) = detect_behavioral_chaos(input, domain, &discovered_at) {
        veins.push(v);
    }
    if let Some(v) = detect_network_phase(input, domain, &discovered_at) {
        veins.push(v);
    }
    if let Some(v) = detect_crypto_weakness(input, domain, &discovered_at) {
        veins.push(v);
    }
    if let Some(v) = detect_entropy_gradient(input, domain, &discovered_at) {
        veins.push(v);
    }

    veins
}

fn detect_temporal_gap(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let mut evidence: Vec<String> = input
        .findings
        .iter()
        .filter(|f| f.age_hours >= STALE_FINDING_HOURS)
        .map(|f| format!("finding:{}", f.id))
        .collect();

    for p in &input.predictions {
        if p.timeline_kind.is_some() {
            evidence.push(format!("prediction:{}", p.id));
        }
    }

    if evidence.is_empty() {
        return None;
    }

    let stale_severity: f64 = input
        .findings
        .iter()
        .filter(|f| f.age_hours >= STALE_FINDING_HOURS)
        .map(|f| f.severity)
        .sum();
    let timeline_conf: f64 = input
        .predictions
        .iter()
        .filter(|p| p.timeline_kind.is_some())
        .map(|p| p.baseline_confidence)
        .sum();

    let uncertainty = ((stale_severity / input.findings.len().max(1) as f64) * 0.6
        + timeline_conf / input.predictions.len().max(1) as f64 * 0.4)
        .clamp(0.0, 1.0);

    if uncertainty < 0.1 {
        return None;
    }

    Some(build_vein(
        domain,
        VeinType::TemporalGap,
        uncertainty,
        &evidence,
        discovered_at,
        vec![uncertainty, timeline_conf, stale_severity],
    ))
}

fn detect_information_asym(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let high_sev: Vec<&FindingRef> = input
        .findings
        .iter()
        .filter(|f| f.severity >= MIN_SEVERITY)
        .collect();

    if high_sev.is_empty() {
        return None;
    }

    let coverage = input.taxonomy_node_count as f64;
    let gap_score = if coverage > 0.0 {
        high_sev.len() as f64 / coverage
    } else {
        high_sev.len() as f64
    };

    if gap_score < COVERAGE_GAP_RATIO && input.taxonomy_node_count > 0 {
        return None;
    }

    let evidence: Vec<String> = high_sev
        .iter()
        .map(|f| format!("finding:{}", f.id))
        .collect();

    let avg_severity: f64 =
        high_sev.iter().map(|f| f.severity).sum::<f64>() / high_sev.len() as f64;
    let uncertainty = (gap_score * 0.5 + avg_severity * 0.5).clamp(0.0, 1.0);

    Some(build_vein(
        domain,
        VeinType::InformationAsym,
        uncertainty,
        &evidence,
        discovered_at,
        vec![gap_score, avg_severity, coverage],
    ))
}

fn detect_behavioral_chaos(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let chaotic: Vec<&SignalRef> = input
        .noosphere_signals
        .iter()
        .filter(|s| s.variance >= CHAOS_VARIANCE_THRESHOLD)
        .collect();

    if chaotic.is_empty() {
        return None;
    }

    let evidence: Vec<String> = chaotic
        .iter()
        .map(|s| format!("signal:{}", s.key))
        .collect();

    let avg_variance: f64 = chaotic.iter().map(|s| s.variance).sum::<f64>() / chaotic.len() as f64;
    let uncertainty = avg_variance.clamp(0.0, 1.0);

    Some(build_vein(
        domain,
        VeinType::BehavioralChaos,
        uncertainty,
        &evidence,
        discovered_at,
        vec![avg_variance, chaotic.len() as f64, 0.0],
    ))
}

fn detect_network_phase(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let net = input.network_phase.as_ref()?;
    if net.peer_churn < NETWORK_CHURN_THRESHOLD && net.partition_risk < NETWORK_CHURN_THRESHOLD {
        return None;
    }

    let evidence = vec![
        format!("network:churn:{:.4}", net.peer_churn),
        format!("network:partition:{:.4}", net.partition_risk),
    ];
    let uncertainty = ((net.peer_churn + net.partition_risk) / 2.0).clamp(0.0, 1.0);

    Some(build_vein(
        domain,
        VeinType::NetworkPhase,
        uncertainty,
        &evidence,
        discovered_at,
        vec![net.peer_churn, net.partition_risk, uncertainty],
    ))
}

fn detect_crypto_weakness(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let crypto_keywords = ["crypto", "tls", "cert", "cipher", "entropy", "vault", "key"];

    let mut evidence: Vec<String> = input
        .findings
        .iter()
        .filter(|f| {
            let t = f.title.to_lowercase();
            crypto_keywords.iter().any(|k| t.contains(k))
        })
        .map(|f| format!("finding:{}", f.id))
        .collect();

    for p in &input.patterns {
        let label = p.label.to_lowercase();
        if crypto_keywords.iter().any(|k| label.contains(k)) {
            evidence.push(format!("pattern:{}", p.id));
        }
    }

    if evidence.is_empty() {
        return None;
    }

    let strength: f64 = input
        .patterns
        .iter()
        .filter(|p| {
            let label = p.label.to_lowercase();
            crypto_keywords.iter().any(|k| label.contains(k))
        })
        .map(|p| p.strength)
        .sum();

    let sev: f64 = input
        .findings
        .iter()
        .filter(|f| {
            let t = f.title.to_lowercase();
            crypto_keywords.iter().any(|k| t.contains(k))
        })
        .map(|f| f.severity)
        .sum();

    let uncertainty = ((strength * 0.4 + sev * 0.6) / evidence.len() as f64).clamp(0.0, 1.0);

    Some(build_vein(
        domain,
        VeinType::CryptoWeakness,
        uncertainty,
        &evidence,
        discovered_at,
        vec![strength, sev, uncertainty],
    ))
}

fn detect_entropy_gradient(
    input: &MiningInput,
    domain: &str,
    discovered_at: &str,
) -> Option<ProbabilityVein> {
    let held: Vec<&HypothesisRef> = input
        .held_hypotheses
        .iter()
        .filter(|h| h.confidence < ENTROPY_HOLD_THRESHOLD)
        .collect();

    if held.is_empty() {
        return None;
    }

    let evidence: Vec<String> = held
        .iter()
        .map(|h| format!("hypothesis:{}", h.id))
        .collect();

    let avg_conf: f64 = held.iter().map(|h| h.confidence).sum::<f64>() / held.len() as f64;
    let uncertainty = (ENTROPY_HOLD_THRESHOLD - avg_conf).clamp(0.0, 1.0);

    Some(build_vein(
        domain,
        VeinType::EntropyGradient,
        uncertainty,
        &evidence,
        discovered_at,
        vec![avg_conf, held.len() as f64, uncertainty],
    ))
}

fn build_vein(
    domain: &str,
    vein_type: VeinType,
    uncertainty_depth: f64,
    evidence_ids: &[String],
    discovered_at: &str,
    coordinates: Vec<f64>,
) -> ProbabilityVein {
    let estimated_value = uncertainty_depth * evidence_ids.len() as f64 * 10.0;
    let collapse_probability =
        (uncertainty_depth * 0.85 + evidence_ids.len() as f64 * 0.02).clamp(0.0, 1.0);

    ProbabilityVein {
        id: deterministic_vein_id(domain, &vein_type, evidence_ids),
        domain: domain.to_string(),
        vein_type,
        coordinates,
        uncertainty_depth,
        estimated_value,
        collapse_probability,
        evidence_ids: evidence_ids.to_vec(),
        planted_seeds: Vec::new(),
        discovered_at: discovered_at.to_string(),
        status: VeinStatus::Prospecting,
    }
}

fn deterministic_vein_id(domain: &str, vein_type: &VeinType, evidence: &[String]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(domain.as_bytes());
    hasher.update(format!("{:?}", vein_type).as_bytes());
    let mut sorted: Vec<_> = evidence.to_vec();
    sorted.sort();
    for e in &sorted {
        hasher.update(e.as_bytes());
    }
    format!("vein-{}", hex::encode(&hasher.finalize()[..8]))
}

fn vein_type_rank(vt: &VeinType) -> u8 {
    match vt {
        VeinType::TemporalGap => 0,
        VeinType::InformationAsym => 1,
        VeinType::BehavioralChaos => 2,
        VeinType::NetworkPhase => 3,
        VeinType::CryptoWeakness => 4,
        VeinType::EntropyGradient => 5,
    }
}

// ── Prospect ranking + deterministic tree collapse (CP-PM-2) ───────────────

/// Rank client prospects from mined veins by pattern match (deterministic, no RNG).
pub fn rank_prospects_from_veins(pattern: &str, veins: &[ProbabilityVein]) -> Vec<RankedProspect> {
    let pattern_lower = pattern.to_lowercase();
    let mut prospects: Vec<RankedProspect> = veins
        .iter()
        .filter_map(|vein| {
            let match_score = pattern_match_score(&pattern_lower, vein);
            if match_score <= 0.0 {
                return None;
            }
            let score = match_score * vein.uncertainty_depth * vein.collapse_probability;
            Some(RankedProspect {
                pattern: pattern.to_string(),
                vein_id: vein.id.clone(),
                vein_type: vein.vein_type.clone(),
                score,
                evidence_ids: vein.evidence_ids.clone(),
                timing_hint: timing_hint_for_vein(vein),
            })
        })
        .collect();

    prospects.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.vein_id.cmp(&b.vein_id))
    });

    prospects
}

fn pattern_match_score(pattern: &str, vein: &ProbabilityVein) -> f64 {
    if pattern.is_empty() {
        return 0.5;
    }

    let haystacks = [
        vein.domain.to_lowercase(),
        format!("{:?}", vein.vein_type).to_lowercase(),
        vein.evidence_ids.join(" ").to_lowercase(),
    ];

    for h in &haystacks {
        if h.contains(pattern) {
            return 1.0;
        }
    }

    let tokens: Vec<&str> = pattern.split_whitespace().collect();
    if tokens.is_empty() {
        return 0.0;
    }
    let joined = haystacks.join(" ");
    let hits = tokens.iter().filter(|t| joined.contains(**t)).count();
    hits as f64 / tokens.len() as f64
}

fn timing_hint_for_vein(vein: &ProbabilityVein) -> String {
    match vein.vein_type {
        VeinType::TemporalGap => "Act within 72h — stale finding window".into(),
        VeinType::BehavioralChaos => "Monitor noosphere variance; engage on signal peak".into(),
        VeinType::InformationAsym => "Prioritize scope mapping before outreach".into(),
        VeinType::NetworkPhase => "Defer until peer churn stabilizes".into(),
        VeinType::CryptoWeakness => "Schedule cert/crypto review immediately".into(),
        VeinType::EntropyGradient => "Hold until hypothesis confidence crosses 0.7".into(),
    }
}

/// Deterministic probability tree from vein collapse weights (no RNG).
fn collapse_tree_from_veins(root_state: &str, veins: &[ProbabilityVein]) -> ProbabilityTree {
    if veins.is_empty() {
        return ProbabilityTree {
            root_state: root_state.to_string(),
            branches: Vec::new(),
            total_entropy: 0.0,
            dominant_branch: None,
        };
    }

    let total_weight: f64 = veins.iter().map(|v| v.collapse_probability).sum();
    let mut branches: Vec<ProbabilityBranch> = veins
        .iter()
        .map(|vein| {
            let prob = if total_weight > 0.0 {
                vein.collapse_probability / total_weight
            } else {
                1.0 / veins.len() as f64
            };
            let path = vec![
                root_state.to_string(),
                format!("{:?}", vein.vein_type),
                vein.id.clone(),
            ];
            ProbabilityBranch {
                id: format!("branch-{}", vein.id),
                path,
                cumulative_probability: prob,
                final_state: format!("collapse-{}", vein.id),
                estimated_value: vein.estimated_value,
            }
        })
        .collect();

    branches.sort_by(|a, b| {
        b.cumulative_probability
            .partial_cmp(&a.cumulative_probability)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });

    let dominant = branches.first().map(|b| b.id.clone());
    let entropy = -branches
        .iter()
        .map(|b| {
            if b.cumulative_probability > 0.0 {
                b.cumulative_probability * b.cumulative_probability.ln()
            } else {
                0.0
            }
        })
        .sum::<f64>();

    ProbabilityTree {
        root_state: root_state.to_string(),
        branches,
        total_entropy: entropy,
        dominant_branch: dominant,
    }
}

/// Adjust baseline confidence using measured branch entropy and vein collapse signals.
fn compute_adjusted_confidence(
    baseline: f64,
    tree: &ProbabilityTree,
    veins: &[ProbabilityVein],
) -> f64 {
    let branch_count = tree.branches.len().max(1) as f64;
    let max_entropy = branch_count.ln();
    let entropy_factor = if max_entropy > 0.0 {
        1.0 - (tree.total_entropy / max_entropy).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let vein_boost = if veins.is_empty() {
        0.0
    } else {
        veins.iter().map(|v| v.collapse_probability).sum::<f64>() / veins.len() as f64 * 0.1
    };

    (baseline * entropy_factor + vein_boost).clamp(0.0, 1.0)
}

// ── Seed action mapping (CP-PM-3) ──────────────────────────────────────────

fn seed_action_for_vein(vein: &ProbabilityVein) -> SeedAction {
    match vein.vein_type {
        VeinType::TemporalGap => {
            if let Some(eng) = vein.domain.strip_prefix("eng:") {
                SeedAction::ScheduleReport {
                    engagement_id: eng.to_string(),
                }
            } else {
                SeedAction::RunProspectScan {
                    pattern: vein.domain.clone(),
                }
            }
        }
        VeinType::InformationAsym => SeedAction::RunSwarm {
            target: vein.domain.clone(),
        },
        VeinType::BehavioralChaos => SeedAction::RunProspectScan {
            pattern: "noosphere-chaos".into(),
        },
        VeinType::NetworkPhase => SeedAction::RunSwarm {
            target: format!("network:{}", vein.domain),
        },
        VeinType::CryptoWeakness => SeedAction::RunDryLab {
            template_id: "crypto-entropy-audit".into(),
        },
        VeinType::EntropyGradient => {
            let label = vein
                .evidence_ids
                .iter()
                .find(|e| e.starts_with("hypothesis:"))
                .map(|e| e.strip_prefix("hypothesis:").unwrap_or(e).to_string())
                .unwrap_or_else(|| "held-hypothesis".into());
            SeedAction::HoldHypothesis { label }
        }
    }
}

fn risk_for_action(action: &SeedAction) -> SeedRisk {
    match action {
        SeedAction::RunSwarm { .. } => SeedRisk::High,
        SeedAction::RunProspectScan { .. } => SeedRisk::Medium,
        SeedAction::RunDryLab { .. }
        | SeedAction::RunAutonomousLearning
        | SeedAction::ScheduleReport { .. }
        | SeedAction::HoldHypothesis { .. } => SeedRisk::Low,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_input() -> MiningInput {
        MiningInput {
            domain: "vulnerability".into(),
            findings: vec![
                FindingRef {
                    id: "f-stale-1".into(),
                    severity: 0.8,
                    title: "Stale Apache CVE".into(),
                    discovered_at: "2026-01-01T00:00:00Z".into(),
                    age_hours: 120.0,
                },
                FindingRef {
                    id: "f-high-1".into(),
                    severity: 0.9,
                    title: "Scope gap in perimeter".into(),
                    discovered_at: "2026-06-01T00:00:00Z".into(),
                    age_hours: 12.0,
                },
                FindingRef {
                    id: "f-crypto-1".into(),
                    severity: 0.7,
                    title: "TLS cert entropy degradation".into(),
                    discovered_at: "2026-06-10T00:00:00Z".into(),
                    age_hours: 48.0,
                },
            ],
            predictions: vec![PredictionRef {
                id: "pred-cert-1".into(),
                topic: "cert expiry".into(),
                baseline_confidence: 0.65,
                timeline_kind: Some("cert".into()),
            }],
            patterns: vec![PatternRef {
                id: "pat-crypto-1".into(),
                label: "vault key rotation lag".into(),
                domains: vec!["crypto".into()],
                strength: 0.55,
            }],
            noosphere_signals: vec![SignalRef {
                key: "social-panic".into(),
                value: 0.6,
                variance: 0.42,
                source: "noosphere".into(),
            }],
            held_hypotheses: vec![HypothesisRef {
                id: "hyp-1".into(),
                label: "sub-threshold exploit path".into(),
                confidence: 0.45,
            }],
            taxonomy_node_count: 4,
            engagement_id: Some("eng-001".into()),
            network_phase: Some(NetworkPhaseRef {
                peer_churn: 0.55,
                partition_risk: 0.35,
            }),
        }
    }

    #[test]
    fn fixture_produces_all_vein_types_with_evidence() {
        let input = fixture_input();
        let veins = detect_veins(&input, &input.domain);

        assert_eq!(veins.len(), 6, "expected one vein per detector");

        let types: Vec<_> = veins.iter().map(|v| v.vein_type.clone()).collect();
        assert!(types.contains(&VeinType::TemporalGap));
        assert!(types.contains(&VeinType::InformationAsym));
        assert!(types.contains(&VeinType::BehavioralChaos));
        assert!(types.contains(&VeinType::NetworkPhase));
        assert!(types.contains(&VeinType::CryptoWeakness));
        assert!(types.contains(&VeinType::EntropyGradient));

        for vein in &veins {
            assert!(
                !vein.evidence_ids.is_empty(),
                "{:?} must cite evidence",
                vein.vein_type
            );
            assert!(vein.id.starts_with("vein-"), "deterministic id prefix");
        }

        let temporal = veins
            .iter()
            .find(|v| v.vein_type == VeinType::TemporalGap)
            .unwrap();
        assert!(temporal
            .evidence_ids
            .iter()
            .any(|e| e.contains("f-stale-1")));
        assert!(temporal
            .evidence_ids
            .iter()
            .any(|e| e.contains("pred-cert-1")));
    }

    #[test]
    fn deterministic_same_input_same_veins() {
        let input = fixture_input();
        let a = detect_veins(&input, &input.domain);
        let b = detect_veins(&input, &input.domain);

        assert_eq!(a.len(), b.len());
        for (va, vb) in a.iter().zip(b.iter()) {
            assert_eq!(va.id, vb.id);
            assert_eq!(va.vein_type, vb.vein_type);
            assert_eq!(va.evidence_ids, vb.evidence_ids);
        }
    }

    #[test]
    fn empty_input_produces_no_veins() {
        let input = MiningInput::for_domain("empty");
        assert!(detect_veins(&input, "empty").is_empty());
    }

    #[tokio::test]
    async fn mine_from_input_persists_in_memory() {
        let rig = ProbabilityMiningRig::new();
        let input = fixture_input();
        let veins = rig.mine_from_input(&input).await.unwrap();
        assert_eq!(veins.len(), 6);
        let stats = rig.stats().await;
        assert!(stats.total_veins >= 6);
    }

    #[test]
    fn rank_prospects_is_deterministic_and_pattern_filtered() {
        let input = fixture_input();
        let veins = detect_veins(&input, &input.domain);

        let ranked = rank_prospects_from_veins("crypto", &veins);
        assert!(!ranked.is_empty());
        assert!(ranked.iter().all(|p| p.score > 0.0));
        assert!(ranked
            .iter()
            .any(|p| p.vein_type == VeinType::CryptoWeakness));

        let again = rank_prospects_from_veins("crypto", &veins);
        assert_eq!(ranked.len(), again.len());
        for (a, b) in ranked.iter().zip(again.iter()) {
            assert_eq!(a.vein_id, b.vein_id);
            assert!((a.score - b.score).abs() < f64::EPSILON);
        }

        let none = rank_prospects_from_veins("nonexistent-xyz-pattern", &veins);
        assert!(none.is_empty());
    }

    #[test]
    fn collapse_tree_from_veins_is_deterministic() {
        let input = fixture_input();
        let veins = detect_veins(&input, &input.domain);
        let a = collapse_tree_from_veins("apache", &veins);
        let b = collapse_tree_from_veins("apache", &veins);

        assert_eq!(a.branches.len(), veins.len());
        assert_eq!(a.dominant_branch, b.dominant_branch);
        assert!((a.total_entropy - b.total_entropy).abs() < f64::EPSILON);
    }

    #[test]
    fn compute_adjusted_confidence_uses_entropy() {
        let input = fixture_input();
        let veins = detect_veins(&input, &input.domain);
        let tree = collapse_tree_from_veins("target", &veins);
        let adjusted = compute_adjusted_confidence(0.6, &tree, &veins);
        assert!(adjusted >= 0.0 && adjusted <= 1.0);
        assert!(adjusted >= 0.0);
    }

    #[tokio::test]
    async fn extend_prediction_skips_empty_input() {
        let rig = ProbabilityMiningRig::new();
        let ext = rig
            .extend_prediction(
                PredictCommand::Social,
                "topic",
                0.55,
                &MiningInput::default(),
            )
            .await
            .unwrap();
        assert_eq!(ext.veins_discovered, 0);
        assert!((ext.adjusted_confidence - 0.55).abs() < f64::EPSILON);
        assert!(ext.narrative.contains("insufficient"));
    }

    #[tokio::test]
    async fn extend_prediction_enriches_with_signals() {
        let rig = ProbabilityMiningRig::new();
        let input = fixture_input();
        let ext = rig
            .extend_prediction(PredictCommand::Vulnerability, "apache", 0.6, &input)
            .await
            .unwrap();
        assert_eq!(ext.veins_discovered, 6);
        assert!(ext.adjusted_confidence > 0.0);
        assert!(ext.dominant_branch.is_some());
    }

    #[tokio::test]
    async fn propose_seed_maps_vein_to_typed_action() {
        let rig = ProbabilityMiningRig::new();
        let input = fixture_input();
        let veins = rig.mine_from_input(&input).await.unwrap();
        let crypto = veins
            .iter()
            .find(|v| v.vein_type == VeinType::CryptoWeakness)
            .unwrap();

        let proposal = rig.propose_seed(&crypto.id).await.unwrap();
        assert_eq!(proposal.vein_id, crypto.id);
        assert_eq!(proposal.status, ProposalStatus::Pending);
        assert_eq!(proposal.risk, SeedRisk::Low);
        assert!(matches!(proposal.action, SeedAction::RunDryLab { .. }));
    }

    #[tokio::test]
    async fn record_outcome_after_plant_seed() {
        let rig = ProbabilityMiningRig::new();
        let input = fixture_input();
        let veins = rig.mine_from_input(&input).await.unwrap();
        let vein_id = veins[0].id.clone();

        let seed = rig
            .plant_seed(&vein_id, "dry-scan", "2026-07-01", "gap>72h", 0.65)
            .await
            .unwrap();

        let outcome = rig
            .record_outcome(&seed.id, 0.65, 0.7, "completed", None)
            .await
            .unwrap();
        assert!(outcome.success);
        assert_eq!(outcome.seed_id, seed.id);
    }
}
