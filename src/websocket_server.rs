// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::{BiomindActor, BiomindCommand, BiomindResponse, AetherEvent, EventType};
use anyhow::Result;
use log::{info, warn, error, debug};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::accept_async;
use futures::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::time::interval;

/// The WebSocket server is a bridge between the GUI and the Biomind Actor.
/// It does NOT hold a reference to Biomind. It sends commands via the Actor Handle.
/// This eliminates ALL borrow checker issues.

pub struct WebSocketServer {
    actor: BiomindActor,
    event_rx: broadcast::Receiver<String>,
    port: u16,
}

impl WebSocketServer {
    pub fn new(actor: BiomindActor, event_rx: broadcast::Receiver<String>, port: u16) -> Self {
        WebSocketServer { actor, event_rx, port }
    }

    pub async fn run(self) -> Result<()> {
        let addr = SocketAddr::from(([0, 0, 0, 0], self.port));
        let listener = TcpListener::bind(&addr).await?;
        info!("WebSocket server listening on ws://{}", addr);

        // Spawn metrics broadcaster
        let actor_clone = self.actor.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(2));
            loop {
                ticker.tick().await;
                if let Ok(BiomindResponse::MetricsSnapshot(metrics)) = actor_clone.send(BiomindCommand::RequestMetrics).await {
                    let msg = json!({"type": "metrics", "data": metrics}).to_string();
                    let _ = actor_clone.broadcast_event(&msg);
                }
            }
        });

        // Spawn state broadcaster
        let actor_clone2 = self.actor.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(5));
            loop {
                ticker.tick().await;
                if let Ok(BiomindResponse::StateSnapshot(state)) = actor_clone2.send(BiomindCommand::RequestState).await {
                    let msg = json!({"type": "state", "data": state}).to_string();
                    let _ = actor_clone2.broadcast_event(&msg);
                }
            }
        });

        // Spawn holo cube broadcaster for GUI
        let actor_holo = self.actor.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(1));
            loop {
                ticker.tick().await;
                if let Ok(BiomindResponse::HoloSnapshot(snap)) = actor_holo.send(BiomindCommand::RequestHolo).await {
                    let msg = json!({"type": "holo_update", "data": snap}).to_string();
                    let _ = actor_holo.broadcast_event(&msg);
                }
            }
        });

        // Accept connections
        loop {
            let (stream, peer_addr) = listener.accept().await?;
            let actor = self.actor.clone();
            let mut event_rx = self.event_rx.resubscribe();

            tokio::spawn(async move {
                if let Err(e) = handle_connection(stream, peer_addr, actor, event_rx).await {
                    warn!("WebSocket connection error from {}: {}", peer_addr, e);
                }
            });
        }
    }
}

async fn handle_connection(
    stream: TcpStream,
    peer_addr: SocketAddr,
    actor: BiomindActor,
    mut event_rx: broadcast::Receiver<String>,
) -> Result<()> {
    info!("WebSocket connection from {}", peer_addr);
    let ws_stream = accept_async(stream).await?;
    let (mut ws_tx, mut ws_rx) = ws_stream.split();

    // Send welcome
    let welcome = json!({
        "type": "event",
        "event_type": "System",
        "message": "BIOTEKENGINE WebSocket connected. Awaiting commands.",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }).to_string();
    ws_tx.send(tokio_tungstenite::tungstenite::Message::Text(welcome)).await?;

    // Event broadcast loop
    let actor_for_events = actor.clone();
    let event_task = tokio::spawn(async move {
        loop {
            match event_rx.recv().await {
                Ok(event) => {
                    let msg = json!({
                        "type": "event",
                        "event_type": "Info",
                        "message": event,
                        "timestamp": chrono::Utc::now().to_rfc3339()
                    }).to_string();
                    if ws_tx.send(tokio_tungstenite::tungstenite::Message::Text(msg)).await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    // Command receive loop
    while let Some(msg) = ws_rx.next().await {
        match msg {
            Ok(tokio_tungstenite::tungstenite::Message::Text(text)) => {
                debug!("WS received from {}: {}", peer_addr, text);

                match serde_json::from_str::<Value>(&text) {
                    Ok(cmd_json) => {
                        let cmd = parse_websocket_command(cmd_json);
                        match actor.send(cmd).await {
                            Ok(resp) => {
                                let resp_json = json!({"type": "response", "data": resp});
                                // We can't serialize BiomindResponse directly with serde in all cases,
                                // so we convert to a generic JSON response
                                let resp_str = format!("{:?}", resp); // Simplified for now
                                let _ = actor.broadcast_event(&format!("Command executed: {}", resp_str));
                            }
                            Err(e) => {
                                let _ = actor.broadcast_event(&format!("Command error: {}", e));
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Invalid JSON from {}: {}", peer_addr, e);
                    }
                }
            }
            Ok(tokio_tungstenite::tungstenite::Message::Close(_)) => {
                info!("WebSocket client {} disconnected", peer_addr);
                break;
            }
            Err(e) => {
                error!("WebSocket error from {}: {}", peer_addr, e);
                break;
            }
            _ => {}
        }
    }

    event_task.abort();
    Ok(())
}

fn parse_websocket_command(json: Value) -> BiomindCommand {
    let cmd_type = json.get("command").and_then(|v| v.as_str()).unwrap_or("");
    let target = json.get("target").and_then(|v| v.as_str()).unwrap_or("").to_string();

    match cmd_type {
        "dream" => BiomindCommand::Dream,
        "swarm" => BiomindCommand::SwarmAttack { target },
        "heal" => BiomindCommand::Heal,
        "speak" => BiomindCommand::Speak { prompt: target },
        "report" => BiomindCommand::GenerateReport,
        "patch_gen" => BiomindCommand::GeneratePatches,
        "patch_apply" => BiomindCommand::ApplyPatch { patch_id: target },
        "patch_batch" => BiomindCommand::ApplyBatchPatches,
        "dry_self" => BiomindCommand::DrySelfTest,
        "dry_dummy" => BiomindCommand::DryDummyTest { target },
        "dry_all" => BiomindCommand::DryAllTests,
        "learn" => BiomindCommand::RunAutonomousLearning,
        "knowledge" => BiomindCommand::QueryKnowledge { query: target },
        "prospects" => BiomindCommand::FindProspects,
        "predict" => BiomindCommand::PredictVulnerability { stack: target },
        "approve" => BiomindCommand::ApproveAction { approval_id: target },
        "deny" => BiomindCommand::DenyAction { approval_id: target },
        "metrics" => BiomindCommand::RequestMetrics,
        "state" => BiomindCommand::RequestState,
        "forge" => BiomindCommand::ForgeTool {
            target: target.clone(),
            vector: json.get("vector").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            output_format: json.get("format").and_then(|v| v.as_str()).unwrap_or("bash").to_string(),
        },
        "shutdown" => BiomindCommand::Shutdown,
        _ => BiomindCommand::RequestState,
    }
}
