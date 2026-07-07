// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::*;
use crate::aesthetic_void::{AestheticVoid, SubjectType};
use crate::aether_core::AetherCore;
use crate::akashic_ledger::AkashicLedger;
use crate::alerting::{Alert, AlertRouting, AlertSeverity, AlertingSystem};
use crate::approval_gate::ApprovalGate;
use crate::autonomous_learner::AutonomousLearner;
use crate::backup_engine::BackupEngine;
use crate::chrysalis_protocol::{ChrysalisProtocol, Phenotype};
use crate::client_prospector::ClientProspector;
use crate::config::Config;
use crate::crypt_engine::CryptEngine;
use crate::dreaming_engine::DreamingEngine;
use crate::dry_test::DryTest;
use crate::genesis_kernel::GenesisKernel;
use crate::gui_layout_registry::GuiLayoutRegistry;
use crate::hardware_interface::HardwareInterface;
use crate::holo_image::{HoloImage, PeerState};
use crate::hypergraph_cortex::HypergraphCortex;
use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use crate::lab_forge::LabForge;
use crate::liminal_interface::LiminalInterface;
use crate::local_ai::LocalAI;
use crate::memory_compressor::{self, measure_entropy};
use crate::metrics_exporter::MetricsExporter;
use crate::model_registry::ModelRegistry;
use crate::mythogenesis_engine::MythogenesisEngine;
use crate::noospheric_cortex::{NoosphericCortex, SignalDomain};
use crate::patch_engine::PatchEngine;
use crate::pattern_recognizer::PatternRecognizer;
use crate::pos_audit::{PosAudit, TerminalProfile};
use crate::predictive_engine::PredictiveEngine;
use crate::probability_mining::probability_store::ProbabilityStore;
use crate::probability_mining::{
    FindingRef, HypothesisRef, MiningInput, NetworkPhaseRef, PatternRef, PredictCommand,
    PredictionRef, ProbabilityMiningRig, SeedAction, SeedProposal, SeedRisk, SignalRef,
};
use crate::quantum_bloom::QuantumBloom;
use crate::quantum_ml::QuantumML;
use crate::rbac::{Permission, RBAC};
use crate::report_generator::EngagementPackResult;
use crate::report_generator::ReportGenerator;
use crate::sanitize::Sanitizer;
use crate::search_index::{SearchDocument, SearchIndex};
use crate::superposition_store::{self, SuperpositionStore};
use crate::swarm::scribe::{engagement_pack_ws_payload, AuditCompleteEvent, ScribeBot};
use crate::swarm::SwarmController;
use crate::swarm_forge::SwarmForge;
use crate::swarm_scaler::SwarmScaler;
use crate::symbiogenesis::{PartnerType, SymbiogenesisProtocol};
use crate::task_executor::TaskExecutor;
use crate::the_healer::TheHealer;
use crate::the_vault::TheVault;
use crate::vault_memory::{MemoryTier, VaultMemory};
use crate::webhook_dispatcher::{WebhookDispatcher, WebhookEvent};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;

use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{debug, error, info, warn};
use serde_json::json;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{broadcast, mpsc, oneshot, RwLock};
use uuid::Uuid;

/// The Biomind is the living organism. It owns all organs.
/// But it does NOT share mutable state. It processes messages sequentially.
/// This is the Actor Model. No Arc<RwLock<Biomind>>. No lifetime hell.

pub struct Biomind {
    config: Config,
    genesis: GenesisKernel,
    cortex: HypergraphCortex,
    quantum: QuantumML,
    ai: LocalAI,
    aether: AetherCore,
    healer: TheHealer,
    forge: SwarmForge,
    dreamer: DreamingEngine,
    hardware: HardwareInterface,
    vault: TheVault,
    swarm: SwarmController,
    taxonomy: KnowledgeTaxonomy,
    approval_gate: ApprovalGate,
    patch_engine: PatchEngine,
    report_gen: ReportGenerator,
    scribe: ScribeBot,
    prospector: ClientProspector,
    dry_test: DryTest,
    learner: AutonomousLearner,
    holo: HoloImage,
    vault_memory: VaultMemory,
    bloom: QuantumBloom,
    superposition: SuperpositionStore,
    crypt: CryptEngine,
    predictor: PredictiveEngine,
    pattern_recognizer: PatternRecognizer,
    models: ModelRegistry,
    lab_forge: LabForge,
    gui_layout: GuiLayoutRegistry,
    pos_audit: PosAudit,
    rbac: RBAC,
    search_index: SearchIndex,
    metrics_exporter: MetricsExporter,
    webhook_dispatcher: WebhookDispatcher,
    alerting: AlertingSystem,
    akashic: AkashicLedger,
    noosphere: NoosphericCortex,
    chrysalis: ChrysalisProtocol,
    symbiogenesis: SymbiogenesisProtocol,
    aesthetic_void: AestheticVoid,
    probability_mining: ProbabilityMiningRig,
    mythogenesis: MythogenesisEngine,
    liminal: LiminalInterface,
    pending_seed_approvals: HashMap<String, String>,
    last_seed_dispatch: Option<String>,
    start_time: Instant,
    event_tx: broadcast::Sender<String>,
}

impl Biomind {
    pub async fn new(config: Config, event_tx: broadcast::Sender<String>) -> Result<Self> {
        info!("AWAKENING BIOTEKENGINE ORGANISM...");

        let genesis = GenesisKernel::new(&config);
        let cortex = HypergraphCortex::new(&config)?;
        let quantum = QuantumML::new(&config);
        let ai = LocalAI::new(&config).await?;
        let aether = AetherCore::new(&config);
        let healer = TheHealer::new(&config);
        let forge = SwarmForge::new(&config);
        let dreamer = DreamingEngine::new(&config);
        let hardware = HardwareInterface::new(&config);
        let vault = TheVault::new(&config.vault.key_path, &config.vault.data_dir)?;
        let swarm = SwarmController::new(&config.swarm, aether.get_bus()).await?;
        let taxonomy = KnowledgeTaxonomy::new(&config)?;
        let approval_gate = ApprovalGate::new();
        let patch_engine = PatchEngine::new(&config);
        let report_gen = ReportGenerator::new(&config);
        let scribe = ScribeBot::new(&config);
        let prospector = ClientProspector::new(taxonomy.clone());
        let dry_test = DryTest::new(&config);
        let learner = AutonomousLearner::new(&config, taxonomy.clone(), ai.clone());
        let holo = HoloImage::new(4);
        let vault_memory = VaultMemory::open(&config.vault.data_dir)?;
        let bloom = QuantumBloom::new(1024, 0.01);
        let superposition = SuperpositionStore::new();
        let crypt = CryptEngine::new(&config.vault.key_path)?;
        let predictor = PredictiveEngine::new(Some(ai.clone()));
        let pattern_recognizer = PatternRecognizer::new();
        let models = ModelRegistry::new(None)?;
        let lab_forge = LabForge::new();
        let gui_layout = GuiLayoutRegistry::open(&config.vault.data_dir)?;
        let _ = gui_layout.default_layout();
        let pos_audit = PosAudit::new();
        let search_index = SearchIndex::new(&config.vault.data_dir)?;
        let metrics_exporter = MetricsExporter::new(SocketAddr::from(([0, 0, 0, 0], 9090)));
        metrics_exporter.start().await?;
        let webhook_dispatcher = WebhookDispatcher::new();
        webhook_dispatcher.start_processor().await;
        let alerting = AlertingSystem::new(AlertRouting::default());
        let akashic = AkashicLedger::new();
        let noosphere = NoosphericCortex::new();
        let chrysalis = ChrysalisProtocol::new();
        let symbiogenesis = SymbiogenesisProtocol::new();
        let aesthetic_void = AestheticVoid::new();
        let probability_mining = ProbabilityMiningRig::new();
        let mythogenesis = MythogenesisEngine::new();
        let liminal = LiminalInterface::new();
        let mut rbac = RBAC::new();
        let _ = rbac.authenticate("admin", "changeme");

        info!("ALL ORGANS INITIALIZED. ORGANISM IS ALIVE.");

        Ok(Biomind {
            config,
            genesis,
            cortex,
            quantum,
            ai,
            aether,
            healer,
            forge,
            dreamer,
            hardware,
            vault,
            swarm,
            taxonomy,
            approval_gate,
            patch_engine,
            report_gen,
            scribe,
            prospector,
            dry_test,
            learner,
            holo,
            vault_memory,
            bloom,
            superposition,
            crypt,
            predictor,
            pattern_recognizer,
            models,
            lab_forge,
            gui_layout,
            pos_audit,
            rbac,
            search_index,
            metrics_exporter,
            webhook_dispatcher,
            alerting,
            akashic,
            noosphere,
            chrysalis,
            symbiogenesis,
            aesthetic_void,
            probability_mining,
            mythogenesis,
            liminal,
            pending_seed_approvals: HashMap::new(),
            last_seed_dispatch: None,
            start_time: Instant::now(),
            event_tx,
        })
    }

    fn emit_ws(&self, event_type: &str, data: serde_json::Value) {
        self.emit_typed(event_type, data);
    }

    fn emit_typed(&self, event_type: &str, data: serde_json::Value) {
        let msg = json!({ "type": event_type, "data": data }).to_string();
        let _ = self.event_tx.send(msg);
    }

    fn emit_gui_layout_snapshot(&self) {
        if let Ok(layout) = self.gui_layout.snapshot() {
            self.emit_typed("gui_layout_snapshot", layout);
        }
    }

