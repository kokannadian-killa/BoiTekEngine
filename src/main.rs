// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

mod actor_model;
mod aesthetic_void;
mod aether_core;
mod akashic_ledger;
mod alerting;
mod approval_gate;
mod autonomous_learner;
mod backup_engine;
mod biomind;
mod chrysalis_protocol;
mod client_prospector;
mod config;
mod crypt_engine;
mod dreaming_engine;
mod dry_test;
mod genesis_kernel;
mod graphviz_export;
mod gui_layout_registry;
mod gui_server;
mod hardware_interface;
mod health_monitor;
mod holo_image;
mod holo_shard;
mod hypergraph_cortex;
mod interaction_router;
mod knowledge_taxonomy;
mod lab_forge;
mod liminal_interface;
mod local_ai;
mod memory_compressor;
mod metrics_exporter;
mod model_registry;
mod mythogenesis_engine;
mod noospheric_cortex;
mod patch_engine;
mod pattern_recognizer;
mod pos_audit;
mod predictive_engine;
mod probability_mining;
mod quantum_bloom;
mod quantum_ml;
mod rate_limiter;
mod rbac;
mod report_generator;
mod sanitize;
mod scheduler;
mod search_index;
mod superposition_store;
mod swarm;
mod swarm_forge;
mod swarm_gossip;
mod swarm_scaler;
mod symbiogenesis;
mod task_executor;
mod the_healer;
mod the_vault;
mod time_travel;
mod toolset_registry;
mod vault_memory;
mod webhook_dispatcher;
mod websocket_server;

use actor_model::*;
use anyhow::Result;
use biomind::Biomind;
use clap::{Parser, Subcommand};
use config::Config;
use log::info;
use std::path::Path;
use tokio::sync::{broadcast, mpsc, oneshot};

#[derive(Parser)]
#[command(name = "BIOTEKENGINE")]
#[command(about = "Autonomous Adversarial Security Platform v1.0.0-OMEGA")]
#[command(version = "1.0.0-OMEGA")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize organism with authorized scope
    Init { scope_file: String },
    /// Activate DreamingEngine — generate predictive attack hypotheses
    Dream,
    /// Deploy swarm against authorized target
    Swarm { target: String },
    /// Run healer — birth new holo peers (no revival)
    Heal,
    /// Query the local AI (Dolphin 3.0)
    Speak { prompt: String },
    /// Generate security assessment report
    Report,
    /// Generate patches for all findings
    PatchGen,
    /// Apply a specific patch (requires approval)
    PatchApply { patch_id: String },
    /// Apply all pending patches
    PatchBatch,
    /// Run self-diagnostic dry test
    DrySelf,
    /// Run dry test against dummy target
    DryDummy { target: String },
    /// Run ALL dry tests (autonomous learning mode)
    DryAll,
    /// Run autonomous learning cycle
    Learn,
    /// Query the knowledge taxonomy
    Knowledge { query: String },
    /// Search the knowledge index
    Search {
        query: String,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// Find potential clients by pattern
    Prospects,
    /// Predict vulnerability for a technology stack
    Predict { stack: String },
    /// Predict anything across domains
    PredictAnything { target: String },
    /// Predict social trend
    PredictSocial { topic: String },
    /// Predict market trend
    PredictMarket { indicator: String },
    /// Predict adoption curve
    PredictAdoption { technology: String },
    /// Full probability mine pass (domain + target)
    Mine { domain: String, target: String },
    /// Client prospecting veins + ranked prospects
    MineProspect { pattern: String },
    /// Probability mining statistics
    ProbabilityStats,
    /// Propose a seed from a mined vein (approval queue)
    SeedPropose { vein_id: String },
    /// List persisted probability veins
    VeinList,
    /// List seed proposals and planted seeds
    SeedList,
    /// POS retail audit
    PosAudit { target: String },
    /// Model registry commands
    Model {
        #[command(subcommand)]
        action: ModelCommands,
    },
    /// Lab forge commands
    Lab {
        #[command(subcommand)]
        action: LabCommands,
    },
    /// List pending approvals
    Pending,
    /// Approve an action
    Approve { approval_id: String },
    /// Deny an action
    Deny { approval_id: String },
    /// Start the GUI WebSocket server
    Gui,
    /// Health check all organs
    Health,
    /// Export hypergraph to GraphViz DOT
    ExportDot { output: String },
    /// Backup the hypergraph
    Backup,
    /// Execute a raw task
    Execute {
        task_type: String,
        target: String,
        payload: String,
    },
    /// Zebra/Android/iOS lab device status (CP-47)
    HardwareStatus,
    /// Probe a hardware platform (zebra|android|ios)
    HardwareProbe {
        platform: String,
        target: String,
        #[arg(long)]
        payload: Option<String>,
    },
}

