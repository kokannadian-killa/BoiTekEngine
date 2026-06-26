// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Directed gossip edge between two swarm peers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GossipEdge {
    pub from: Uuid,
    pub to: Uuid,
    pub weight: f32,
    pub last_sync: DateTime<Utc>,
}

/// Maintains gossip topology and propagates messages along edges.
#[derive(Debug, Default)]
pub struct SwarmGossip {
    edges: Vec<GossipEdge>,
    adjacency: HashMap<Uuid, Vec<Uuid>>,
    message_log: Vec<(Uuid, String, DateTime<Utc>)>,
}

impl SwarmGossip {
    pub fn new() -> Self {
        SwarmGossip {
            edges: Vec::new(),
            adjacency: HashMap::new(),
            message_log: Vec::new(),
        }
    }

    pub fn add_edge(&mut self, from: Uuid, to: Uuid, weight: f32) {
        let edge = GossipEdge {
            from,
            to,
            weight,
            last_sync: Utc::now(),
        };
        self.edges.push(edge);
        self.adjacency.entry(from).or_default().push(to);
        self.adjacency.entry(to).or_default().push(from);
    }

    pub fn neighbors(&self, peer: Uuid) -> Vec<Uuid> {
        self.adjacency.get(&peer).cloned().unwrap_or_default()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Flood a message to all reachable peers via BFS.
    pub fn gossip(&mut self, origin: Uuid, message: impl Into<String>) -> Vec<Uuid> {
        let msg = message.into();
        let mut visited = HashSet::new();
        let mut queue = vec![origin];
        let mut reached = Vec::new();

        while let Some(peer) = queue.pop() {
            if !visited.insert(peer) {
                continue;
            }
            reached.push(peer);
            for neighbor in self.neighbors(peer) {
                if !visited.contains(&neighbor) {
                    queue.push(neighbor);
                }
            }
        }

        self.message_log.push((origin, msg, Utc::now()));
        reached
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let edges: Vec<serde_json::Value> = self
            .edges
            .iter()
            .map(|e| {
                serde_json::json!({
                    "from": e.from,
                    "to": e.to,
                    "weight": e.weight,
                    "last_sync": e.last_sync.to_rfc3339(),
                })
            })
            .collect();
        serde_json::json!({
            "edge_count": self.edges.len(),
            "message_count": self.message_log.len(),
            "edges": edges,
        })
    }
}
