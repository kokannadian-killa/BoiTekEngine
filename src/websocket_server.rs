// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::{BiomindActor, BiomindCommand, BiomindResponse};
use crate::interaction_router::{InteractionRouter, InteractionSource};
use crate::rate_limiter::RateLimiter;
use anyhow::Result;
use futures::{SinkExt, StreamExt};
use log::{debug, error, info, warn};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use tokio::time::interval;
use tokio_tungstenite::accept_async;

/// The WebSocket server is a bridge between the GUI and the Biomind Actor.
/// It does NOT hold a reference to Biomind. It sends commands via the Actor Handle.
/// This eliminates ALL borrow checker issues.

pub struct WebSocketServer {
    actor: BiomindActor,
    event_rx: broadcast::Receiver<String>,
    port: u16,
    rate_limiter: Arc<RateLimiter>,
}

impl WebSocketServer {
    pub fn new(
        actor: BiomindActor,
        event_rx: broadcast::Receiver<String>,
        port: u16,
        rate_limiter: Arc<RateLimiter>,
    ) -> Self {
        WebSocketServer {
            actor,
            event_rx,
            port,
            rate_limiter,
        }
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
                if let Ok(BiomindResponse::MetricsSnapshot(metrics)) =
                    actor_clone.send(BiomindCommand::RequestMetrics).await
                {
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
                if let Ok(BiomindResponse::StateSnapshot(state)) =
                    actor_clone2.send(BiomindCommand::RequestState).await
                {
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
                if let Ok(BiomindResponse::HoloSnapshot(snap)) =
                    actor_holo.send(BiomindCommand::RequestHolo).await
                {
                    let msg = json!({"type": "holo_update", "data": snap}).to_string();
                    let _ = actor_holo.broadcast_event(&msg);
                }
            }
        });

        // Accept connections
        loop {
            let (stream, peer_addr) = listener.accept().await?;
            let actor = self.actor.clone();
            let event_rx = self.event_rx.resubscribe();
            let rate_limiter = self.rate_limiter.clone();

            tokio::spawn(async move {
                if let Err(e) =
                    handle_connection(stream, peer_addr, actor, event_rx, rate_limiter).await
                {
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
    rate_limiter: Arc<RateLimiter>,
) -> Result<()> {
    info!("WebSocket connection from {}", peer_addr);
    let ws_stream = accept_async(stream).await?;
    let (ws_tx, mut ws_rx) = ws_stream.split();
    let ws_tx = Arc::new(Mutex::new(ws_tx));

    // Send welcome
    let welcome = json!({
        "type": "event",
        "event_type": "System",
        "message": "BIOTEKENGINE WebSocket connected. Awaiting commands.",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })
    .to_string();
    ws_tx
        .lock()
        .await
        .send(tokio_tungstenite::tungstenite::Message::Text(welcome))
        .await?;

    // Event broadcast loop
    let ws_tx_events = ws_tx.clone();
    let event_task = tokio::spawn(async move {
        loop {
            match event_rx.recv().await {
                Ok(event) => {
                    let msg = if let Ok(parsed) = serde_json::from_str::<Value>(&event) {
                        if parsed.get("type").and_then(|v| v.as_str()).is_some() {
                            event
                        } else {
                            json!({
                                "type": "event",
                                "event_type": "Info",
                                "message": event,
                                "timestamp": chrono::Utc::now().to_rfc3339()
                            })
                            .to_string()
                        }
                    } else {
                        json!({
                            "type": "event",
                            "event_type": "Info",
                            "message": event,
                            "timestamp": chrono::Utc::now().to_rfc3339()
                        })
                        .to_string()
                    };
                    if ws_tx_events
                        .lock()
                        .await
                        .send(tokio_tungstenite::tungstenite::Message::Text(msg))
                        .await
                        .is_err()
                    {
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

                if let Err(exceeded) = rate_limiter.check(&peer_addr.to_string()).await {
                    ws_tx
                        .lock()
                        .await
                        .send(tokio_tungstenite::tungstenite::Message::Text(
                            exceeded.ws_json(),
                        ))
                        .await?;
                    continue;
                }

                match serde_json::from_str::<Value>(&text) {
                    Ok(cmd_json) => {
                        let cmd =
                            InteractionRouter::from_json(InteractionSource::WebSocket, &cmd_json);
                        match actor.send(cmd).await {
                            Ok(resp) => {
                                let resp_json = InteractionRouter::format_response(&resp);
                                let _ = actor.broadcast_event(&resp_json.to_string());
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
