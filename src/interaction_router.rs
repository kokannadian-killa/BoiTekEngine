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
                limit: payload
                    .get("limit")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(10) as usize,
            },
            "prospects" => BiomindCommand::FindProspects,
            "predict" => BiomindCommand::PredictVulnerability {
                stack: target.to_string(),
            },
            "predict_anything" => BiomindCommand::PredictAnything {
                target: target.to_string(),
            },
            "model_add" => BiomindCommand::RegisterModel {
                path: target.to_string(),
                name: payload.get("name").and_then(|v| v.as_str()).map(String::from),
            },
            "lab_build" => BiomindCommand::LabBuild {
                template_id: payload.get("template_id").and_then(|v| v.as_str()).unwrap_or(&target).to_string(),
                name: payload.get("name").and_then(|v| v.as_str()).unwrap_or("lab").to_string(),
            },
            "lab_list" => BiomindCommand::LabList,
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
            BiomindResponse::StateSnapshot(s) => json!({ "status": "ok", "type": "state", "data": s }),
            BiomindResponse::MetricsSnapshot(m) => {
                json!({ "status": "ok", "type": "metrics", "data": m })
            }
            BiomindResponse::ReportGenerated(r) => {
                json!({ "status": "ok", "type": "report", "length": r.len() })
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
                json!({ "status": "ok", "tool_length": code.len() })
            }
            BiomindResponse::TaskCompleted(t) => json!({ "status": "ok", "task": t }),
            BiomindResponse::HoloSnapshot(s) => json!({ "status": "ok", "type": "holo_update", "data": s }),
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
            BiomindCommand::RegisterModel { .. } => "model_add",
            BiomindCommand::ListModels => "model_list",
            BiomindCommand::LabList => "lab_list",
            BiomindCommand::LabBuild { .. } => "lab_build",
            BiomindCommand::PosAudit { .. } => "pos_audit",
            BiomindCommand::ApproveAction { .. } => "approve",
            BiomindCommand::DenyAction { .. } => "deny",
            BiomindCommand::RequestMetrics => "metrics",
            BiomindCommand::RequestState => "state",
            BiomindCommand::RequestHolo => "holo",
            BiomindCommand::ForgeTool { .. } => "forge",
            BiomindCommand::ExecuteTask { .. } => "execute",
            BiomindCommand::Shutdown => "shutdown",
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
    log::debug!(
        "routing {:?} action={} target={}",
        source,
        action,
        target
    );
    InteractionRouter::from_action(source, action, target, &json!({}))
}
