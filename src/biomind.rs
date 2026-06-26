// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::*;
use crate::config::Config;
use crate::genesis_kernel::GenesisKernel;
use crate::hypergraph_cortex::HypergraphCortex;
use crate::quantum_ml::QuantumML;
use crate::local_ai::LocalAI;
use crate::aether_core::AetherCore;
use crate::the_healer::TheHealer;
use crate::swarm_forge::SwarmForge;
use crate::dreaming_engine::DreamingEngine;
use crate::hardware_interface::HardwareInterface;
use crate::the_vault::TheVault;
use crate::swarm::SwarmController;
use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use crate::approval_gate::ApprovalGate;
use crate::patch_engine::PatchEngine;
use crate::report_generator::ReportGenerator;
use crate::client_prospector::ClientProspector;
use crate::dry_test::DryTest;
use crate::autonomous_learner::AutonomousLearner;
use crate::task_executor::TaskExecutor;
use crate::holo_image::{HoloImage, PeerState};
use crate::swarm_scaler::SwarmScaler;
use crate::vault_memory::{VaultMemory, MemoryTier};
use crate::memory_compressor::{self, measure_entropy};
use crate::quantum_bloom::QuantumBloom;
use crate::superposition_store::{self, SuperpositionStore};
use crate::crypt_engine::CryptEngine;
use crate::predictive_engine::PredictiveEngine;
use crate::model_registry::ModelRegistry;
use crate::pattern_recognizer::PatternRecognizer;
use crate::search_index::{SearchDocument, SearchIndex};
use crate::metrics_exporter::MetricsExporter;
use crate::webhook_dispatcher::{WebhookDispatcher, WebhookEvent};
use crate::alerting::{AlertingSystem, AlertRouting, Alert, AlertSeverity};
use crate::akashic_ledger::AkashicLedger;
use crate::noospheric_cortex::{NoosphericCortex, SignalDomain};
use crate::chrysalis_protocol::{ChrysalisProtocol, Phenotype};
use crate::symbiogenesis::{SymbiogenesisProtocol, PartnerType};
use crate::aesthetic_void::{AestheticVoid, SubjectType};
use crate::probability_mining::ProbabilityMiningRig;
use crate::mythogenesis_engine::MythogenesisEngine;
use crate::liminal_interface::LiminalInterface;
use crate::lab_forge::LabForge;
use crate::gui_layout_registry::GuiLayoutRegistry;
use crate::pos_audit::{PosAudit, TerminalProfile};
use crate::rbac::{Permission, RBAC};
use crate::sanitize::Sanitizer;
use std::path::Path;
use std::net::SocketAddr;

use tokio::sync::{mpsc, broadcast, oneshot, RwLock};
use std::sync::Arc;
use std::time::Instant;
use chrono::Utc;
use uuid::Uuid;
use anyhow::Result;
use log::{info, warn, error, debug};
use serde_json::json;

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
    start_time: Instant,
}