#[derive(Subcommand)]
enum ModelCommands {
    /// Register a GGUF model file
    Add {
        path: String,
        #[arg(long)]
        name: Option<String>,
    },
    /// List registered models
    List,
}

#[derive(Subcommand)]
enum LabCommands {
    /// Build a lab from template
    Build { template_id: String, name: String },
    /// List active labs
    List,
    /// Show lab registry status snapshot
    Status,
    /// Tear down a lab by id
    Teardown { lab_id: String },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let banner = r#"
    ╔═══════════════════════════════════════════════════════════════╗
    ║  BIOTEKENGINE v1.0.0-OMEGA                                    ║
    ║  Autonomous Adversarial Security Platform                     ║
    ║  PROPRIETARY & CONFIDENTIAL — AUTHORIZED USE ONLY             ║
    ╚═══════════════════════════════════════════════════════════════╝
    "#;
    println!("{}", banner);

    let cli = Cli::parse();
    let config = Config::load("config/biotekengine.toml")?;

    // Create the actor channels
    let (cmd_tx, cmd_rx) =
        mpsc::channel::<(BiomindCommand, oneshot::Sender<BiomindResponse>)>(1024);
    let (event_tx, _event_rx) = broadcast::channel::<String>(1024);

    let actor = BiomindActor::new(cmd_tx, event_tx.clone());

    // Spawn the Biomind actor on a LocalSet (mythogenesis uses !Send RNG across await).
    let biomind = Biomind::new(config.clone(), event_tx.clone()).await?;
    let local = tokio::task::LocalSet::new();
    let biomind_handle = local.spawn_local(async move {
        biomind.run(cmd_rx).await;
    });

    local
        .run_until(async move { run_cli(cli, actor, event_tx).await })
        .await?;

    biomind_handle.abort();
    Ok(())
}

