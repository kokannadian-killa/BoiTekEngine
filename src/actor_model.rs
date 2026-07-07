// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use chrono::Utc;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, mpsc, oneshot};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BiomindCommand {
    InitializeScope {
        scope: String,
    },
    Dream,
    SwarmAttack {
        target: String,
    },
    Heal,
    Speak {
        prompt: String,
    },
    GenerateReport,
    GeneratePatches,
    ApplyPatch {
        patch_id: String,
    },
    ApplyBatchPatches,
    DrySelfTest,
    DryDummyTest {
        target: String,
    },
    DryAllTests,
    RunAutonomousLearning,
    QueryKnowledge {
        query: String,
    },
    Search {
        query: String,
        limit: usize,
    },
    FindProspects,
    PredictVulnerability {
        stack: String,
    },
    PredictAnything {
        target: String,
    },
    PredictSocial {
        topic: String,
    },
    PredictMarket {
        indicator: String,
    },
    PredictAdoption {
        technology: String,
    },
    CausalTrace {
        hash: String,
    },
    NoosphereIngest {
        domain: String,
        source: String,
        payload: String,
        intensity: f64,
    },
    Metamorphose {
        personality: String,
        trigger: String,
    },
    SymbioRegister {
        name: String,
        endpoint: String,
        partner_type: String,
        capabilities: Vec<String>,
    },
    SymbioHandshake {
        partner_id: String,
    },
    SymbioFuse {
        partner_id: String,
        payload: String,
    },
    SymbioDrift {
        partner_id: String,
    },
    SymbioStatus,
    AestheticJudge {
        subject: String,
        subject_type: String,
        code: String,
    },
    MineProbability {
        domain: String,
        target: Option<String>,
    },
    MineProspect {
        pattern: String,
    },
    ProbabilityStats,
    SeedPropose {
        vein_id: String,
    },
    VeinList,
    SeedList,
    GenerateScripture {
        event_type: String,
        event_data: String,
        entities: Vec<String>,
    },
    LiminalRecord {
        event_type: String,
        target: String,
        duration_ms: u64,
        metadata: serde_json::Value,
    },
    RegisterModel {
        path: String,
        name: Option<String>,
    },
    ListModels,
    LabBuild {
        template_id: String,
        name: String,
    },
    LabList,
    LabStatus,
    LabTeardown {
        lab_id: String,
    },
    HoloPeerAction {
        peer_id: String,
        action: String,
    },
    RunBackup,
    RunNightlyLearnLoop,
    PosAudit {
        target: String,
    },
    ApproveAction {
        approval_id: String,
    },
    DenyAction {
        approval_id: String,
    },
    RequestMetrics,
    RequestState,
    RequestHolo,
    ForgeTool {
        target: String,
        vector: String,
        output_format: String,
    },
    ExecuteTask {
        task: SwarmTask,
    },
    HardwareStatus,
    HardwareProbe {
        platform: String,
        target: String,
        payload: Option<String>,
    },
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BiomindResponse {
    Success(String),
    Error(String),
    StateSnapshot(OrganismState),
    MetricsSnapshot(SystemMetrics),
    HoloSnapshot(serde_json::Value),
    LabStatusSnapshot(serde_json::Value),
    ReportGenerated(String),
    PatchesGenerated(Vec<String>),
    PatchApplied(String),
    Findings(Vec<crate::hypergraph_cortex::Finding>),
    Predictions(Vec<crate::hypergraph_cortex::Prediction>),
    PredictionText(String),
    KnowledgeResults(Vec<crate::knowledge_taxonomy::KnowledgeEntry>),
    SearchResults(Vec<crate::search_index::SearchDocument>),
    Prospects(Vec<crate::client_prospector::Prospect>),
    PendingApprovals(Vec<crate::approval_gate::PendingApproval>),
    ToolGenerated(String),
    TaskCompleted(TaskResult),
    Pong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganismState {
    pub genesis_healthy: bool,
    pub cortex_nodes: usize,
    pub cortex_edges: usize,
    pub swarm_active: usize,
    pub swarm_pending: usize,
    pub vault_entries: usize,
    pub last_dream: String,
    pub ai_status: String,
    pub healer_status: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_kernel_percent: f64,
    pub cpu_cortex_percent: f64,
    pub memory_graph_mb: f64,
    pub memory_sandbox_mb: f64,
    pub active_agents: usize,
    pub pending_proposals: usize,
    pub total_findings: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub info_count: usize,
    pub task_completion_percent: f64,
    pub ollama_connected: bool,
    pub ollama_model: String,
    pub uptime_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmTask {
    pub id: String,
    pub task_type: TaskType,
    pub target: String,
    pub payload: String,
    pub metadata: serde_json::Value,
    pub dry_run: bool,
    pub requires_approval: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskType {
    HttpProbe,
    PortScan,
    ServiceFingerprint,
    SshCommand,
    AdbShell,
    ZebraProbe,
    IosTest,
    Subprocess,
    CustomScript,
    SelfTest,
    DryTest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: String,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub findings: Vec<crate::hypergraph_cortex::Finding>,
    pub execution_time_ms: u64,
    pub timestamp: String,
}

#[derive(Clone)]
pub struct BiomindActor {
    pub cmd_tx: mpsc::Sender<(BiomindCommand, oneshot::Sender<BiomindResponse>)>,
    pub event_tx: broadcast::Sender<String>,
}

impl BiomindActor {
    pub fn new(
        cmd_tx: mpsc::Sender<(BiomindCommand, oneshot::Sender<BiomindResponse>)>,
        event_tx: broadcast::Sender<String>,
    ) -> Self {
        BiomindActor { cmd_tx, event_tx }
    }

    pub async fn send(&self, cmd: BiomindCommand) -> Result<BiomindResponse> {
        let (resp_tx, resp_rx) = oneshot::channel();
        self.cmd_tx.send((cmd, resp_tx)).await?;
        let resp = resp_rx.await?;
        Ok(resp)
    }

    pub fn broadcast_event(&self, event: &str) {
        let _ = self.event_tx.send(event.to_string());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AetherEvent {
    pub id: String,
    pub timestamp: String,
    pub source: String,
    pub event_type: EventType,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    Info,
    Ok,
    Warn,
    Error,
    Critical,
    Dream,
    Swarm,
    Heal,
    Patch,
    Learn,
    System,
}
