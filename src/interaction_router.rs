// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::{BiomindCommand, BiomindResponse, SwarmTask, TaskType};
use crate::sanitize::Sanitizer;
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

/// Source channel for incoming organism commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionSource {
    Gui,
    Cli,
    WebSocket,
}

/// Routes parsed commands from GUI/CLI/WebSocket to BiomindCommand.
pub struct InteractionRouter;

impl InteractionRouter {
    pub fn from_json(source: InteractionSource, payload: &Value) -> BiomindCommand {
        let action = payload
            .get("action")
            .or_else(|| payload.get("command"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let target = payload
            .get("target")
            .or_else(|| payload.get("prompt"))
            .or_else(|| payload.get("query"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        Self::from_action(source, action, target, payload)
    }

    pub fn from_cli(action: &str, args: &[String]) -> BiomindCommand {
        let target = args.first().cloned().unwrap_or_default();
        Self::from_action(InteractionSource::Cli, action, &target, &json!({}))
    }

    fn from_action(
        _source: InteractionSource,
        action: &str,
        target: &str,
        payload: &Value,
    ) -> BiomindCommand {
        let action = Sanitizer::id(action).unwrap_or_else(|_| action.to_string());
        let target = Sanitizer::command(target)
            .or_else(|_| Sanitizer::target(target))
            .or_else(|_| Sanitizer::path(target))
            .unwrap_or_else(|_| target.to_string());

        match action.as_str() {
            "init" | "initialize" => BiomindCommand::InitializeScope {
                scope: target.to_string(),
            },
            "dream" => BiomindCommand::Dream,
            "swarm" | "attack" => BiomindCommand::SwarmAttack {
                target: target.to_string(),
            },
            "heal" => BiomindCommand::Heal,
            "speak" | "query" => BiomindCommand::Speak {
                prompt: target.to_string(),
            },
            "report" => BiomindCommand::GenerateReport,
            "patch_gen" => BiomindCommand::GeneratePatches,
            "patch_apply" => BiomindCommand::ApplyPatch {
                patch_id: target.to_string(),
            },
            "patch_batch" => BiomindCommand::ApplyBatchPatches,
            "dry_self" => BiomindCommand::DrySelfTest,
            "dry_dummy" => BiomindCommand::DryDummyTest {
                target: target.to_string(),
            },
            "dry_all" => BiomindCommand::DryAllTests,
            "learn" => BiomindCommand::RunAutonomousLearning,
            "knowledge" => BiomindCommand::QueryKnowledge {
                query: target.to_string(),
            },
            "search" => BiomindCommand::Search {
                query: payload
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                limit: payload.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as usize,
            },
            "prospects" => BiomindCommand::FindProspects,
            "predict" => BiomindCommand::PredictVulnerability {
                stack: target.to_string(),
            },
            "predict_anything" => BiomindCommand::PredictAnything {
                target: target.to_string(),
            },
            "predict_social" => BiomindCommand::PredictSocial {
                topic: target.to_string(),
            },
            "predict_market" => BiomindCommand::PredictMarket {
                indicator: target.to_string(),
            },
            "predict_adoption" => BiomindCommand::PredictAdoption {
                technology: target.to_string(),
            },
            "causal_trace" => BiomindCommand::CausalTrace {
                hash: target.to_string(),
            },
            "noosphere_ingest" => BiomindCommand::NoosphereIngest {
                domain: payload
                    .get("domain")
                    .and_then(|v| v.as_str())
                    .unwrap_or("cyber")
                    .to_string(),
                source: payload
                    .get("source")
                    .and_then(|v| v.as_str())
                    .unwrap_or("api")
                    .to_string(),
                payload: payload
                    .get("payload")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                intensity: payload
                    .get("intensity")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.5),
            },
            "metamorphose" => BiomindCommand::Metamorphose {
                personality: payload
                    .get("personality")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                trigger: payload
                    .get("trigger")
                    .and_then(|v| v.as_str())
                    .unwrap_or("manual")
                    .to_string(),
            },
            "symbio_register" => BiomindCommand::SymbioRegister {
                name: payload
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                endpoint: payload
                    .get("endpoint")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                partner_type: payload
                    .get("partner_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("GenericApi")
                    .to_string(),
                capabilities: payload
                    .get("capabilities")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
            },
            "symbio_handshake" => BiomindCommand::SymbioHandshake {
                partner_id: target.to_string(),
            },
            "symbio_fuse" => BiomindCommand::SymbioFuse {
                partner_id: target.to_string(),
                payload: payload
                    .get("payload")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            },
            "symbio_drift" => BiomindCommand::SymbioDrift {
                partner_id: target.to_string(),
            },
            "symbio_status" => BiomindCommand::SymbioStatus,
            "aesthetic_judge" => BiomindCommand::AestheticJudge {
                subject: payload
                    .get("subject")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                subject_type: payload
                    .get("subject_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Algorithm")
                    .to_string(),
                code: payload
                    .get("code")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
            },
            "mine" | "mine_probability" => {
                let domain = payload
                    .get("domain")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target);
                let mine_target = payload
                    .get("target")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| {
                        if target.is_empty() {
                            None
                        } else {
                            Some(target.to_string())
                        }
                    });
                BiomindCommand::MineProbability {
                    domain: domain.to_string(),
                    target: mine_target,
                }
            }
            "mine_prospect" | "mine-prospect" => BiomindCommand::MineProspect {
                pattern: payload
                    .get("pattern")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
            },
            "probability_stats" | "probability-stats" => BiomindCommand::ProbabilityStats,
            "seed_propose" | "seed-propose" => BiomindCommand::SeedPropose {
                vein_id: payload
                    .get("vein_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
            },
            "vein_list" | "vein-list" => BiomindCommand::VeinList,
            "seed_list" | "seed-list" => BiomindCommand::SeedList,
            "generate_scripture" => BiomindCommand::GenerateScripture {
                event_type: payload
                    .get("event_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                event_data: payload
                    .get("event_data")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                entities: payload
                    .get("entities")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
            },
            "liminal_record" => BiomindCommand::LiminalRecord {
                event_type: payload
                    .get("event_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("click")
                    .to_string(),
                target: payload
                    .get("target")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                duration_ms: payload
                    .get("duration_ms")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0),
                metadata: payload.get("metadata").cloned().unwrap_or(json!({})),
            },
            "model_add" => BiomindCommand::RegisterModel {
                path: target.to_string(),
                name: payload
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(String::from),
            },
            "lab_build" => BiomindCommand::LabBuild {
                template_id: payload
                    .get("template_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                name: payload
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("lab")
                    .to_string(),
            },
            "lab_list" => BiomindCommand::LabList,
            "lab_status" => BiomindCommand::LabStatus,
            "lab_teardown" => BiomindCommand::LabTeardown {
                lab_id: payload
                    .get("lab_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
            },
            "holo_peer_action" => BiomindCommand::HoloPeerAction {
                peer_id: payload
                    .get("peer")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&target)
                    .to_string(),
                action: payload
                    .get("peer_action")
                    .and_then(|v| v.as_str())
                    .unwrap_or("inspect")
                    .to_string(),
            },
            "pos_audit" => BiomindCommand::PosAudit {
                target: target.to_string(),
            },
            "approve" => BiomindCommand::ApproveAction {
                approval_id: target.to_string(),
            },
            "deny" => BiomindCommand::DenyAction {
                approval_id: target.to_string(),
            },
            "metrics" => BiomindCommand::RequestMetrics,
            "state" => BiomindCommand::RequestState,
            "holo" => BiomindCommand::RequestHolo,
            "forge" => BiomindCommand::ForgeTool {
                target: target.to_string(),
                vector: payload
                    .get("vector")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default")
                    .to_string(),
                output_format: payload
                    .get("format")
                    .and_then(|v| v.as_str())
                    .unwrap_or("rust")
                    .to_string(),
            },
            "execute" | "task" => {
                let task_type = payload
                    .get("task_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("http");
                BiomindCommand::ExecuteTask {
                    task: SwarmTask {
                        id: format!("route-{}", Uuid::new_v4()),
                        task_type: parse_task_type(task_type),
                        target: target.to_string(),
                        payload: payload
                            .get("payload")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        metadata: payload.get("metadata").cloned().unwrap_or(json!({})),
                        dry_run: payload
                            .get("dry_run")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false),
                        requires_approval: true,
                        created_at: Utc::now().to_rfc3339(),
                    },
                }
            }
            "shutdown" => BiomindCommand::Shutdown,
            _ => BiomindCommand::RequestState,
        }
    }

    pub fn format_response(resp: &BiomindResponse) -> Value {
        match resp {
            BiomindResponse::Success(msg) => json!({ "status": "ok", "message": msg }),
            BiomindResponse::Error(msg) => json!({ "status": "error", "message": msg }),
            BiomindResponse::StateSnapshot(s) => {
                json!({ "status": "ok", "type": "state", "data": s })
            }
            BiomindResponse::MetricsSnapshot(m) => {
                json!({ "status": "ok", "type": "metrics", "data": m })
            }
            BiomindResponse::ReportGenerated(r) => {
                json!({ "status": "ok", "type": "audit_report_ready", "data": { "report": r, "length": r.len() } })
            }
            BiomindResponse::PatchesGenerated(p) => {
                json!({ "status": "ok", "type": "patches", "count": p.len(), "ids": p })
            }
            BiomindResponse::PatchApplied(msg) => json!({ "status": "ok", "patch": msg }),
            BiomindResponse::Findings(f) => json!({ "status": "ok", "findings": f.len() }),
            BiomindResponse::Predictions(p) => json!({ "status": "ok", "predictions": p.len() }),
            BiomindResponse::KnowledgeResults(k) => json!({ "status": "ok", "entries": k.len() }),
            BiomindResponse::SearchResults(results) => {
                json!({ "status": "ok", "type": "search_result", "data": { "count": results.len(), "results": results } })
            }
            BiomindResponse::Prospects(p) => json!({ "status": "ok", "prospects": p.len() }),
            BiomindResponse::PendingApprovals(a) => json!({ "status": "ok", "pending": a.len() }),
            BiomindResponse::ToolGenerated(code) => {
                json!({
                    "status": "ok",
                    "type": "tool_forged",
                    "data": { "tool": { "code": code, "length": code.len() } }
                })
            }
            BiomindResponse::TaskCompleted(t) => json!({ "status": "ok", "task": t }),
            BiomindResponse::HoloSnapshot(s) => {
                json!({ "status": "ok", "type": "holo_update", "data": s })
            }
            BiomindResponse::LabStatusSnapshot(s) => {
                json!({ "status": "ok", "type": "lab_status", "data": s })
            }
            BiomindResponse::PredictionText(text) => {
                json!({ "status": "ok", "type": "prediction_text", "text": text })
            }
            BiomindResponse::Pong => json!({ "status": "ok", "pong": true }),
        }
    }

    pub fn dispatch_label(cmd: &BiomindCommand) -> &'static str {
        match cmd {
            BiomindCommand::InitializeScope { .. } => "init",
            BiomindCommand::Dream => "dream",
            BiomindCommand::SwarmAttack { .. } => "swarm",
            BiomindCommand::Heal => "heal",
            BiomindCommand::Speak { .. } => "speak",
            BiomindCommand::GenerateReport => "report",
            BiomindCommand::GeneratePatches => "patch_gen",
            BiomindCommand::ApplyPatch { .. } => "patch_apply",
            BiomindCommand::ApplyBatchPatches => "patch_batch",
            BiomindCommand::DrySelfTest => "dry_self",
            BiomindCommand::DryDummyTest { .. } => "dry_dummy",
            BiomindCommand::DryAllTests => "dry_all",
            BiomindCommand::RunAutonomousLearning => "learn",
            BiomindCommand::QueryKnowledge { .. } => "knowledge",
            BiomindCommand::Search { .. } => "search",
            BiomindCommand::FindProspects => "prospects",
            BiomindCommand::PredictVulnerability { .. } => "predict",
            BiomindCommand::PredictAnything { .. } => "predict_anything",
            BiomindCommand::PredictSocial { .. } => "predict_social",
            BiomindCommand::PredictMarket { .. } => "predict_market",
            BiomindCommand::PredictAdoption { .. } => "predict_adoption",
            BiomindCommand::CausalTrace { .. } => "causal_trace",
            BiomindCommand::NoosphereIngest { .. } => "noosphere_ingest",
            BiomindCommand::Metamorphose { .. } => "metamorphose",
            BiomindCommand::SymbioRegister { .. } => "symbio_register",
            BiomindCommand::SymbioHandshake { .. } => "symbio_handshake",
            BiomindCommand::SymbioFuse { .. } => "symbio_fuse",
            BiomindCommand::SymbioDrift { .. } => "symbio_drift",
            BiomindCommand::SymbioStatus => "symbio_status",
            BiomindCommand::AestheticJudge { .. } => "aesthetic_judge",
            BiomindCommand::MineProbability { .. } => "mine",
            BiomindCommand::MineProspect { .. } => "mine_prospect",
            BiomindCommand::ProbabilityStats => "probability_stats",
            BiomindCommand::SeedPropose { .. } => "seed_propose",
            BiomindCommand::VeinList => "vein_list",
            BiomindCommand::SeedList => "seed_list",
            BiomindCommand::GenerateScripture { .. } => "generate_scripture",
            BiomindCommand::LiminalRecord { .. } => "liminal_record",
            BiomindCommand::RegisterModel { .. } => "model_add",
            BiomindCommand::ListModels => "model_list",
            BiomindCommand::LabList => "lab_list",
            BiomindCommand::LabBuild { .. } => "lab_build",
            BiomindCommand::LabStatus => "lab_status",
            BiomindCommand::LabTeardown { .. } => "lab_teardown",
            BiomindCommand::HoloPeerAction { .. } => "holo_peer_action",
            BiomindCommand::RunBackup => "backup",
            BiomindCommand::RunNightlyLearnLoop => "nightly_learn",
            BiomindCommand::PosAudit { .. } => "pos_audit",
            BiomindCommand::ApproveAction { .. } => "approve",
            BiomindCommand::DenyAction { .. } => "deny",
            BiomindCommand::RequestMetrics => "metrics",
            BiomindCommand::RequestState => "state",
            BiomindCommand::RequestHolo => "holo",
            BiomindCommand::ForgeTool { .. } => "forge",
            BiomindCommand::ExecuteTask { .. } => "execute",
            BiomindCommand::Shutdown => "shutdown",
            _ => "unknown",
        }
    }
}

fn parse_task_type(s: &str) -> TaskType {
    match s {
        "http" => TaskType::HttpProbe,
        "portscan" => TaskType::PortScan,
        "fingerprint" => TaskType::ServiceFingerprint,
        "ssh" => TaskType::SshCommand,
        "adb" => TaskType::AdbShell,
        "zebra" => TaskType::ZebraProbe,
        "ios" => TaskType::IosTest,
        "subprocess" => TaskType::Subprocess,
        "custom" => TaskType::CustomScript,
        "selftest" => TaskType::SelfTest,
        "dry" => TaskType::DryTest,
        _ => TaskType::HttpProbe,
    }
}

pub fn route_and_log(source: InteractionSource, action: &str, target: &str) -> BiomindCommand {
    log::debug!("routing {:?} action={} target={}", source, action, target);
    InteractionRouter::from_action(source, action, target, &json!({}))
}