    fn finish_audit(&self, engagement_id: &str) -> EngagementPackResult {
        let findings = self.cortex.get_all_findings();
        let pack = self.scribe.handle_audit_complete(AuditCompleteEvent {
            engagement_id: engagement_id.to_string(),
            findings: &findings,
            cortex: &self.cortex,
        });
        let mut payload = engagement_pack_ws_payload(&pack);
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("report".to_string(), json!(pack.assessment));
            obj.insert("path".to_string(), json!(pack.assessment_path));
            obj.insert("length".to_string(), json!(pack.assessment.len()));
        }
        self.emit_typed("audit_report_ready", payload);
        pack
    }

    fn emit_swarm_data_progress(
        &self,
        phase: &str,
        tasks_done: usize,
        tasks_total: usize,
        findings_count: usize,
        output_bytes: usize,
    ) {
        self.emit_typed(
            "swarm_data_progress",
            json!({
                "phase": phase,
                "tasks_done": tasks_done,
                "tasks_total": tasks_total,
                "findings_count": findings_count,
                "output_bytes": output_bytes,
            }),
        );
    }

    async fn execute_swarm_tasks(&self, tasks: Vec<SwarmTask>) -> Vec<TaskResult> {
        TaskExecutor::execute_batch(tasks).await
    }

    async fn ingest_findings_from_result(
        &mut self,
        result: &TaskResult,
        source: &str,
    ) -> Vec<crate::hypergraph_cortex::Finding> {
        let mut ingested = Vec::new();
        for finding in &result.findings {
            let filtered = self.quantum.filter_finding(finding);
            if filtered.confidence >= 0.7 {
                self.cortex.add_finding(&filtered).ok();
                let _ = self.index_finding(&filtered).await;
                self.taxonomy.store_pattern(&filtered).ok();
                let _ = self
                    .webhook_dispatcher
                    .dispatch(WebhookEvent::FindingDiscovered {
                        finding_id: filtered.id.clone(),
                        target: filtered.target.clone(),
                        severity: format!("{:?}", filtered.severity),
                        title: filtered.title.clone(),
                        description: filtered.description.clone(),
                        confidence: filtered.confidence,
                    })
                    .await;
                if matches!(
                    filtered.severity,
                    crate::hypergraph_cortex::Severity::Critical
                        | crate::hypergraph_cortex::Severity::High
                ) {
                    let _ = self
                        .alerting
                        .send(Alert::new(
                            AlertSeverity::Critical,
                            source,
                            &filtered.title,
                            &filtered.description,
                        ))
                        .await;
                }
                ingested.push(filtered);
            } else if filtered.confidence > 0.0 {
                self.superposition
                    .hold(&filtered.title, filtered.confidence);
            }
        }
        ingested
    }

    const MIN_SERIES_POINTS: usize = 2;

    async fn build_mining_input(
        &mut self,
        domain: &str,
        engagement_id: Option<String>,
    ) -> MiningInput {
        let now = Utc::now();
        let findings: Vec<FindingRef> = self
            .cortex
            .get_all_findings()
            .iter()
            .map(|f| {
                let age_hours = (now - f.discovered_at).num_seconds() as f64 / 3600.0;
                FindingRef {
                    id: f.id.clone(),
                    severity: severity_to_f64(&f.severity),
                    title: f.title.clone(),
                    discovered_at: f.discovered_at.to_rfc3339(),
                    age_hours,
                }
            })
            .collect();

        let predictions: Vec<PredictionRef> = self
            .cortex
            .get_all_predictions()
            .iter()
            .map(|p| {
                let technique = p.technique.to_lowercase();
                let timeline_kind = if technique.contains("cert") {
                    Some("cert".into())
                } else if technique.contains("patch") {
                    Some("patch".into())
                } else if technique.contains("timeline") {
                    Some("timeline".into())
                } else {
                    None
                };
                PredictionRef {
                    id: p.id.clone(),
                    topic: p.target.clone(),
                    baseline_confidence: p.confidence,
                    timeline_kind,
                }
            })
            .collect();

        let patterns_raw = self
            .pattern_recognizer
            .extract_from_hypergraph(&self.cortex);
        let patterns: Vec<PatternRef> = patterns_raw
            .iter()
            .map(|p| PatternRef {
                id: p.id.clone(),
                label: p.description.clone(),
                domains: vec![p.source_domain.clone(), p.target_domain.clone()],
                strength: p.confidence,
            })
            .collect();

        let signals_raw = self.noosphere.latest_signals(200).await;
        let noosphere_signals: Vec<SignalRef> = signals_raw
            .iter()
            .map(|s| SignalRef {
                key: s.id.clone(),
                value: s.intensity,
                variance: (s.entropy / 8.0).clamp(0.0, 1.0),
                source: format!("{}:{}", s.domain.as_str(), s.source),
            })
            .collect();

        let held_hypotheses: Vec<HypothesisRef> = self
            .superposition
            .pending()
            .iter()
            .map(|h| HypothesisRef {
                id: h.id.to_string(),
                label: h.label.clone(),
                confidence: h.confidence,
            })
            .collect();

        MiningInput {
            domain: domain.to_string(),
            findings,
            predictions,
            patterns,
            noosphere_signals,
            held_hypotheses,
            taxonomy_node_count: self.taxonomy.search("").len(),
            engagement_id,
            network_phase: self.compute_network_phase(),
        }
    }

    fn compute_network_phase(&self) -> Option<NetworkPhaseRef> {
        if self.holo.peers.is_empty() {
            return None;
        }
        let total = self.holo.peers.len() as f64;
        let complete = self
            .holo
            .peers
            .values()
            .filter(|p| p.state == PeerState::Complete)
            .count() as f64;
        let error = self
            .holo
            .peers
            .values()
            .filter(|p| p.state == PeerState::Error)
            .count() as f64;
        let absorbed = self
            .holo
            .peers
            .values()
            .filter(|p| p.absorbed_from.is_some())
            .count() as f64;
        Some(NetworkPhaseRef {
            peer_churn: ((complete + absorbed) / total).clamp(0.0, 1.0),
            partition_risk: (error / total).clamp(0.0, 1.0),
        })
    }

    async fn noosphere_time_series(
        &self,
        domain: SignalDomain,
        min_points: usize,
    ) -> Option<Vec<(DateTime<Utc>, f64)>> {
        let signals = self.noosphere.latest_signals(500).await;
        let mut series: Vec<(DateTime<Utc>, f64)> = signals
            .iter()
            .filter(|s| std::mem::discriminant(&s.domain) == std::mem::discriminant(&domain))
            .filter_map(|s| {
                chrono::DateTime::parse_from_rfc3339(&s.timestamp)
                    .ok()
                    .map(|t| (t.with_timezone(&Utc), s.intensity))
            })
            .collect();
        series.sort_by_key(|(t, _)| *t);
        if series.len() >= min_points {
            Some(series)
        } else {
            None
        }
    }

    fn cortex_finding_series(&self, min_points: usize) -> Option<Vec<(DateTime<Utc>, f64)>> {
        let mut findings = self.cortex.get_all_findings();
        if findings.len() < min_points {
            return None;
        }
        findings.sort_by_key(|f| f.discovered_at);
        Some(
            findings
                .iter()
                .map(|f| (f.discovered_at, f.confidence))
                .collect(),
        )
    }

    async fn append_prediction_extension(
        &mut self,
        command: PredictCommand,
        domain: &str,
        target: &str,
        baseline_msg: String,
        baseline_confidence: f64,
        engagement_id: Option<String>,
    ) -> BiomindResponse {
        let input = self.build_mining_input(domain, engagement_id).await;
        match self
            .probability_mining
            .extend_prediction(command, target, baseline_confidence, &input)
            .await
        {
            Ok(ext) => {
                if ext.veins_discovered > 0 {
                    self.emit_ws(
                        "tree_collapsed",
                        json!({
                            "root_state": target,
                            "dominant_branch": ext.dominant_branch,
                            "total_entropy": ext.tree_entropy,
                            "branches": [],
                            "timing_hint": ext.narrative,
                        }),
                    );
                }
                BiomindResponse::Success(format!(
                    "{} | {}",
                    baseline_msg,
                    ProbabilityMiningRig::format_extension_cli(&ext)
                ))
            }
            Err(e) => BiomindResponse::Success(format!(
                "{} | mining extension skipped: {}",
                baseline_msg, e
            )),
        }
    }

    fn seed_proposal_payload(proposal: &SeedProposal) -> serde_json::Value {
        json!({
            "id": proposal.id,
            "proposal_id": proposal.id,
            "vein_id": proposal.vein_id,
            "vein_type": format!("{:?}", proposal.vein_type),
            "action": serde_json::to_value(&proposal.action).unwrap_or(json!(proposal.rationale)),
            "seed_action": proposal.action,
            "risk": format!("{:?}", proposal.risk),
            "risk_level": format!("{:?}", proposal.risk),
            "confidence": proposal.confidence,
            "status": format!("{:?}", proposal.status).to_lowercase(),
            "proposed_at": proposal.proposed_at,
            "rationale": proposal.rationale,
        })
    }

    fn seed_risk_label(risk: &SeedRisk) -> &'static str {
        match risk {
            SeedRisk::Low => "low",
            SeedRisk::Medium => "medium",
            SeedRisk::High => "high",
        }
    }

    fn emit_probability_vein(&self, vein: &crate::probability_mining::ProbabilityVein) {
        self.emit_ws(
            "probability_vein",
            json!({
                "id": vein.id,
                "domain": vein.domain,
                "vein_type": format!("{:?}", vein.vein_type),
                "uncertainty_depth": vein.uncertainty_depth,
                "evidence_ids": vein.evidence_ids,
                "discovered_at": vein.discovered_at,
            }),
        );
    }

    async fn dispatch_seed_proposal(&mut self, proposal: SeedProposal) -> Result<String> {
        let action_label = serde_json::to_string(&proposal.action)?;
        let trigger = format!("proposal:{}", proposal.id);
        let vein_id = proposal.vein_id.clone();
        let confidence = proposal.confidence;
        let seed = self
            .probability_mining
            .plant_seed(
                &vein_id,
                &action_label,
                &Utc::now().to_rfc3339(),
                &trigger,
                confidence,
            )
            .await?;
        self.last_seed_dispatch = Some(seed.id.clone());

        let approved_payload = Self::seed_proposal_payload(&proposal);
        let dispatch_summary = match &proposal.action {
            SeedAction::RunSwarm { target } => {
                match Box::pin(self.process_command(BiomindCommand::SwarmAttack {
                    target: target.clone(),
                }))
                .await
                {
                    BiomindResponse::Success(m) | BiomindResponse::Error(m) => m,
                    _ => "swarm dispatched".to_string(),
                }
            }
            SeedAction::RunDryLab { template_id } => {
                match Box::pin(self.process_command(BiomindCommand::DryDummyTest {
                    target: template_id.clone(),
                }))
                .await
                {
                    BiomindResponse::Success(m) | BiomindResponse::Error(m) => m,
                    _ => "dry lab dispatched".to_string(),
                }
            }
            SeedAction::RunAutonomousLearning => {
                match Box::pin(self.process_command(BiomindCommand::RunAutonomousLearning)).await {
                    BiomindResponse::Success(m) | BiomindResponse::Error(m) => m,
                    _ => "learning dispatched".to_string(),
                }
            }
            SeedAction::RunProspectScan { pattern } => {
                match Box::pin(self.process_command(BiomindCommand::MineProspect {
                    pattern: pattern.clone(),
                }))
                .await
                {
                    BiomindResponse::Success(m) | BiomindResponse::Error(m) => m,
                    _ => "prospect scan dispatched".to_string(),
                }
            }
            SeedAction::ScheduleReport { engagement_id: _ } => {
                match Box::pin(self.process_command(BiomindCommand::GenerateReport)).await {
                    BiomindResponse::ReportGenerated(r) => {
                        format!("report generated ({} bytes)", r.len())
                    }
                    BiomindResponse::Success(m) | BiomindResponse::Error(m) => m,
                    _ => "report dispatched".to_string(),
                }
            }
            SeedAction::HoldHypothesis { label } => {
                let summary = format!("hypothesis held: {}", label);
                self.superposition.hold(label, confidence);
                summary
            }
        };

        let mut approved = approved_payload;
        if let Some(obj) = approved.as_object_mut() {
            obj.insert("status".to_string(), json!("approved"));
            obj.insert("seed_id".to_string(), json!(seed.id));
        }
        self.emit_ws("seed_approved", approved);
        Ok(format!("seed {} planted | {}", seed.id, dispatch_summary))
    }

    async fn record_seed_outcome_if_pending(&mut self, actual_score: f64, notes: &str) {
        let Some(seed_id) = self.last_seed_dispatch.clone() else {
            return;
        };
        if let Err(e) = self
            .probability_mining
            .record_outcome(&seed_id, 0.7, actual_score, notes, None)
            .await
        {
            warn!("seed outcome record failed for {}: {}", seed_id, e);
        }
        self.last_seed_dispatch = None;
    }

    async fn overnight_probability_pass(&mut self) -> String {
        let input = self.build_mining_input("overnight", None).await;
        let veins = match self.probability_mining.mine_from_input(&input).await {
            Ok(v) => v,
            Err(e) => return format!("overnight mine skipped: {}", e),
        };

        for vein in &veins {
            self.emit_probability_vein(vein);
        }

        let mut auto = 0usize;
        let mut queued = 0usize;
        for vein in veins.iter().take(3) {
            match self.probability_mining.propose_seed(&vein.id).await {
                Ok(proposal) => {
                    self.emit_ws("seed_proposed", Self::seed_proposal_payload(&proposal));
                    if proposal.risk == SeedRisk::Low
                        && matches!(
                            proposal.action,
                            SeedAction::RunDryLab { .. }
                                | SeedAction::RunAutonomousLearning
                                | SeedAction::HoldHypothesis { .. }
                        )
                    {
                        if Box::pin(self.dispatch_seed_proposal(proposal.clone()))
                            .await
                            .is_ok()
                        {
                            auto += 1;
                        }
                    } else {
                        let approval = self
                            .approval_gate
                            .request_approval(
                                &proposal.id,
                                "seed_propose",
                                Self::seed_risk_label(&proposal.risk),
                            )
                            .await;
                        self.pending_seed_approvals
                            .insert(approval.id.clone(), proposal.id.clone());
                        queued += 1;
                    }
                }
                Err(e) => warn!("overnight seed propose failed for {}: {}", vein.id, e),
            }
        }

        format!(
            "overnight mine: {} veins | auto-dispatched {} low-risk dry seeds | {} queued for approval",
            veins.len(),
            auto,
            queued
        )
    }

    async fn ingest_learner_batch_to_noosphere(&self, entries: Vec<(String, String)>) -> usize {
        if entries.is_empty() {
            return 0;
        }
        match self.noosphere.feed_learner_batch(&entries).await {
            Ok(r) => r.node_delta,
            Err(e) => {
                warn!("learner batch noosphere feed failed: {}", e);
                0
            }
        }
    }

    fn findings_to_learner_entries(
        findings: &[crate::hypergraph_cortex::Finding],
    ) -> Vec<(String, String)> {
        findings
            .iter()
            .map(|f| {
                let category = match f.severity {
                    crate::hypergraph_cortex::Severity::Critical
                    | crate::hypergraph_cortex::Severity::High => "infrastructure",
                    crate::hypergraph_cortex::Severity::Medium
                    | crate::hypergraph_cortex::Severity::Low => "network",
                    crate::hypergraph_cortex::Severity::Info => "social",
                };
                (
                    category.to_string(),
                    format!("{} — {}", f.title, f.description),
                )
            })
            .collect()
    }

    /// The main actor loop. Processes one command at a time. No races. No deadlocks.
    pub async fn run(
        mut self,
        mut cmd_rx: mpsc::Receiver<(BiomindCommand, oneshot::Sender<BiomindResponse>)>,
    ) {
        info!("BIOMIND ACTOR LOOP STARTED. AWAITING COMMANDS.");

        while let Some((cmd, resp_tx)) = cmd_rx.recv().await {
            let result = self.process_command(cmd).await;
            let _ = resp_tx.send(result);
        }

        info!("BIOMIND ACTOR LOOP TERMINATED. ORGANISM SLEEPS.");
    }

    async fn process_command(&mut self, cmd: BiomindCommand) -> BiomindResponse {
        match cmd {
            BiomindCommand::InitializeScope { scope } => {
                let scope = scope
                    .lines()
                    .filter_map(|line| Sanitizer::scope_entry(line).ok())
                    .filter(|line| !line.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                self.aether
                    .broadcast(&format!("SCOPE INITIALIZED: {}", scope));
                self.genesis.initialize_scope(&scope);
                let seeds: Vec<_> = self.lab_forge.templates().into_iter().cloned().collect();
                for template in seeds {
                    let _ = self.lab_forge.build(template.id, template.name);
                }
                let _ = self.gui_layout.default_layout();
                self.emit_layout_snapshot();
                self.vault.audit("genesis", "scope_init", &scope).await.ok();
                BiomindResponse::Success(format!(
                    "Scope loaded: {} targets | {} lab seeds",
                    scope.lines().count(),
                    self.lab_forge.active_labs().len()
                ))
            }

            BiomindCommand::Dream => {
                self.aether.broadcast("DREAMING ENGINE ACTIVATING...");
                let hypotheses = match self.dreamer.generate_hypotheses(&self.cortex).await {
                    Ok(h) => h,
                    Err(e) => return BiomindResponse::Error(format!("Dream failed: {}", e)),
                };

                let mut predictions = Vec::new();
                for hypothesis in hypotheses {
                    let filtered = self.quantum.filter_prediction(&hypothesis);
                    if filtered.confidence > 0.6 {
                        self.cortex.add_prediction(&filtered).ok();
                        predictions.push(filtered.clone());
                    }
                }

                self.vault
                    .audit(
                        "dreamer",
                        "dream_cycle",
                        &format!("{} predictions generated", predictions.len()),
                    )
                    .await
                    .ok();
                BiomindResponse::Predictions(predictions)
            }

            BiomindCommand::SwarmAttack { target } => {
                self.aether
                    .broadcast(&format!("SWARM DEPLOYING AGAINST: {}", target));

                if let Some(active) = self.chrysalis.active().await {
                    if !matches!(active.phenotype, Phenotype::Predator) {
                        let _ = self
                            .chrysalis
                            .metamorphose("personality-predator", "swarm stance")
                            .await;
                    }
                }

                let wave_peers = SwarmScaler::wave_size(self.holo.wave_tier.max(4)) as usize;
                for i in 0..wave_peers {
                    let pid = self
                        .holo
                        .add_peer(format!("SCOUT-{:03}", i), self.holo.wave_tier);
                    let _ = self.holo.set_peer_state(pid, PeerState::Active);
                }

                let tools = match self.forge.build_tools(&target, &self.cortex).await {
                    Ok(t) => t,
                    Err(e) => return BiomindResponse::Error(format!("Forge failed: {}", e)),
                };

                let tasks: Vec<SwarmTask> = tools
                    .iter()
                    .enumerate()
                    .map(|(i, tool)| SwarmTask {
                        id: format!("swarm-{}-{}", target, i),
                        task_type: TaskType::HttpProbe,
                        target: target.clone(),
                        payload: tool.clone(),
                        metadata: json!({"method": "GET"}),
                        dry_run: false,
                        requires_approval: true,
                        created_at: Utc::now().to_rfc3339(),
                    })
                    .collect();
                let total = tasks.len();
                let peer_ids: Vec<_> = self.holo.peers.keys().copied().collect();
                for (i, _) in tasks.iter().enumerate() {
                    if let Some(pid) = peer_ids.get(i % peer_ids.len().max(1)) {
                        let _ = self.holo.set_peer_state(*pid, PeerState::Processing);
                    }
                }

                let results = self.execute_swarm_tasks(tasks).await;
                let result_count = results.len();
                let success_count = results.iter().filter(|r| r.success).count();
                let mut all_findings = Vec::new();
                let mut output_bytes = 0usize;
                for (i, result) in results.into_iter().enumerate() {
                    output_bytes += result.stdout.len() + result.stderr.len();
                    let batch = self.ingest_findings_from_result(&result, "swarm").await;
                    all_findings.extend(batch);
                    self.emit_swarm_data_progress(
                        "execute",
                        i + 1,
                        total,
                        all_findings.len(),
                        output_bytes,
                    );
                    self.aether.broadcast(&format!(
                        "Task {}: {} findings | {}",
                        result.task_id,
                        result.findings.len(),
                        if result.success { "OK" } else { "FAIL" }
                    ));
                }

                for (_, peer) in self.holo.peers.iter_mut() {
                    if peer.state == PeerState::Processing || peer.state == PeerState::Active {
                        peer.state = PeerState::Complete;
                    }
                }

                let fed = self
                    .ingest_learner_batch_to_noosphere(Self::findings_to_learner_entries(
                        &all_findings,
                    ))
                    .await;

                let audit_msg = format!(
                    "{} findings against {} | noosphere Δ{}",
                    all_findings.len(),
                    target,
                    fed
                );
                self.vault_commit("swarm", "attack_campaign", &audit_msg)
                    .await;
                let engagement_id = format!("swarm_{}", target.replace('.', "_"));
                let pack = self.finish_audit(&engagement_id);
                let _ = self
                    .vault_commit("scribe", "post_audit_report", &pack.assessment)
                    .await;
                let swarm_score = if result_count == 0 {
                    0.0
                } else {
                    success_count as f64 / result_count as f64
                };
                self.record_seed_outcome_if_pending(
                    swarm_score,
                    &format!(
                        "swarm {} against {} | {} findings",
                        result_count,
                        target,
                        all_findings.len()
                    ),
                )
                .await;
                BiomindResponse::ReportGenerated(pack.assessment)
            }

            BiomindCommand::Heal => {
                self.aether
                    .broadcast("HEALER SCANNING ORGANISM — SHARD ABSORPTION + PEER BIRTH...");
                let health = self.healer.scan_health();
                let peer_ids: Vec<_> = self.holo.peers.keys().copied().collect();
                if peer_ids.len() >= 2 {
                    let dying = peer_ids[0];
                    let survivor = peer_ids[1];
                    if self.holo.absorb_peer(dying, survivor).is_ok() {
                        self.emit_ws(
                            "holo_shard_absorbed",
                            json!({
                                "dying_peer": dying.to_string(),
                                "survivor_peer": survivor.to_string(),
                                "wave_tier": self.holo.wave_tier,
                            }),
                        );
                    }
                }
                let born = 3usize;
                for i in 0..born {
                    let pid = self
                        .holo
                        .add_peer(format!("HEAL-{:03}", i), self.holo.wave_tier);
                    let _ = self.holo.set_peer_state(pid, PeerState::Idle);
                }
                self.vault
                    .audit(
                        "healer",
                        "peer_birth",
                        &format!("{} peers born after shard absorption", born),
                    )
                    .await
                    .ok();
                BiomindResponse::Success(format!(
                    "Health: {} | {} holo peers (wave {} = {} max tier)",
                    health,
                    self.holo.peers.len(),
                    self.holo.wave_tier,
                    SwarmScaler::wave_size(self.holo.wave_tier)
                ))
            }

            BiomindCommand::Speak { prompt } => {
                self.aether.broadcast(&format!(
                    "AI QUERY: {}",
                    prompt.chars().take(50).collect::<String>()
                ));
                let context = self.cortex.get_context_for_ai("general");
                let response = match self.ai.query(&prompt, &context).await {
                    Ok(r) => r,
                    Err(e) => return BiomindResponse::Error(format!("AI error: {}", e)),
                };
                self.vault.audit("ai", "query", &prompt).await.ok();
                BiomindResponse::Success(response)
            }

            BiomindCommand::GenerateReport => {
                self.aether
                    .broadcast("GENERATING SECURITY ASSESSMENT REPORT...");
                let engagement_id = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
                let pack = self.finish_audit(&engagement_id);
                let findings = self.cortex.get_all_findings();
                self.vault
                    .audit(
                        "report",
                        "generated",
                        &format!("{} findings included", findings.len()),
                    )
                    .await
                    .ok();
                BiomindResponse::ReportGenerated(pack.assessment)
            }

            BiomindCommand::GeneratePatches => {
                self.aether.broadcast("PATCH ENGINE SYNTHESIZING FIXES...");
                let findings = self.cortex.get_all_findings();
                let patches = self.patch_engine.generate_patches(&findings);
                self.vault
                    .audit(
                        "patch",
                        "generated",
                        &format!("{} patches created", patches.len()),
                    )
                    .await
                    .ok();
                BiomindResponse::PatchesGenerated(patches)
            }

            BiomindCommand::ApplyPatch { patch_id } => {
                let approval = self
                    .approval_gate
                    .request_approval(&patch_id, "patch_apply", "high")
                    .await;
                if !approval.approved {
                    return BiomindResponse::Error(format!(
                        "Patch {} requires approval. ID: {}",
                        patch_id, approval.id
                    ));
                }
                let result = self.patch_engine.apply_patch(&patch_id).await;
                self.vault.audit("patch", "applied", &patch_id).await.ok();
                BiomindResponse::PatchApplied(result)
            }

            BiomindCommand::ApplyBatchPatches => {
                let result = self.patch_engine.apply_all_pending().await;
                self.vault
                    .audit("patch", "batch_applied", &result)
                    .await
                    .ok();
                BiomindResponse::Success(result)
            }

            BiomindCommand::DrySelfTest => {
                self.aether.broadcast("RUNNING SELF-DIAGNOSTIC...");
                let task = SwarmTask {
                    id: format!("dry-self-{}", Uuid::new_v4()),
                    task_type: TaskType::SelfTest,
                    target: "biotekengine_self".to_string(),
                    payload: String::new(),
                    metadata: json!({}),
                    dry_run: true,
                    requires_approval: false,
                    created_at: Utc::now().to_rfc3339(),
                };
                let result = TaskExecutor::execute(task).await;
                BiomindResponse::TaskCompleted(result)
            }

            BiomindCommand::DryDummyTest { target } => {
                self.aether.broadcast(&format!("DRY TEST: {}", target));
                let task = SwarmTask {
                    id: format!("dry-dummy-{}", Uuid::new_v4()),
                    task_type: TaskType::DryTest,
                    target: target.clone(),
                    payload: String::new(),
                    metadata: json!({"target_type": target}),
                    dry_run: true,
                    requires_approval: false,
                    created_at: Utc::now().to_rfc3339(),
                };
                let result = TaskExecutor::execute(task).await;

                // Extract knowledge from dry test results
                for finding in &result.findings {
                    self.taxonomy.store_pattern(finding).ok();
                    let _ = self.index_finding(finding).await;
                }

                BiomindResponse::TaskCompleted(result)
            }

            BiomindCommand::DryAllTests => {
                self.aether
                    .broadcast("RUNNING ALL DRY TESTS (AUTONOMOUS LEARNING MODE)...");
                let mut results = self.dry_test.run_all_tests().await;
                let lab_tasks: Vec<SwarmTask> = self
                    .lab_forge
                    .active_labs()
                    .iter()
                    .map(|lab| SwarmTask {
                        id: format!("dry-lab-{}", lab.id),
                        task_type: TaskType::DryTest,
                        target: lab.name.clone(),
                        payload: lab.template_id.clone(),
                        metadata: json!({"lab_id": lab.id.to_string()}),
                        dry_run: true,
                        requires_approval: false,
                        created_at: Utc::now().to_rfc3339(),
                    })
                    .collect();
                results.extend(TaskExecutor::execute_batch(lab_tasks).await);
                let total_findings: usize = results.iter().map(|r| r.findings.len()).sum();
                let mut ingested_findings = Vec::new();
                for result in &results {
                    ingested_findings
                        .extend(self.ingest_findings_from_result(result, "dry_all").await);
                }
                let fed = self
                    .ingest_learner_batch_to_noosphere(Self::findings_to_learner_entries(
                        &ingested_findings,
                    ))
                    .await;
                self.emit_swarm_data_progress(
                    "dry_all",
                    results.len(),
                    results.len(),
                    total_findings,
                    0,
                );
                let engagement_id =
                    format!("dry_all_{}", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
                let pack = self.finish_audit(&engagement_id);
                let _ = self
                    .vault_commit("scribe", "dry_all_report", &pack.assessment)
                    .await;
                let outcome_score = if results.is_empty() {
                    0.0
                } else {
                    results.iter().filter(|r| r.success).count() as f64 / results.len() as f64
                };
                self.record_seed_outcome_if_pending(
                    outcome_score,
                    &format!(
                        "dry_all {} tests, {} findings",
                        results.len(),
                        total_findings
                    ),
                )
                .await;
                self.vault
                    .audit(
                        "dry_test",
                        "all_tests",
                        &format!(
                            "{} findings from {} tests | noosphere Δ{}",
                            total_findings,
                            results.len(),
                            fed
                        ),
                    )
                    .await
                    .ok();
                BiomindResponse::Success(format!(
                    "{} dry tests completed. {} synthetic findings for training. noosphere Δ{}.",
                    results.len(),
                    total_findings,
                    fed
                ))
            }

            BiomindCommand::RunAutonomousLearning => {
                self.aether
                    .broadcast("AUTONOMOUS LEARNING CYCLE STARTED...");
                let result = self.learner.run_cycle().await;
                let patterns = self
                    .pattern_recognizer
                    .extract_from_hypergraph(&self.cortex);
                let entries: Vec<(String, String)> = patterns
                    .iter()
                    .map(|p| {
                        (
                            "social".to_string(),
                            format!(
                                "{} ({}/{})",
                                p.description, p.source_domain, p.target_domain
                            ),
                        )
                    })
                    .collect();
                let fed = self.ingest_learner_batch_to_noosphere(entries).await;
                self.vault
                    .audit("learner", "autonomous_cycle", &result)
                    .await
                    .ok();
                self.emit_ws(
                    "learn_result",
                    json!({
                        "message": result,
                        "patterns": patterns.len(),
                        "cortex_nodes": self.cortex.node_count(),
                        "noosphere_delta": fed,
                    }),
                );
                let overnight = self.overnight_probability_pass().await;
                BiomindResponse::Success(format!(
                    "{} | {} patterns extracted | noosphere Δ{} | {}",
                    result,
                    patterns.len(),
                    fed,
                    overnight
                ))
            }

            BiomindCommand::QueryKnowledge { query } => {
                let results = self.taxonomy.search(&query);
                BiomindResponse::KnowledgeResults(results)
            }

            BiomindCommand::Search { query, limit } => {
                match self.search_index.search(&query, limit).await {
                    Ok(results) => BiomindResponse::SearchResults(results),
                    Err(e) => BiomindResponse::Error(format!("Search failed: {}", e)),
                }
            }

            BiomindCommand::FindProspects => {
                let prospects = self.prospector.find_by_pattern("all").await;
                BiomindResponse::Prospects(prospects)
            }

            BiomindCommand::PredictVulnerability { stack } => {
                let result = self
                    .predictor
                    .predict_vulnerability(&stack, &self.cortex)
                    .await;
                self.cortex
                    .add_prediction(&crate::hypergraph_cortex::Prediction {
                        id: result.id.clone(),
                        target: result.target.clone(),
                        description: result.prediction.clone(),
                        confidence: result.confidence,
                        predicted_at: result.created_at,
                        technique: format!("{:?}", result.domain),
                    })
                    .ok();
                let baseline = format!(
                    "{} (confidence: {:.0}%)",
                    result.prediction,
                    result.confidence * 100.0
                );
                self.append_prediction_extension(
                    PredictCommand::Vulnerability,
                    "vulnerability",
                    &stack,
                    baseline,
                    result.confidence,
                    None,
                )
                .await
            }

            BiomindCommand::PredictAnything { target } => {
                let results = self
                    .predictor
                    .predict_anything(&target, &self.cortex, &self.taxonomy)
                    .await;
                let patterns = self
                    .pattern_recognizer
                    .extract_from_hypergraph(&self.cortex);
                let avg_conf = if results.is_empty() {
                    0.5
                } else {
                    results.iter().map(|r| r.confidence).sum::<f64>() / results.len() as f64
                };
                let baseline = format!(
                    "{} predictions for {} | {} patterns",
                    results.len(),
                    target,
                    patterns.len()
                );
                self.append_prediction_extension(
                    PredictCommand::Anything,
                    "general",
                    &target,
                    baseline,
                    avg_conf,
                    None,
                )
                .await
            }

            BiomindCommand::PredictSocial { topic } => {
                let sample_count = self
                    .noosphere
                    .latest_signals(500)
                    .await
                    .iter()
                    .filter(|s| matches!(s.domain, SignalDomain::SocialTide))
                    .count();
                let samples = match self
                    .noosphere_time_series(SignalDomain::SocialTide, Self::MIN_SERIES_POINTS)
                    .await
                {
                    Some(s) => s,
                    None => {
                        return BiomindResponse::Error(format!(
                            "Insufficient noosphere data for social trend on '{}': need ≥{} SocialTide samples (have {}). Ingest via noosphere-ingest social first.",
                            topic,
                            Self::MIN_SERIES_POINTS,
                            sample_count
                        ));
                    }
                };
                let result = self.predictor.predict_social_trend(&topic, &samples).await;
                let baseline = format!("{} | model {}", result.prediction, result.model_version);
                self.append_prediction_extension(
                    PredictCommand::Social,
                    "social",
                    &topic,
                    baseline,
                    result.confidence,
                    None,
                )
                .await
            }

            BiomindCommand::PredictMarket { indicator } => {
                let sample_count = self
                    .noosphere
                    .latest_signals(500)
                    .await
                    .iter()
                    .filter(|s| matches!(s.domain, SignalDomain::FinancialPulse))
                    .count();
                let samples = match self
                    .noosphere_time_series(SignalDomain::FinancialPulse, Self::MIN_SERIES_POINTS)
                    .await
                {
                    Some(s) => s,
                    None => {
                        return BiomindResponse::Error(format!(
                            "Insufficient noosphere data for market trend on '{}': need ≥{} FinancialPulse samples (have {}). Ingest via noosphere-ingest financial first.",
                            indicator,
                            Self::MIN_SERIES_POINTS,
                            sample_count
                        ));
                    }
                };
                let result = self.predictor.predict_trend(&indicator, &samples).await;
                let baseline = format!("{} | model {}", result.prediction, result.model_version);
                self.append_prediction_extension(
                    PredictCommand::Market,
                    "market",
                    &indicator,
                    baseline,
                    result.confidence,
                    None,
                )
                .await
            }

            BiomindCommand::PredictAdoption { technology } => {
                let noosphere_count = self.noosphere.latest_signals(500).await.len();
                let cortex_count = self.cortex.get_all_findings().len();
                let samples = if let Some(s) = self
                    .noosphere_time_series(SignalDomain::CyberThreat, Self::MIN_SERIES_POINTS)
                    .await
                {
                    s
                } else if let Some(s) = self.cortex_finding_series(Self::MIN_SERIES_POINTS) {
                    s
                } else {
                    return BiomindResponse::Error(format!(
                        "Insufficient data for adoption curve on '{}': need ≥{} time-series points from noosphere (have {} signals) or cortex findings (have {}). Run dry-all or noosphere-ingest first.",
                        technology,
                        Self::MIN_SERIES_POINTS,
                        noosphere_count,
                        cortex_count
                    ));
                };
                let result = self.predictor.predict_adoption(&technology, &samples).await;
                let baseline = format!("{} | model {}", result.prediction, result.model_version);
                self.append_prediction_extension(
                    PredictCommand::Adoption,
                    "adoption",
                    &technology,
                    baseline,
                    result.confidence,
                    None,
                )
                .await
            }

            BiomindCommand::RegisterModel { path, name } => {
                match self.models.register(Path::new(&path)) {
                    Ok(model) => {
                        let display_name = name.unwrap_or_else(|| model.name.clone());
                        self.emit_ws(
                            "register_model_result",
                            json!({ "name": display_name, "path": path, "sha256": &model.sha256[..12] }),
                        );
                        let models = self.models.list();
                        self.emit_ws(
                            "model_list",
                            json!({
                                "models": models.iter().map(|m| json!({
                                    "name": m.name,
                                    "path": m.path.display().to_string(),
                                })).collect::<Vec<_>>()
                            }),
                        );
                        BiomindResponse::Success(format!(
                            "Model registered: {} ({})",
                            model.name,
                            model.sha256[..12].to_string()
                        ))
                    }
                    Err(e) => BiomindResponse::Error(format!("Model registration failed: {}", e)),
                }
            }

            BiomindCommand::ListModels => {
                let models = self.models.list();
                self.emit_ws(
                    "model_list",
                    json!({
                        "models": models.iter().map(|m| json!({
                            "name": m.name,
                            "path": m.path.display().to_string(),
                        })).collect::<Vec<_>>()
                    }),
                );
                let list: Vec<String> = models
                    .iter()
                    .map(|m| format!("{} [{}]", m.name, m.path.display()))
                    .collect();
                BiomindResponse::Success(format!("{} models: {}", models.len(), list.join(", ")))
            }

            BiomindCommand::LabBuild { template_id, name } => {
                match self.lab_forge.build(&template_id, name.clone()) {
                    Ok(id) => {
                        let tab = self.gui_layout.add_tab(
                            &format!("LAB-{}", &id.to_string()[..8]),
                            "dry_panel",
                            "flask",
                            10,
                        );
                        self.emit_layout_snapshot();
                        self.emit_ws(
                            "lab_spawned",
                            json!({
                                "lab_id": id.to_string(),
                                "template_id": template_id,
                                "name": name,
                                "tab": tab.ok().map(|t| json!({
                                    "id": t.id,
                                    "label": t.label,
                                    "panel": t.panel,
                                })),
                            }),
                        );
                        BiomindResponse::Success(format!("Lab built: {} ({})", template_id, id))
                    }
                    Err(e) => BiomindResponse::Error(format!("Lab build failed: {}", e)),
                }
            }

            BiomindCommand::LabList => {
                let labs = self.lab_forge.active_labs();
                let list: Vec<String> = labs
                    .iter()
                    .map(|l| format!("{} [{}]", l.name, l.template_id))
                    .collect();
                BiomindResponse::Success(format!("{} active labs: {}", labs.len(), list.join(", ")))
            }

            BiomindCommand::LabStatus => {
                let snap = self.lab_forge.lab_status_snapshot_json();
                self.emit_ws("lab_status", snap.clone());
                BiomindResponse::LabStatusSnapshot(snap)
            }

            BiomindCommand::LabTeardown { lab_id } => match Uuid::parse_str(&lab_id) {
                Ok(id) if self.lab_forge.teardown(id) => {
                    self.emit_layout_snapshot();
                    let snap = self.lab_forge.lab_status_snapshot_json();
                    self.emit_ws("lab_status", snap.clone());
                    BiomindResponse::LabStatusSnapshot(snap)
                }
                Ok(_) => BiomindResponse::Error(format!("Lab not found: {}", lab_id)),
                Err(e) => BiomindResponse::Error(format!("Invalid lab id: {}", e)),
            },

            BiomindCommand::HoloPeerAction { peer_id, action } => match Uuid::parse_str(&peer_id) {
                Ok(id) => match action.as_str() {
                    "inspect" => {
                        if let Some(peer) = self.holo.peers.get(&id) {
                            let detail = json!({
                                "peer_id": peer_id,
                                "label": peer.label,
                                "state": format!("{:?}", peer.state),
                                "wave": peer.wave,
                                "action": "inspect",
                            });
                            self.emit_ws("holo_peer_detail", detail);
                            BiomindResponse::Success(format!("Inspecting peer {}", peer.label))
                        } else {
                            BiomindResponse::Error(format!("Peer not found: {}", peer_id))
                        }
                    }
                    "abort" => {
                        if self.holo.set_peer_state(id, PeerState::Error).is_ok() {
                            self.emit_ws(
                                "holo_peer_detail",
                                json!({ "peer_id": peer_id, "action": "abort", "state": "ERROR" }),
                            );
                            BiomindResponse::Success(format!("Peer {} aborted", peer_id))
                        } else {
                            BiomindResponse::Error(format!("Peer not found: {}", peer_id))
                        }
                    }
                    other => BiomindResponse::Error(format!("Unknown holo peer action: {}", other)),
                },
                Err(e) => BiomindResponse::Error(format!("Invalid peer id: {}", e)),
            },

            BiomindCommand::PosAudit { target } => {
                self.pos_audit.register_terminal(TerminalProfile {
                    terminal_id: target.clone(),
                    merchant_id: "MERCH-001".to_string(),
                    firmware_version: "2.1.0".to_string(),
                    last_transaction: Some(Utc::now()),
                    emv_enabled: true,
                    pci_dss_version: "4.0".to_string(),
                });
                let count = self.pos_audit.audit_terminal(&target).len();
                let pack = self.finish_audit(&format!("pos-{}", target));
                let _ = self
                    .vault_commit("pos_audit", "pos_complete", &pack.assessment)
                    .await;
                BiomindResponse::Success(format!(
                    "POS audit on {}: {} findings | {}",
                    target,
                    count,
                    self.pos_audit.pci_report()
                ))
            }

            BiomindCommand::ApproveAction { approval_id } => {
                if !self.rbac.check_permission(Permission::ApproveAction) {
                    return BiomindResponse::Error("RBAC denied approval action".to_string());
                }
                self.rbac
                    .log_action("approve_action", &approval_id, true, "permission granted");
                let _ = self
                    .webhook_dispatcher
                    .dispatch(WebhookEvent::ApprovalResolved {
                        approval_id: approval_id.clone(),
                        approved: true,
                        resolved_by: "admin".to_string(),
                    })
                    .await;
                self.approval_gate.approve(&approval_id).await;

                if let Some(proposal_id) = self.pending_seed_approvals.remove(&approval_id) {
                    match ProbabilityStore::open_default() {
                        Ok(store) => match store.get_proposal(&proposal_id) {
                            Ok(Some(proposal)) => {
                                match Box::pin(self.dispatch_seed_proposal(proposal)).await {
                                    Ok(msg) => {
                                        self.vault
                                            .audit("approval", "seed_approved", &approval_id)
                                            .await
                                            .ok();
                                        return BiomindResponse::Success(format!(
                                            "Action {} approved | {}",
                                            approval_id, msg
                                        ));
                                    }
                                    Err(e) => {
                                        return BiomindResponse::Error(format!(
                                            "Seed dispatch failed after approval: {}",
                                            e
                                        ));
                                    }
                                }
                            }
                            Ok(None) => {}
                            Err(e) => {
                                return BiomindResponse::Error(format!(
                                    "Seed proposal lookup failed: {}",
                                    e
                                ));
                            }
                        },
                        Err(e) => {
                            return BiomindResponse::Error(format!(
                                "Probability store unavailable: {}",
                                e
                            ));
                        }
                    }
                }

                self.vault
                    .audit("approval", "approved", &approval_id)
                    .await
                    .ok();
                BiomindResponse::Success(format!("Action {} approved", approval_id))
            }

            BiomindCommand::DenyAction { approval_id } => {
                if !self.rbac.check_permission(Permission::DenyAction) {
                    return BiomindResponse::Error("RBAC denied action".to_string());
                }
                self.rbac
                    .log_action("deny_action", &approval_id, true, "permission granted");
                let _ = self
                    .webhook_dispatcher
                    .dispatch(WebhookEvent::ApprovalResolved {
                        approval_id: approval_id.clone(),
                        approved: false,
                        resolved_by: "admin".to_string(),
                    })
                    .await;
                self.approval_gate.deny(&approval_id).await;
                self.vault
                    .audit("approval", "denied", &approval_id)
                    .await
                    .ok();
                BiomindResponse::Success(format!("Action {} denied", approval_id))
            }

            BiomindCommand::RequestMetrics => {
                let metrics = self.gather_metrics().await;
                BiomindResponse::MetricsSnapshot(metrics)
            }

            BiomindCommand::RequestState => {
                let state = self.gather_state().await;
                BiomindResponse::StateSnapshot(state)
            }

            BiomindCommand::RequestHolo => {
                let mut snap = self.holo.snapshot();
                if let Some(obj) = snap.as_object_mut() {
                    obj.insert(
                        "data_volume".to_string(),
                        json!({
                            "findings_total": self.cortex.get_all_findings().len(),
                            "cortex_nodes": self.cortex.node_count(),
                            "cortex_edges": self.cortex.edge_count(),
                        }),
                    );
                }
                BiomindResponse::HoloSnapshot(snap)
            }

            BiomindCommand::ForgeTool {
                target,
                vector,
                output_format,
            } => {
                self.aether.broadcast(&format!(
                    "FORGING TOOL: {} -> {} [{}]",
                    target, vector, output_format
                ));
                let code = self
                    .forge
                    .generate_tool_code(&target, &vector, &output_format)
                    .await;
                match self
                    .aesthetic_void
                    .judge(&target, SubjectType::CodeModule, &code)
                    .await
                {
                    Ok(verdict) if verdict.overall_beauty < 0.70 => {
                        return BiomindResponse::Error(format!(
                            "Forge rejected by aesthetic gate: {:?} ({:.2})",
                            verdict.verdict, verdict.overall_beauty
                        ));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        return BiomindResponse::Error(format!("Aesthetic gate failed: {}", e))
                    }
                }
                let _ = self
                    .chrysalis
                    .metamorphose("personality-aesthete", "forge_tool")
                    .await;
                self.emit_ws(
                    "tool_forged",
                    json!({ "tool": { "code": &code, "length": code.len(), "target": target, "vector": vector } }),
                );
                BiomindResponse::ToolGenerated(code)
            }

            BiomindCommand::HardwareStatus => {
                let text = self.hardware.format_status_cli().await;
                BiomindResponse::Success(text)
            }

            BiomindCommand::HardwareProbe {
                platform,
                target,
                payload,
            } => {
                use crate::hardware_interface::HardwarePlatform;

                let plat = match platform.to_lowercase().as_str() {
                    "zebra" => HardwarePlatform::Zebra,
                    "android" | "adb" => HardwarePlatform::Android,
                    "ios" => HardwarePlatform::Ios,
                    other => {
                        return BiomindResponse::Error(format!(
                            "Unknown platform '{other}' — use zebra, android, or ios"
                        ));
                    }
                };

                let result = match plat {
                    HardwarePlatform::Zebra => self.hardware.probe_zebra(&target).await,
                    HardwarePlatform::Android => {
                        self.hardware
                            .probe_android(&target, payload.as_deref().unwrap_or(""))
                            .await
                    }
                    HardwarePlatform::Ios => self.hardware.probe_ios(&target).await,
                };

                let msg = format!(
                    "[{}] success={} emulator={}\n{}\n{}",
                    result.platform.label(),
                    result.success,
                    result.emulator,
                    result.stdout,
                    result.detail
                );
                if result.success {
                    BiomindResponse::Success(msg)
                } else {
                    BiomindResponse::Error(msg)
                }
            }

            BiomindCommand::ExecuteTask { task } => {
                let required_permission = if task.dry_run {
                    Permission::RunDryTest
                } else {
                    Permission::RunSwarm
                };
                if !self.rbac.check_permission(required_permission.clone()) {
                    return BiomindResponse::Error(format!(
                        "RBAC denied task execution: {}",
                        required_permission
                    ));
                }
                self.rbac.log_action(
                    "execute_task",
                    &task.target,
                    true,
                    &format!("permission={}", required_permission),
                );
                let result = TaskExecutor::execute(task).await;
                let ingested = self
                    .ingest_findings_from_result(&result, "execute_task")
                    .await;
                self.emit_swarm_data_progress(
                    "execute_task",
                    1,
                    1,
                    ingested.len(),
                    result.stdout.len() + result.stderr.len(),
                );
                BiomindResponse::TaskCompleted(result)
            }

            BiomindCommand::Shutdown => {
                self.aether.broadcast("ORGANISM SHUTTING DOWN...");
                self.vault
                    .audit("system", "shutdown", "Graceful termination")
                    .await
                    .ok();
                BiomindResponse::Success("Organism terminated gracefully".to_string())
            }

            BiomindCommand::RunBackup => {
                let backup_dir = format!(
                    "{}/backups",
                    self.config.vault.data_dir.trim_end_matches('/')
                );
                match CryptEngine::new(&self.config.vault.key_path) {
                    Ok(crypt) => {
                        match BackupEngine::new(crypt, &self.config.vault.data_dir, &backup_dir) {
                            Ok(engine) => match engine.create_snapshot("manual").await {
                                Ok(manifest) => {
                                    let _ = self
                                        .webhook_dispatcher
                                        .dispatch(WebhookEvent::BackupComplete {
                                            backup_id: manifest.id.clone(),
                                            size_mb: manifest.compressed_size_bytes / 1024 / 1024,
                                            integrity_hash: manifest.checksum.clone(),
                                        })
                                        .await;
                                    self.metrics_exporter.registry().record_backup();
                                    BiomindResponse::Success(format!(
                                        "Backup {} complete ({} bytes compressed)",
                                        manifest.id, manifest.compressed_size_bytes
                                    ))
                                }
                                Err(e) => BiomindResponse::Error(format!("Backup failed: {}", e)),
                            },
                            Err(e) => {
                                BiomindResponse::Error(format!("Backup engine init failed: {}", e))
                            }
                        }
                    }
                    Err(e) => BiomindResponse::Error(format!("Crypt engine init failed: {}", e)),
                }
            }

            BiomindCommand::RunNightlyLearnLoop => {
                self.aether
                    .broadcast("NIGHTLY LOOP: dry-all → learn → noosphere ingest");
                let nodes_before = self.cortex.node_count();
                let taxonomy_before = self.taxonomy.search("").len();

                let dry_resp = Box::pin(self.process_command(BiomindCommand::DryAllTests)).await;
                let dry_ok = matches!(dry_resp, BiomindResponse::Success(_));

                let learn_resp =
                    Box::pin(self.process_command(BiomindCommand::RunAutonomousLearning)).await;
                let learn_ok = matches!(learn_resp, BiomindResponse::Success(_));

                let mut ingested = 0usize;
                for lab in self.lab_forge.active_labs() {
                    let payload = format!("lab:{}:{}", lab.template_id, lab.name);
                    if self
                        .noosphere
                        .ingest(SignalDomain::CyberThreat, "lab_forge", 0.55, &payload)
                        .await
                        .is_ok()
                    {
                        ingested += 1;
                    }
                }

                let growth_json = json!({
                    "dry_ok": dry_ok,
                    "learn_ok": learn_ok,
                    "ingested": ingested,
                    "cortex_nodes_before": nodes_before,
                    "cortex_nodes_after": self.cortex.node_count(),
                    "taxonomy_before": taxonomy_before,
                    "taxonomy_after": self.taxonomy.search("").len(),
                });
                self.emit_ws("learn_result", growth_json.clone());
                let overnight = self.overnight_probability_pass().await;
                BiomindResponse::Success(format!(
                    "Nightly loop complete | dry={} learn={} ingest={} | {} | {}",
                    dry_ok, learn_ok, ingested, growth_json, overnight
                ))
            }

            BiomindCommand::CausalTrace { hash } => {
                match self.akashic.excavate_lineage(&hash).await {
                    Ok(chain) => {
                        BiomindResponse::Success(format!("Causal chain ({} hops)", chain.len()))
                    }
                    Err(e) => BiomindResponse::Error(format!("Causal trace failed: {}", e)),
                }
            }

            BiomindCommand::NoosphereIngest {
                domain,
                source,
                payload,
                intensity,
            } => {
                let domain = parse_signal_domain(&domain);
                match self
                    .noosphere
                    .ingest(domain, &source, intensity, &payload)
                    .await
                {
                    Ok(signal) => BiomindResponse::Success(format!(
                        "Ingested {} from {} (intensity {:.2})",
                        signal.id, source, intensity
                    )),
                    Err(e) => BiomindResponse::Error(format!("Noosphere ingest failed: {}", e)),
                }
            }

            BiomindCommand::Metamorphose {
                personality,
                trigger,
            } => match self.chrysalis.metamorphose(&personality, &trigger).await {
                Ok(record) => BiomindResponse::Success(format!(
                    "Metamorphose {} → {} ({})",
                    record.from_personality, record.to_personality, trigger
                )),
                Err(e) => BiomindResponse::Error(format!("Metamorphose failed: {}", e)),
            },

            BiomindCommand::SymbioRegister {
                name,
                endpoint,
                partner_type,
                capabilities,
            } => {
                let ptype = parse_partner_type(&partner_type);
                match self
                    .symbiogenesis
                    .register_partner(&name, ptype, &endpoint, capabilities)
                    .await
                {
                    Ok(partner) => {
                        let partners = self.symbiogenesis.list_partners().await;
                        self.emit_ws("symbio_status", symbio_mesh_payload(&partners));
                        BiomindResponse::Success(format!(
                            "Partner registered: {} ({})",
                            partner.name, partner.id
                        ))
                    }
                    Err(e) => BiomindResponse::Error(format!("Symbio register failed: {}", e)),
                }
            }

            BiomindCommand::SymbioHandshake { partner_id } => {
                match self.symbiogenesis.handshake(&partner_id).await {
                    Ok(partner) => {
                        let partners = self.symbiogenesis.list_partners().await;
                        self.emit_ws("symbio_result", symbio_mesh_payload(&partners));
                        BiomindResponse::Success(format!("Handshake OK: {}", partner.name))
                    }
                    Err(e) => BiomindResponse::Error(format!("Handshake failed: {}", e)),
                }
            }

            BiomindCommand::SymbioFuse {
                partner_id,
                payload,
            } => match self.symbiogenesis.fuse(&partner_id, &payload).await {
                Ok(event) => {
                    if let Some(partner) = self
                        .symbiogenesis
                        .list_partners()
                        .await
                        .into_iter()
                        .find(|p| p.id == partner_id)
                    {
                        self.emit_ws(
                            "symbio_result",
                            json!({
                                "event": event,
                                "partner": partner,
                            }),
                        );
                    }
                    let partners = self.symbiogenesis.list_partners().await;
                    self.emit_ws("symbio_status", symbio_mesh_payload(&partners));
                    BiomindResponse::Success(format!("Fusion event: {}", event.id))
                }
                Err(e) => BiomindResponse::Error(format!("Fusion failed: {}", e)),
            },

            BiomindCommand::SymbioDrift { partner_id } => {
                match self.symbiogenesis.drift(&partner_id).await {
                    Ok(()) => {
                        let partners = self.symbiogenesis.list_partners().await;
                        self.emit_ws("symbio_status", symbio_mesh_payload(&partners));
                        BiomindResponse::Success(format!("Partner {} drift recorded", partner_id))
                    }
                    Err(e) => BiomindResponse::Error(format!("Drift failed: {}", e)),
                }
            }

            BiomindCommand::SymbioStatus => {
                let partners = self.symbiogenesis.list_partners().await;
                self.emit_ws("symbio_status", symbio_mesh_payload(&partners));
                BiomindResponse::Success(format!("{} symbiotic partners", partners.len()))
            }

            BiomindCommand::AestheticJudge {
                subject,
                subject_type,
                code,
            } => {
                let stype = parse_subject_type(&subject_type);
                match self.aesthetic_void.judge(&subject, stype, &code).await {
                    Ok(verdict) => BiomindResponse::Success(format!(
                        "{:?} beauty {:.2}",
                        verdict.verdict, verdict.overall_beauty
                    )),
                    Err(e) => BiomindResponse::Error(format!("Aesthetic judge failed: {}", e)),
                }
            }

            BiomindCommand::MineProbability { domain, target } => {
                let engagement = target.clone();
                let input = self.build_mining_input(&domain, engagement).await;
                match self.probability_mining.mine_from_input(&input).await {
                    Ok(veins) => {
                        for vein in &veins {
                            self.emit_probability_vein(vein);
                        }
                        BiomindResponse::Success(format!(
                            "Probability mining: {} veins in {}\n{}",
                            veins.len(),
                            domain,
                            ProbabilityMiningRig::format_veins_cli(&veins)
                        ))
                    }
                    Err(e) => BiomindResponse::Error(format!("Probability mining failed: {}", e)),
                }
            }

            BiomindCommand::MineProspect { pattern } => {
                let input = self
                    .build_mining_input("prospect", Some(pattern.clone()))
                    .await;
                match self
                    .probability_mining
                    .mine_prospect(&pattern, &input)
                    .await
                {
                    Ok(result) => {
                        for vein in &result.veins {
                            self.emit_probability_vein(vein);
                        }
                        if let Some(top) = result.prospects.first() {
                            self.emit_ws(
                                "tree_collapsed",
                                json!({
                                    "root_state": pattern,
                                    "dominant_branch": top.vein_id,
                                    "total_entropy": 1.0 - top.score,
                                    "branches": result.prospects.iter().take(5).map(|p| json!({
                                        "id": p.vein_id,
                                        "score": p.score,
                                        "timing_hint": p.timing_hint,
                                    })).collect::<Vec<_>>(),
                                    "timing_hint": top.timing_hint,
                                    "engagement_timing_hint": top.timing_hint,
                                }),
                            );
                        }
                        let prospects = self
                            .prospector
                            .find_by_pattern_vein_backed(&pattern, &result)
                            .await;
                        BiomindResponse::Success(format!(
                            "{} | client_prospector: {} vein-backed matches\n{}",
                            ProbabilityMiningRig::format_prospects_cli(&result),
                            prospects.len(),
                            ProbabilityMiningRig::format_veins_cli(&result.veins)
                        ))
                    }
                    Err(e) => BiomindResponse::Error(format!("Prospect mining failed: {}", e)),
                }
            }

            BiomindCommand::ProbabilityStats => {
                let stats = self.probability_mining.stats().await;
                BiomindResponse::Success(format!(
                    "Probability stats | veins={} active={} collapsed={} seeds={} detonated={} trees={} proposals={} outcomes={} avg_entropy={:.3}",
                    stats.total_veins,
                    stats.active_mines,
                    stats.collapsed_veins,
                    stats.total_seeds,
                    stats.detonated_seeds,
                    stats.total_trees,
                    stats.total_proposals,
                    stats.total_outcomes,
                    stats.average_entropy
                ))
            }

            BiomindCommand::SeedPropose { vein_id } => {
                match self.probability_mining.propose_seed(&vein_id).await {
                    Ok(proposal) => {
                        self.emit_ws("seed_proposed", Self::seed_proposal_payload(&proposal));
                        let approval = self
                            .approval_gate
                            .request_approval(
                                &proposal.id,
                                "seed_propose",
                                Self::seed_risk_label(&proposal.risk),
                            )
                            .await;
                        self.pending_seed_approvals
                            .insert(approval.id.clone(), proposal.id.clone());
                        BiomindResponse::Success(format!(
                            "{} | pending approval: {}",
                            ProbabilityMiningRig::format_proposal_cli(&proposal),
                            approval.id
                        ))
                    }
                    Err(e) => BiomindResponse::Error(format!("Seed proposal failed: {}", e)),
                }
            }

            BiomindCommand::VeinList => match ProbabilityStore::open_default() {
                Ok(store) => {
                    let veins = store.list_veins().unwrap_or_default();
                    BiomindResponse::Success(ProbabilityMiningRig::format_veins_cli(&veins))
                }
                Err(e) => BiomindResponse::Error(format!("Vein list failed: {}", e)),
            },

            BiomindCommand::SeedList => match ProbabilityStore::open_default() {
                Ok(store) => {
                    let mut lines = Vec::new();
                    for proposal in store.list_proposals().unwrap_or_default() {
                        lines.push(ProbabilityMiningRig::format_proposal_cli(&proposal));
                    }
                    for seed in store.list_seeds().unwrap_or_default() {
                        lines.push(format!(
                            "Planted seed {} | action={} | detonated={} | outcome={}",
                            seed.id,
                            seed.action,
                            seed.detonated,
                            seed.outcome.as_deref().unwrap_or("pending")
                        ));
                    }
                    if lines.is_empty() {
                        BiomindResponse::Success(
                            "No seed proposals or planted seeds in store.".to_string(),
                        )
                    } else {
                        BiomindResponse::Success(lines.join("\n"))
                    }
                }
                Err(e) => BiomindResponse::Error(format!("Seed list failed: {}", e)),
            },

            BiomindCommand::GenerateScripture {
                event_type,
                event_data,
                entities,
            } => {
                let entity_refs: Vec<&str> = entities.iter().map(String::as_str).collect();
                match self
                    .mythogenesis
                    .generate_scripture(&event_type, &event_data, entity_refs)
                    .await
                {
                    Ok(text) => {
                        self.emit_ws(
                            "scripture_result",
                            json!({
                                "title": text.title,
                                "content": text.content,
                                "canonical": text.canonical,
                                "event_type": event_type,
                            }),
                        );
                        BiomindResponse::Success(format!("{} — {}", text.title, text.content))
                    }
                    Err(e) => BiomindResponse::Error(format!("Scripture generation failed: {}", e)),
                }
            }

            BiomindCommand::LiminalRecord {
                event_type,
                target,
                duration_ms,
                metadata,
            } => {
                let meta: std::collections::HashMap<String, String> = metadata
                    .as_object()
                    .map(|obj| {
                        obj.iter()
                            .map(|(k, v)| {
                                (k.clone(), v.as_str().unwrap_or(&v.to_string()).to_string())
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                match self
                    .liminal
                    .record_interaction(&event_type, &target, duration_ms, meta)
                    .await
                {
                    Ok(()) => {
                        let trace_id = format!("liminal-{}", Uuid::new_v4());
                        self.emit_ws(
                            "liminal_wraith",
                            json!({
                                "event_type": event_type,
                                "target": target,
                                "duration_ms": duration_ms,
                                "trace_id": trace_id,
                                "glyph": "// LIMINAL TRACE",
                            }),
                        );
                        BiomindResponse::Success(format!("Liminal trace recorded: {}", trace_id))
                    }
                    Err(e) => BiomindResponse::Error(format!("Liminal record failed: {}", e)),
                }
            }
        }
    }

    /// Vault write pipeline: entropy → compress → bloom → confidence branch → tiered store.
    async fn vault_commit(&mut self, actor: &str, action: &str, data: &str) {
        let bytes = data.as_bytes();
        let block = memory_compressor::compress(bytes);
        let key = format!("{}:{}", actor, action);
        if self.bloom.contains(key.as_bytes()) {
            return;
        }
        self.bloom.insert(key.as_bytes());
        let confidence = self
            .quantum
            .filter_finding(&crate::hypergraph_cortex::Finding {
                id: key.clone(),
                title: key.clone(),
                description: data.chars().take(200).collect(),
                severity: crate::hypergraph_cortex::Severity::Info,
                target: actor.to_string(),
                confidence: (measure_entropy(bytes) / 8.0).clamp(0.0, 1.0),
                proof_of_concept: String::new(),
                discovered_at: Utc::now(),
            })
            .confidence;
        if confidence < superposition_store::COLLAPSE_THRESHOLD {
            self.superposition.hold(&key, confidence);
            return;
        }
        let tier = if confidence >= 0.9 {
            MemoryTier::Hot
        } else if confidence >= 0.7 {
            MemoryTier::Warm
        } else {
            MemoryTier::Cold
        };
        let payload = if let Ok(enc) = self.crypt.encrypt(&block.payload) {
            enc.ciphertext
        } else {
            block.payload.clone()
        };
        let _ = self.vault_memory.store(tier, &key, &payload);
        let _ = self
            .akashic
            .inscribe(actor, action, data, "vault", confidence, Vec::new())
            .await;
        let _ = self.vault.audit(actor, action, data).await;
    }

    fn emit_layout_snapshot(&self) {
        self.emit_gui_layout_snapshot();
    }

    async fn index_finding(
        &self,
        finding: &crate::hypergraph_cortex::Finding,
    ) -> anyhow::Result<()> {
        let doc = SearchDocument {
            id: finding.id.clone(),
            doc_type: "finding".to_string(),
            title: finding.title.clone(),
            content: finding.description.clone(),
            tags: vec![format!("{:?}", finding.severity), finding.target.clone()],
            metadata: std::collections::HashMap::from([
                ("severity".to_string(), format!("{:?}", finding.severity)),
                ("target".to_string(), finding.target.clone()),
                (
                    "confidence".to_string(),
                    format!("{:.3}", finding.confidence),
                ),
            ]),
            timestamp: finding.discovered_at.to_rfc3339(),
            score: finding.confidence,
        };
        self.search_index.index_document(&doc).await
    }

    async fn gather_metrics(&self) -> SystemMetrics {
        let mut sys = sysinfo::System::new_all();
        let cpu_usage = sys.cpus().iter().map(|c| c.cpu_usage() as f64).sum::<f64>()
            / sys.cpus().len().max(1) as f64;
        let findings = self.cortex.get_all_findings();
        let (c, h, m, l, i) =
            findings
                .iter()
                .fold((0, 0, 0, 0, 0), |(c, h, m, l, i), f| match f.severity {
                    crate::hypergraph_cortex::Severity::Critical => (c + 1, h, m, l, i),
                    crate::hypergraph_cortex::Severity::High => (c, h + 1, m, l, i),
                    crate::hypergraph_cortex::Severity::Medium => (c, h, m + 1, l, i),
                    crate::hypergraph_cortex::Severity::Low => (c, h, m, l + 1, i),
                    crate::hypergraph_cortex::Severity::Info => (c, h, m, l, i + 1),
                });

        let metrics = SystemMetrics {
            cpu_kernel_percent: cpu_usage * 0.3,
            cpu_cortex_percent: cpu_usage * 0.7,
            memory_graph_mb: (sys.used_memory() / 1024) as f64 * 0.4,
            memory_sandbox_mb: (sys.used_memory() / 1024) as f64 * 0.2,
            active_agents: self.swarm.active_count(),
            pending_proposals: self.approval_gate.pending_count().await,
            total_findings: findings.len(),
            critical_count: c,
            high_count: h,
            medium_count: m,
            low_count: l,
            info_count: i,
            task_completion_percent: if findings.is_empty() {
                0.0
            } else {
                (c + h + m) as f64 / findings.len() as f64 * 100.0
            },
            ollama_connected: self.ai.health_check().await,
            ollama_model: self.ai.model_name(),
            uptime_seconds: self.start_time.elapsed().as_secs(),
        };
        let reg = self.metrics_exporter.registry();
        reg.set_hypergraph_size(
            metrics.total_findings,
            metrics.total_findings.saturating_mul(2),
        );
        reg.set_vault_entries(metrics.total_findings);
        reg.set_pending_approvals(metrics.pending_proposals);
        reg.set_swarm_active(metrics.active_agents);
        reg.set_system_vitals(
            cpu_usage,
            (sys.used_memory() / 1024) as u64,
            (sys.used_memory() / 1024 / 1024) as u64,
        );
        if metrics.ollama_connected {
            reg.record_ai_query(true);
        }
        metrics
    }

    async fn gather_state(&self) -> OrganismState {
        OrganismState {
            genesis_healthy: self.genesis.is_healthy(),
            cortex_nodes: self.cortex.node_count(),
            cortex_edges: self.cortex.edge_count(),
            swarm_active: self.swarm.active_count(),
            swarm_pending: self.swarm.pending_count(),
            vault_entries: self.vault.entry_count().await.unwrap_or(0),
            last_dream: self.dreamer.last_dream_time().to_string(),
            ai_status: if self.ai.health_check().await {
                "ONLINE".to_string()
            } else {
                "OFFLINE".to_string()
            },
            healer_status: self.healer.status(),
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

fn severity_to_f64(severity: &crate::hypergraph_cortex::Severity) -> f64 {
    match severity {
        crate::hypergraph_cortex::Severity::Critical => 1.0,
        crate::hypergraph_cortex::Severity::High => 0.8,
        crate::hypergraph_cortex::Severity::Medium => 0.6,
        crate::hypergraph_cortex::Severity::Low => 0.4,
        crate::hypergraph_cortex::Severity::Info => 0.2,
    }
}

fn symbio_mesh_payload(partners: &[crate::symbiogenesis::SymbioticPartner]) -> serde_json::Value {
    json!({
        "partners": partners,
        "count": partners.len(),
    })
}

fn parse_signal_domain(domain: &str) -> SignalDomain {
    match domain.to_lowercase().as_str() {
        "financial" | "market" => SignalDomain::FinancialPulse,
        "geopolitical" => SignalDomain::Geopolitical,
        "seismic" => SignalDomain::Seismic,
        "solar" => SignalDomain::Solar,
        "social" => SignalDomain::SocialTide,
        "power" | "grid" => SignalDomain::PowerGrid,
        "satellite" => SignalDomain::Satellite,
        _ => SignalDomain::CyberThreat,
    }
}

fn parse_partner_type(value: &str) -> PartnerType {
    match value.to_lowercase().as_str() {
        "biologicalbci" | "bci" => PartnerType::BiologicalBci,
        "fungalnetwork" | "fungal" => PartnerType::FungalNetwork,
        "dnastorage" | "dna" => PartnerType::DnaStorage,
        "smartcity" => PartnerType::SmartCity,
        "powergrid" | "grid" => PartnerType::PowerGrid,
        "satelliteconst" | "satellite" => PartnerType::SatelliteConst,
        "genericapi" | "api" => PartnerType::GenericApi,
        _ => PartnerType::AiInstance,
    }
}

fn parse_subject_type(value: &str) -> SubjectType {
    match value.to_lowercase().as_str() {
        "attackchain" | "attack" => SubjectType::AttackChain,
        "defensestrategy" | "defense" => SubjectType::DefenseStrategy,
        "datastructure" | "structure" => SubjectType::DataStructure,
        "networkpattern" | "network" => SubjectType::NetworkPattern,
        "codemodule" | "module" => SubjectType::CodeModule,
        "hypothesis" => SubjectType::Hypothesis,
        "poem" => SubjectType::Poem,
        _ => SubjectType::Algorithm,
    }
}