async fn run_cli(cli: Cli, actor: BiomindActor, event_tx: broadcast::Sender<String>) -> Result<()> {
    match cli.command {
        Commands::Init { scope_file } => {
            let scope = tokio::fs::read_to_string(&scope_file).await?;
            let resp = actor
                .send(BiomindCommand::InitializeScope { scope })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::Dream => {
            println!("Activating DreamingEngine...");
            let resp = actor.send(BiomindCommand::Dream).await?;
            println!("{}", format_response(resp));
        }

        Commands::Swarm { target } => {
            println!("Deploying swarm against: {}", target);
            let resp = actor.send(BiomindCommand::SwarmAttack { target }).await?;
            println!("{}", format_response(resp));
        }

        Commands::Heal => {
            let resp = actor.send(BiomindCommand::Heal).await?;
            println!("{}", format_response(resp));
        }

        Commands::Speak { prompt } => {
            println!("Querying Lilith Core (Dolphin 3.0)...");
            let resp = actor.send(BiomindCommand::Speak { prompt }).await?;
            println!("{}", format_response(resp));
        }

        Commands::Report => {
            println!("Generating security assessment report...");
            let resp = actor.send(BiomindCommand::GenerateReport).await?;
            println!("{}", format_response(resp));
        }

        Commands::PatchGen => {
            println!("Generating patches...");
            let resp = actor.send(BiomindCommand::GeneratePatches).await?;
            println!("{}", format_response(resp));
        }

        Commands::PatchApply { patch_id } => {
            println!("Applying patch {}...", patch_id);
            let resp = actor.send(BiomindCommand::ApplyPatch { patch_id }).await?;
            println!("{}", format_response(resp));
        }

        Commands::PatchBatch => {
            println!("Applying all pending patches...");
            let resp = actor.send(BiomindCommand::ApplyBatchPatches).await?;
            println!("{}", format_response(resp));
        }

        Commands::DrySelf => {
            println!("Running self-diagnostic...");
            let resp = actor.send(BiomindCommand::DrySelfTest).await?;
            println!("{}", format_response(resp));
        }

        Commands::DryDummy { target } => {
            println!("Running dry test against: {}", target);
            let resp = actor.send(BiomindCommand::DryDummyTest { target }).await?;
            println!("{}", format_response(resp));
        }

        Commands::DryAll => {
            println!("Running ALL dry tests (autonomous learning mode)...");
            let resp = actor.send(BiomindCommand::DryAllTests).await?;
            println!("{}", format_response(resp));
        }

        Commands::Learn => {
            println!("Running autonomous learning cycle...");
            let resp = actor.send(BiomindCommand::RunAutonomousLearning).await?;
            println!("{}", format_response(resp));
        }

        Commands::Knowledge { query } => {
            let resp = actor.send(BiomindCommand::QueryKnowledge { query }).await?;
            println!("{}", format_response(resp));
        }

        Commands::Search { query, limit } => {
            let resp = actor.send(BiomindCommand::Search { query, limit }).await?;
            println!("{}", format_response(resp));
        }

        Commands::Prospects => {
            println!("Finding potential clients...");
            let resp = actor.send(BiomindCommand::FindProspects).await?;
            println!("{}", format_response(resp));
        }

        Commands::Predict { stack } => {
            println!("Predicting vulnerability for: {}", stack);
            let resp = actor
                .send(BiomindCommand::PredictVulnerability { stack })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::PredictAnything { target } => {
            println!("Predicting across domains for: {}", target);
            let resp = actor
                .send(BiomindCommand::PredictAnything { target })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::PredictSocial { topic } => {
            let resp = actor.send(BiomindCommand::PredictSocial { topic }).await?;
            println!("{}", format_response(resp));
        }

        Commands::PredictMarket { indicator } => {
            let resp = actor
                .send(BiomindCommand::PredictMarket { indicator })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::PredictAdoption { technology } => {
            let resp = actor
                .send(BiomindCommand::PredictAdoption { technology })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::Mine { domain, target } => {
            let resp = actor
                .send(BiomindCommand::MineProbability {
                    domain,
                    target: Some(target),
                })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::MineProspect { pattern } => {
            let resp = actor.send(BiomindCommand::MineProspect { pattern }).await?;
            println!("{}", format_response(resp));
        }

        Commands::ProbabilityStats => {
            let resp = actor.send(BiomindCommand::ProbabilityStats).await?;
            println!("{}", format_response(resp));
        }

        Commands::SeedPropose { vein_id } => {
            let resp = actor.send(BiomindCommand::SeedPropose { vein_id }).await?;
            println!("{}", format_response(resp));
        }

        Commands::VeinList => {
            let resp = actor.send(BiomindCommand::VeinList).await?;
            println!("{}", format_response(resp));
        }

        Commands::SeedList => {
            let resp = actor.send(BiomindCommand::SeedList).await?;
            println!("{}", format_response(resp));
        }

        Commands::PosAudit { target } => {
            println!("Running POS audit on: {}", target);
            let resp = actor.send(BiomindCommand::PosAudit { target }).await?;
            println!("{}", format_response(resp));
        }

        Commands::Model { action } => match action {
            ModelCommands::Add { path, name } => {
                let resp = actor
                    .send(BiomindCommand::RegisterModel { path, name })
                    .await?;
                println!("{}", format_response(resp));
            }
            ModelCommands::List => {
                let resp = actor.send(BiomindCommand::ListModels).await?;
                println!("{}", format_response(resp));
            }
        },

        Commands::Lab { action } => match action {
            LabCommands::Build { template_id, name } => {
                let resp = actor
                    .send(BiomindCommand::LabBuild { template_id, name })
                    .await?;
                println!("{}", format_response(resp));
            }
            LabCommands::List => {
                let resp = actor.send(BiomindCommand::LabList).await?;
                println!("{}", format_response(resp));
            }
            LabCommands::Status => {
                let resp = actor.send(BiomindCommand::LabStatus).await?;
                println!("{}", format_response(resp));
            }
            LabCommands::Teardown { lab_id } => {
                let resp = actor.send(BiomindCommand::LabTeardown { lab_id }).await?;
                println!("{}", format_response(resp));
            }
        },

        Commands::Pending => {
            let resp = actor.send(BiomindCommand::RequestMetrics).await?;
            println!("{}", format_response(resp));
        }

        Commands::Approve { approval_id } => {
            let resp = actor
                .send(BiomindCommand::ApproveAction { approval_id })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::Deny { approval_id } => {
            let resp = actor
                .send(BiomindCommand::DenyAction { approval_id })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::Gui => {
            println!("Starting BIOTEKENGINE GUI — static http://0.0.0.0:8080 + ws://0.0.0.0:8765");
            let health_monitor = health_monitor::HealthMonitor::new(actor.clone());
            tokio::spawn(async move {
                health_monitor.run().await;
            });

            let scheduler = scheduler::Scheduler::new();
            scheduler.register_defaults().await;
            let scheduler_actor = actor.clone();
            scheduler
                .start(move |job| {
                    let scheduler_actor = scheduler_actor.clone();
                    tokio::spawn(async move {
                        let started = std::time::Instant::now();
                        let outcome = match job.job_type {
                            scheduler::JobType::AutonomousLearning => scheduler_actor
                                .send(BiomindCommand::RunAutonomousLearning)
                                .await
                                .map(|resp| format_response(resp)),
                            scheduler::JobType::HealthCheck => scheduler_actor
                                .send(BiomindCommand::RequestMetrics)
                                .await
                                .map(|resp| format_response(resp)),
                            scheduler::JobType::Backup => scheduler_actor
                                .send(BiomindCommand::RunBackup)
                                .await
                                .map(|resp| format_response(resp)),
                            scheduler::JobType::ReportGeneration => scheduler_actor
                                .send(BiomindCommand::GenerateReport)
                                .await
                                .map(|resp| format_response(resp)),
                            scheduler::JobType::DryTestBatch => scheduler_actor
                                .send(BiomindCommand::RunNightlyLearnLoop)
                                .await
                                .map(|resp| format_response(resp)),
                            scheduler::JobType::ProspectScan => scheduler_actor
                                .send(BiomindCommand::MineProspect {
                                    pattern: "all".to_string(),
                                })
                                .await
                                .map(|resp| format_response(resp)),
                            _ => Ok(format!("No-op job {}", job.name)),
                        };

                        scheduler::JobResult {
                            job_id: job.id,
                            success: outcome.is_ok(),
                            message: outcome.unwrap_or_else(|e| e.to_string()),
                            duration_ms: started.elapsed().as_millis() as u64,
                        }
                    })
                })
                .await?;
            let event_rx = event_tx.subscribe();
            let rate_limiter = std::sync::Arc::new(rate_limiter::RateLimiter::with_defaults());
            let ws_server =
                websocket_server::WebSocketServer::new(actor.clone(), event_rx, 8765, rate_limiter);
            let gui_static = gui_server::GuiServer::new("gui").with_port(8080);
            tokio::select! {
                r = ws_server.run() => r?,
                r = gui_static.run() => r?,
            }
        }

        Commands::Health => {
            let resp = actor.send(BiomindCommand::RequestMetrics).await?;
            println!("{}", format_response(resp));
        }

        Commands::ExportDot { output } => {
            println!("Exporting hypergraph to GraphViz DOT...");
            let resp = actor.send(BiomindCommand::RequestState).await?;
            println!("{}", format_response(resp));
        }

        Commands::Backup => {
            println!("Backing up vault, taxonomy, and cortex...");
            let resp = actor.send(BiomindCommand::RunBackup).await?;
            println!("{}", format_response(resp));
        }

        Commands::HardwareStatus => {
            let resp = actor.send(BiomindCommand::HardwareStatus).await?;
            println!("{}", format_response(resp));
        }

        Commands::HardwareProbe {
            platform,
            target,
            payload,
        } => {
            let resp = actor
                .send(BiomindCommand::HardwareProbe {
                    platform,
                    target,
                    payload,
                })
                .await?;
            println!("{}", format_response(resp));
        }

        Commands::Execute {
            task_type,
            target,
            payload,
        } => {
            use actor_model::{SwarmTask, TaskType};
            use serde_json::json;
            use uuid::Uuid;

            let tt = match task_type.as_str() {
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
            };

            let task = SwarmTask {
                id: format!("manual-{}", Uuid::new_v4()),
                task_type: tt,
                target,
                payload,
                metadata: json!({}),
                dry_run: false,
                requires_approval: true,
                created_at: chrono::Utc::now().to_rfc3339(),
            };

            let resp = actor.send(BiomindCommand::ExecuteTask { task }).await?;
            println!("{}", format_response(resp));
        }
    }

    // Graceful shutdown
    let _ = actor.send(BiomindCommand::Shutdown).await;

    Ok(())
}

fn format_response(resp: BiomindResponse) -> String {
    match resp {
        BiomindResponse::Success(msg) => format!("[OK] {}", msg),
        BiomindResponse::Error(msg) => format!("[ERROR] {}", msg),
        BiomindResponse::StateSnapshot(state) => format!("[STATE] {:?}", state),
        BiomindResponse::MetricsSnapshot(m) => format!(
            "[METRICS] CPU: {:.1}% | Mem: {:.0}MB | Agents: {} | Findings: {} (C:{} H:{} M:{} L:{} I:{}) | Ollama: {} | Uptime: {}s",
            m.cpu_kernel_percent + m.cpu_cortex_percent,
            m.memory_graph_mb + m.memory_sandbox_mb,
            m.active_agents,
            m.total_findings,
            m.critical_count, m.high_count, m.medium_count, m.low_count, m.info_count,
            if m.ollama_connected { "ONLINE" } else { "OFFLINE" },
            m.uptime_seconds
        ),
        BiomindResponse::ReportGenerated(report) => format!("[REPORT] {} chars generated", report.len()),
        BiomindResponse::PatchesGenerated(patches) => format!("[PATCHES] {} patches generated: {:?}", patches.len(), patches),
        BiomindResponse::PatchApplied(msg) => format!("[PATCH] {}", msg),
        BiomindResponse::Findings(f) => format!("[FINDINGS] {} findings discovered", f.len()),
        BiomindResponse::Predictions(p) => format!("[PREDICTIONS] {} hypotheses generated", p.len()),
        BiomindResponse::KnowledgeResults(k) => format!("[KNOWLEDGE] {} entries found", k.len()),
        BiomindResponse::SearchResults(results) => format!("[SEARCH] {} documents found", results.len()),
        BiomindResponse::PredictionText(text) => format!("[PREDICTION] {}", text),
        BiomindResponse::Prospects(p) => format!("[PROSPECTS] {} potential clients identified", p.len()),
        BiomindResponse::PendingApprovals(a) => format!("[APPROVALS] {} pending", a.len()),
        BiomindResponse::ToolGenerated(code) => format!("[TOOL] {} chars generated", code.len()),
        BiomindResponse::TaskCompleted(result) => format!(
            "[TASK] {} | Success: {} | Exit: {} | Findings: {} | Time: {}ms",
            result.task_id, result.success, result.exit_code, result.findings.len(), result.execution_time_ms
        ),
        BiomindResponse::HoloSnapshot(s) => format!("[HOLO] {} peers wave {}", s.get("peer_count").and_then(|v| v.as_u64()).unwrap_or(0), s.get("wave_tier").and_then(|v| v.as_u64()).unwrap_or(0)),
        BiomindResponse::LabStatusSnapshot(s) => format!("[LAB-STATUS] {}", s),
        BiomindResponse::Pong => "[PONG]".to_string(),
    }
}