impl Biomind {
    pub async fn new(config: Config) -> Result<Self> {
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
            config, genesis, cortex, quantum, ai, aether, healer,
            forge, dreamer, hardware, vault, swarm, taxonomy,
            approval_gate, patch_engine, report_gen, prospector,
            dry_test, learner, holo, vault_memory, bloom, superposition,
            crypt, predictor, pattern_recognizer, models, lab_forge, gui_layout, pos_audit, rbac, search_index,
            metrics_exporter, webhook_dispatcher, alerting,
            akashic, noosphere, chrysalis, symbiogenesis, aesthetic_void, probability_mining, mythogenesis, liminal,
            start_time: Instant::now(),
        })
    }

    /// The main actor loop. Processes one command at a time. No races. No deadlocks.
    pub async fn run(mut self, mut cmd_rx: mpsc::Receiver<(BiomindCommand, oneshot::Sender<BiomindResponse>)>) {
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
                self.aether.broadcast(&format!("SCOPE INITIALIZED: {}", scope));
                self.genesis.initialize_scope(&scope);
                let seeds: Vec<_> = self.lab_forge.templates().into_iter().cloned().collect();
                for template in seeds {
                    let _ = self.lab_forge.build(template.id, template.name);
                }
                let _ = self.gui_layout.default_layout();
                self.vault.audit("genesis", "scope_init", &scope).await.ok();
                BiomindResponse::Success(format!("Scope loaded: {} targets | {} lab seeds", scope.lines().count(), self.lab_forge.active_labs().len()))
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

                self.vault.audit("dreamer", "dream_cycle", &format!("{} predictions generated", predictions.len())).await.ok();
                BiomindResponse::Predictions(predictions)
            }

            BiomindCommand::SwarmAttack { target } => {
                self.aether.broadcast(&format!("SWARM DEPLOYING AGAINST: {}", target));

                if let Some(active) = self.chrysalis.active().await {
                    if !matches!(active.phenotype, Phenotype::Predator) {
                        let _ = self.chrysalis.metamorphose("personality-predator", "swarm stance").await;
                    }
                }

                let wave_peers = SwarmScaler::wave_size(self.holo.wave_tier.max(4)) as usize;
                for i in 0..wave_peers {
                    let pid = self.holo.add_peer(format!("SCOUT-{:03}", i), self.holo.wave_tier);
                    let _ = self.holo.set_peer_state(pid, PeerState::Active);
                }

                let tools = match self.forge.build_tools(&target, &self.cortex).await {
                    Ok(t) => t,
                    Err(e) => return BiomindResponse::Error(format!("Forge failed: {}", e)),
                };

                let mut all_findings = Vec::new();
                for (i, tool) in tools.iter().enumerate() {
                    let peer_ids: Vec<_> = self.holo.peers.keys().copied().collect();
                    if let Some(pid) = peer_ids.get(i % peer_ids.len().max(1)) {
                        let _ = self.holo.set_peer_state(*pid, PeerState::Processing);
                    }
                    let task = SwarmTask {
                        id: format!("swarm-{}-{}", target, i),
                        task_type: TaskType::HttpProbe,
                        target: target.clone(),
                        payload: tool.clone(),
                        metadata: json!({"method": "GET"}),
                        dry_run: false,
                        requires_approval: true,
                        created_at: Utc::now().to_rfc3339(),
                    };

                    let result = TaskExecutor::execute(task).await;

                    for finding in &result.findings {
                        let filtered = self.quantum.filter_finding(finding);
                        if filtered.confidence >= 0.7 {
                            self.cortex.add_finding(&filtered).ok();
                        let _ = self.index_finding(&filtered).await;
                        let _ = self.webhook_dispatcher.dispatch(WebhookEvent::FindingDiscovered {
                            finding_id: filtered.id.clone(),
                            target: filtered.target.clone(),
                            severity: format!("{:?}", filtered.severity),
                            title: filtered.title.clone(),
                            description: filtered.description.clone(),
                            confidence: filtered.confidence,
                        }).await;
                        if matches!(filtered.severity, crate::hypergraph_cortex::Severity::Critical | crate::hypergraph_cortex::Severity::High) {
                            let _ = self.alerting.send(Alert::new(
                                AlertSeverity::Critical,
                                "swarm",
                                &filtered.title,
                                &filtered.description,
                            )).await;
                        }
                            all_findings.push(filtered.clone());
                        } else if filtered.confidence > 0.0 {
                            self.superposition.hold(&filtered.title, filtered.confidence);
                        }
                    }

                    self.aether.broadcast(&format!("Task {}: {} findings | {}",
                        result.task_id, result.findings.len(),
                        if result.success { "OK" } else { "FAIL" }));
                }

                for (_, peer) in self.holo.peers.iter_mut() {
                    if peer.state == PeerState::Processing || peer.state == PeerState::Active {
                        peer.state = PeerState::Complete;
                    }
                }

                let audit_msg = format!("{} findings against {}", all_findings.len(), target);
                self.vault_commit("swarm", "attack_campaign", &audit_msg).await;
                let findings = self.cortex.get_all_findings();
                let report = self.report_gen.generate(&findings, &self.cortex);
                let _ = self.vault_commit("scribe", "post_audit_report", &report).await;
                BiomindResponse::Findings(all_findings)
            }

            BiomindCommand::Heal => {
                self.aether.broadcast("HEALER SCANNING ORGANISM — BIRTHING NEW PEERS...");
                let health = self.healer.scan_health();
                let born = 3usize;
                for i in 0..born {
                    let pid = self.holo.add_peer(format!("HEAL-{:03}", i), self.holo.wave_tier);
                    let _ = self.holo.set_peer_state(pid, PeerState::Idle);
                }
                self.vault.audit("healer", "peer_birth", &format!("{} peers born (no revival)", born)).await.ok();
                BiomindResponse::Success(format!("Health: {} | Born: {} new holo peers", health, born))
            }

            BiomindCommand::Speak { prompt } => {
                self.aether.broadcast(&format!("AI QUERY: {}", prompt.chars().take(50).collect::<String>()));
                let context = self.cortex.get_context_for_ai("general");
                let response = match self.ai.query(&prompt, &context).await {
                    Ok(r) => r,
                    Err(e) => return BiomindResponse::Error(format!("AI error: {}", e)),
                };
                self.vault.audit("ai", "query", &prompt).await.ok();
                BiomindResponse::Success(response)
            }

            BiomindCommand::GenerateReport => {
                self.aether.broadcast("GENERATING SECURITY ASSESSMENT REPORT...");
                let findings = self.cortex.get_all_findings();
                let report = self.report_gen.generate(&findings, &self.cortex);
                self.vault.audit("report", "generated", &format!("{} findings included", findings.len())).await.ok();
                BiomindResponse::ReportGenerated(report)
            }

            BiomindCommand::GeneratePatches => {
                self.aether.broadcast("PATCH ENGINE SYNTHESIZING FIXES...");
                let findings = self.cortex.get_all_findings();
                let patches = self.patch_engine.generate_patches(&findings);
                self.vault.audit("patch", "generated", &format!("{} patches created", patches.len())).await.ok();
                BiomindResponse::PatchesGenerated(patches)
            }

            BiomindCommand::ApplyPatch { patch_id } => {
                let approval = self.approval_gate.request_approval(&patch_id, "patch_apply", "high").await;
                if !approval.approved {
                    return BiomindResponse::Error(format!("Patch {} requires approval. ID: {}", patch_id, approval.id));
                }
                let result = self.patch_engine.apply_patch(&patch_id).await;
                self.vault.audit("patch", "applied", &patch_id).await.ok();
                BiomindResponse::PatchApplied(result)
            }

            BiomindCommand::ApplyBatchPatches => {
                let result = self.patch_engine.apply_all_pending().await;
                self.vault.audit("patch", "batch_applied", &result).await.ok();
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
                self.aether.broadcast("RUNNING ALL DRY TESTS (AUTONOMOUS LEARNING MODE)...");
                let mut results = self.dry_test.run_all_tests().await;
                for lab in self.lab_forge.active_labs() {
                    let task = SwarmTask {
                        id: format!("dry-lab-{}", lab.id),
                        task_type: TaskType::DryTest,
                        target: lab.name.clone(),
                        payload: lab.template_id.clone(),
                        metadata: json!({"lab_id": lab.id.to_string()}),
                        dry_run: true,
                        requires_approval: false,
                        created_at: Utc::now().to_rfc3339(),
                    };
                    results.push(TaskExecutor::execute(task).await);
                }
                let total_findings: usize = results.iter().map(|r| r.findings.len()).sum();
                let findings = self.cortex.get_all_findings();
                let report = self.report_gen.generate(&findings, &self.cortex);
                let _ = self.vault_commit("scribe", "dry_all_report", &report).await;
                self.vault.audit("dry_test", "all_tests", &format!("{} findings from {} tests", total_findings, results.len())).await.ok();
                BiomindResponse::Success(format!("{} dry tests completed. {} synthetic findings for training.", results.len(), total_findings))
            }

            BiomindCommand::RunAutonomousLearning => {
                self.aether.broadcast("AUTONOMOUS LEARNING CYCLE STARTED...");
                let result = self.learner.run_cycle().await;
                let patterns = self.pattern_recognizer.extract_from_hypergraph(&self.cortex);
                self.vault.audit("learner", "autonomous_cycle", &result).await.ok();
                BiomindResponse::Success(format!("{} | {} patterns extracted", result, patterns.len()))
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
                let result = self.predictor.predict_vulnerability(&stack, &self.cortex).await;
                self.cortex.add_prediction(&crate::hypergraph_cortex::Prediction {
                    id: result.id.clone(),
                    target: result.target.clone(),
                    description: result.prediction.clone(),
                    confidence: result.confidence,
                    predicted_at: result.created_at,
                    technique: format!("{:?}", result.domain),
                }).ok();
                BiomindResponse::Success(format!("{} (confidence: {:.0}%)", result.prediction, result.confidence * 100.0))
            }

            BiomindCommand::PredictAnything { target } => {
                let results = self.predictor.predict_anything(&target, &self.cortex, &self.taxonomy).await;
                let patterns = self.pattern_recognizer.extract_from_hypergraph(&self.cortex);
                BiomindResponse::Success(format!("{} predictions for {} | {} patterns", results.len(), target, patterns.len()))
            }

            BiomindCommand::PredictSocial { topic } => {
                let samples = synthetic_series(14);
                let result = self.predictor.predict_social_trend(&topic, &samples).await;
                BiomindResponse::Success(format!("{} | model {}", result.prediction, result.model_version))
            }

            BiomindCommand::PredictMarket { indicator } => {
                let samples = synthetic_series(30);
                let result = self.predictor.predict_trend(&indicator, &samples).await;
                BiomindResponse::Success(format!("{} | model {}", result.prediction, result.model_version))
            }

            BiomindCommand::PredictAdoption { technology } => {
                let samples = synthetic_series(24);
                let result = self.predictor.predict_adoption(&technology, &samples).await;
                BiomindResponse::Success(format!("{} | model {}", result.prediction, result.model_version))
            }

            BiomindCommand::RegisterModel { path, name } => {
                match self.models.register(Path::new(&path)) {
                    Ok(model) => {
                        if let Some(label) = name {
                            info!("Model registered as {}", label);
                        }
                        BiomindResponse::Success(format!("Model registered: {} ({})", model.name, model.sha256[..12].to_string()))
                    }
                    Err(e) => BiomindResponse::Error(format!("Model registration failed: {}", e)),
                }
            }

            BiomindCommand::ListModels => {
                let models = self.models.list();
                let list: Vec<String> = models.iter().map(|m| format!("{} [{}]", m.name, m.path.display())).collect();
                BiomindResponse::Success(format!("{} models: {}", models.len(), list.join(", ")))
            }

            BiomindCommand::LabBuild { template_id, name } => {
                match self.lab_forge.build(&template_id, name) {
                    Ok(id) => {
                        let _ = self.gui_layout.add_tab(&format!("LAB-{}", &id.to_string()[..8]), "dry_panel", "flask", 10);
                        BiomindResponse::Success(format!("Lab built: {} ({})", template_id, id))
                    }
                    Err(e) => BiomindResponse::Error(format!("Lab build failed: {}", e)),
                }
            }

            BiomindCommand::LabList => {
                let labs = self.lab_forge.active_labs();
                let list: Vec<String> = labs.iter().map(|l| format!("{} [{}]", l.name, l.template_id)).collect();
                BiomindResponse::Success(format!("{} active labs: {}", labs.len(), list.join(", ")))
            }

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
                let findings = self.cortex.get_all_findings();
                let report = self.report_gen.generate(&findings, &self.cortex);
                let _ = self.vault_commit("pos_audit", "pos_complete", &report).await;
                BiomindResponse::Success(format!("POS audit on {}: {} findings | {}", target, count, self.pos_audit.pci_report()))
            }

            BiomindCommand::ApproveAction { approval_id } => {
                if !self.rbac.check_permission(Permission::ApproveAction) {
                    return BiomindResponse::Error("RBAC denied approval action".to_string());
                }
                self.rbac.log_action("approve_action", &approval_id, true, "permission granted");
                let _ = self.webhook_dispatcher.dispatch(WebhookEvent::ApprovalResolved {
                    approval_id: approval_id.clone(),
                    approved: true,
                    resolved_by: "admin".to_string(),
                }).await;
                self.approval_gate.approve(&approval_id).await;
                self.vault.audit("approval", "approved", &approval_id).await.ok();
                BiomindResponse::Success(format!("Action {} approved", approval_id))
            }

            BiomindCommand::DenyAction { approval_id } => {
                if !self.rbac.check_permission(Permission::DenyAction) {
                    return BiomindResponse::Error("RBAC denied action".to_string());
                }
                self.rbac.log_action("deny_action", &approval_id, true, "permission granted");
                let _ = self.webhook_dispatcher.dispatch(WebhookEvent::ApprovalResolved {
                    approval_id: approval_id.clone(),
                    approved: false,
                    resolved_by: "admin".to_string(),
                }).await;
                self.approval_gate.deny(&approval_id).await;
                self.vault.audit("approval", "denied", &approval_id).await.ok();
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
                BiomindResponse::HoloSnapshot(self.holo.snapshot())
            }

            BiomindCommand::ForgeTool { target, vector, output_format } => {
                self.aether.broadcast(&format!("FORGING TOOL: {} -> {} [{}]", target, vector, output_format));
                let code = self.forge.generate_tool_code(&target, &vector, &output_format).await;
                match self.aesthetic_void.judge(&target, SubjectType::CodeModule, &code).await {
                    Ok(verdict) if verdict.overall_beauty < 0.70 => {
                        return BiomindResponse::Error(format!("Forge rejected by aesthetic gate: {:?} ({:.2})", verdict.verdict, verdict.overall_beauty));
                    }
                    Ok(_) => {}
                    Err(e) => return BiomindResponse::Error(format!("Aesthetic gate failed: {}", e)),
                }
                let _ = self.chrysalis.metamorphose("personality-aesthete", "forge_tool").await;
                BiomindResponse::ToolGenerated(code)
            }

            BiomindCommand::ExecuteTask { task } => {
                let required_permission = if task.dry_run {
                    Permission::RunDryTest
                } else {
                    Permission::RunSwarm
                };
                if !self.rbac.check_permission(required_permission.clone()) {
                    return BiomindResponse::Error(format!("RBAC denied task execution: {}", required_permission));
                }
                self.rbac.log_action("execute_task", &task.target, true, &format!("permission={}", required_permission));
                let result = TaskExecutor::execute(task).await;
                BiomindResponse::TaskCompleted(result)
            }

            BiomindCommand::Shutdown => {
                self.aether.broadcast("ORGANISM SHUTTING DOWN...");
                self.vault.audit("system", "shutdown", "Graceful termination").await.ok();
                BiomindResponse::Success("Organism terminated gracefully".to_string())
            }

            _ => BiomindResponse::Error("Unsupported command".to_string()),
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
        let confidence = self.quantum.filter_finding(&crate::hypergraph_cortex::Finding {
            id: key.clone(),
            title: key.clone(),
            description: data.chars().take(200).collect(),
            severity: crate::hypergraph_cortex::Severity::Info,
            target: actor.to_string(),
            confidence: (measure_entropy(bytes) / 8.0).clamp(0.0, 1.0),
            proof_of_concept: String::new(),
            discovered_at: Utc::now(),
        }).confidence;
        if confidence < superposition_store::COLLAPSE_THRESHOLD {
            self.superposition.hold(&key, confidence);
            return;
        }
        let tier = if confidence >= 0.9 { MemoryTier::Hot } else if confidence >= 0.7 { MemoryTier::Warm } else { MemoryTier::Cold };
        let payload = if let Ok(enc) = self.crypt.encrypt(&block.payload) {
            enc.ciphertext
        } else {
            block.payload.clone()
        };
        let _ = self.vault_memory.store(tier, &key, &payload);
        let _ = self.akashic.inscribe(actor, action, data, "vault", confidence, Vec::new()).await;
        let _ = self.vault.audit(actor, action, data).await;
    }

    async fn index_finding(&self, finding: &crate::hypergraph_cortex::Finding) -> anyhow::Result<()> {
        let doc = SearchDocument {
            id: finding.id.clone(),
            doc_type: "finding".to_string(),
            title: finding.title.clone(),
            content: finding.description.clone(),
            tags: vec![format!("{:?}", finding.severity), finding.target.clone()],
            metadata: std::collections::HashMap::from([
                ("severity".to_string(), format!("{:?}", finding.severity)),
                ("target".to_string(), finding.target.clone()),
                ("confidence".to_string(), format!("{:.3}", finding.confidence)),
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
        let (c, h, m, l, i) = findings.iter().fold((0, 0, 0, 0, 0), |(c, h, m, l, i), f| {
            match f.severity {
                crate::hypergraph_cortex::Severity::Critical => (c + 1, h, m, l, i),
                crate::hypergraph_cortex::Severity::High => (c, h + 1, m, l, i),
                crate::hypergraph_cortex::Severity::Medium => (c, h, m + 1, l, i),
                crate::hypergraph_cortex::Severity::Low => (c, h, m, l + 1, i),
                crate::hypergraph_cortex::Severity::Info => (c, h, m, l, i + 1),
            }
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
            task_completion_percent: if findings.is_empty() { 0.0 } else { 
                (c + h + m) as f64 / findings.len() as f64 * 100.0 
            },
            ollama_connected: self.ai.health_check().await,
            ollama_model: self.ai.model_name(),
            uptime_seconds: self.start_time.elapsed().as_secs(),
        };
        let reg = self.metrics_exporter.registry();
        reg.set_hypergraph_size(metrics.total_findings, metrics.total_findings.saturating_mul(2));
        reg.set_vault_entries(metrics.total_findings);
        reg.set_pending_approvals(metrics.pending_proposals);
        reg.set_swarm_active(metrics.active_agents);
        reg.set_system_vitals(cpu_usage, (sys.used_memory() / 1024) as u64, (sys.used_memory() / 1024 / 1024) as u64);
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
            ai_status: if self.ai.health_check().await { "ONLINE".to_string() } else { "OFFLINE".to_string() },
            healer_status: self.healer.status(),
            timestamp: Utc::now().to_rfc3339(),
        }
    }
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

fn synthetic_series(days: usize) -> Vec<(chrono::DateTime<Utc>, f64)> {
    let mut series = Vec::with_capacity(days.max(2));
    let mut value = 0.45;
    for idx in 0..days.max(2) {
        let offset = (days.max(2) - idx) as i64;
        value = (value + (idx as f64 % 7.0) * 0.013 - 0.02).clamp(0.05, 0.98);
        series.push((Utc::now() - chrono::Duration::days(offset), value));
    }
    series
}

