// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Gossip shard payload captured before a peer dies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoloShard {
    pub shard_id: Uuid,
    pub source_peer: Uuid,
    pub wave: u32,
    pub data: Vec<u8>,
    pub checksum: String,
    pub created_at: DateTime<Utc>,
    pub gossip_round: u32,
}

impl HoloShard {
    pub fn from_peer_data(source_peer: Uuid, wave: u32, data: Vec<u8>) -> Self {
        let checksum = Self::checksum(&data);
        HoloShard {
            shard_id: Uuid::new_v4(),
            source_peer,
            wave,
            data,
            checksum,
            created_at: Utc::now(),
            gossip_round: 0,
        }
    }

    pub fn checksum(data: &[u8]) -> String {
        let hash = Sha256::digest(data);
        format!("{:x}", hash)
    }

    pub fn verify(&self) -> bool {
        Self::checksum(&self.data) == self.checksum
    }

    pub fn advance_gossip(&mut self) {
        self.gossip_round = self.gossip_round.saturating_add(1);
    }
}

/// Collects and distributes shards during peer death gossip.
#[derive(Debug, Default)]
pub struct HoloShardGossip {
    shards: Vec<HoloShard>,
}

impl HoloShardGossip {
    pub fn new() -> Self {
        HoloShardGossip { shards: Vec::new() }
    }

    pub fn capture_before_death(&mut self, source_peer: Uuid, wave: u32, data: Vec<u8>) -> Uuid {
        let shard = HoloShard::from_peer_data(source_peer, wave, data);
        let id = shard.shard_id;
        self.shards.push(shard);
        id
    }

    pub fn gossip_next(&mut self) -> Vec<&HoloShard> {
        for shard in &mut self.shards {
            shard.advance_gossip();
        }
        self.shards.iter().collect()
    }

    pub fn drain_verified(&mut self) -> Vec<HoloShard> {
        let (good, bad): (Vec<_>, Vec<_>) = self.shards.drain(..).partition(|s| s.verify());
        self.shards = bad;
        good
    }

    pub fn pending_count(&self) -> usize {
        self.shards.len()
    }
}
