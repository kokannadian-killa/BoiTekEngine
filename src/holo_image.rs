// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Lifecycle state of a HoloSwarm peer node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeerState {
    Idle,
    Active,
    Processing,
    Error,
    Complete,
    Warning,
}

/// A single peer in the HoloSwarm holographic image.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoloPeer {
    pub id: Uuid,
    pub label: String,
    pub state: PeerState,
    pub wave: u32,
    pub payload_hash: String,
    pub last_seen: DateTime<Utc>,
    pub absorbed_from: Option<Uuid>,
}

/// Holographic swarm image — peer registry with wave-tier scaling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoloImage {
    pub id: Uuid,
    pub peers: HashMap<Uuid, HoloPeer>,
    pub wave_tier: u32,
    pub created_at: DateTime<Utc>,
}

impl HoloImage {
    pub fn new(wave_tier: u32) -> Self {
        HoloImage {
            id: Uuid::new_v4(),
            peers: HashMap::new(),
            wave_tier,
            created_at: Utc::now(),
        }
    }

    pub fn add_peer(&mut self, label: impl Into<String>, wave: u32) -> Uuid {
        let id = Uuid::new_v4();
        let peer = HoloPeer {
            id,
            label: label.into(),
            state: PeerState::Idle,
            wave,
            payload_hash: String::new(),
            last_seen: Utc::now(),
            absorbed_from: None,
        };
        self.peers.insert(id, peer);
        id
    }

    /// Merge a dying peer's state into a survivor, preserving lineage.
    pub fn absorb_peer(&mut self, dying_id: Uuid, survivor_id: Uuid) -> anyhow::Result<()> {
        let dying = self
            .peers
            .get(&dying_id)
            .ok_or_else(|| anyhow::anyhow!("dying peer not found: {}", dying_id))?
            .clone();
        let survivor = self
            .peers
            .get_mut(&survivor_id)
            .ok_or_else(|| anyhow::anyhow!("survivor peer not found: {}", survivor_id))?;
        survivor.payload_hash = dying.payload_hash;
        survivor.absorbed_from = Some(dying_id);
        survivor.state = PeerState::Processing;
        survivor.last_seen = Utc::now();
        if let Some(dying_peer) = self.peers.get_mut(&dying_id) {
            dying_peer.state = PeerState::Complete;
        }
        Ok(())
    }

    pub fn set_peer_state(&mut self, peer_id: Uuid, state: PeerState) -> anyhow::Result<()> {
        let peer = self
            .peers
            .get_mut(&peer_id)
            .ok_or_else(|| anyhow::anyhow!("peer not found: {}", peer_id))?;
        peer.state = state;
        peer.last_seen = Utc::now();
        Ok(())
    }

    /// JSON snapshot for GUI rendering.
    pub fn snapshot(&self) -> serde_json::Value {
        let peer_list: Vec<serde_json::Value> = self
            .peers
            .values()
            .map(|p| {
                let state = match p.state {
                    PeerState::Idle => "IDLE",
                    PeerState::Active => "ACTIVE",
                    PeerState::Processing => "PROCESSING",
                    PeerState::Error => "ERROR",
                    PeerState::Complete => "COMPLETE",
                    PeerState::Warning => "WARNING",
                };
                serde_json::json!({
                    "id": p.id,
                    "name": p.label,
                    "label": p.label,
                    "state": state,
                    "wave": p.wave,
                    "payload_hash": p.payload_hash,
                    "last_seen": p.last_seen.to_rfc3339(),
                    "absorbed_from": p.absorbed_from,
                })
            })
            .collect();
        serde_json::json!({
            "image_id": self.id,
            "wave_tier": self.wave_tier,
            "peer_count": self.peers.len(),
            "created_at": self.created_at.to_rfc3339(),
            "peers": peer_list,
        })
    }
}
