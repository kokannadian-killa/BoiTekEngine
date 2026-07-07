// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::crypt_engine::CryptEngine;
use crate::hypergraph_cortex::{CortexEdge, CortexNode, HypergraphCortex};
use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use sled::Db;
use std::collections::HashMap;
use std::path::Path;

/// Time Travel is the organism's ability to remember every version of itself.
/// Every mutation to the hypergraph creates a snapshot.
/// You can travel to any point in time and see exactly what the organism knew then.
/// This is not backup. This is consciousness with memory.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub label: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub nodes: Vec<CortexNode>,
    pub edges: Vec<SnapshotEdge>,
    pub checksum: String,
    pub parent_id: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotEdge {
    pub from_index: usize,
    pub to_index: usize,
    pub edge_type: CortexEdge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    pub snapshots: Vec<GraphSnapshot>,
    pub current_index: usize,
}

pub struct TimeTravel {
    db: Db,
    crypt: CryptEngine,
    timeline: Timeline,
    auto_snapshot_interval: u64, // minutes
}

impl TimeTravel {
    pub fn new(data_dir: &str, crypt: CryptEngine) -> Result<Self> {
        let path = Path::new(data_dir).join("timelines");
        std::fs::create_dir_all(&path)?;
        let db = sled::open(path)?;

        let timeline = Self::load_timeline(&db)?;

        info!(
            "TIME TRAVEL: Engine initialized. {} snapshots in timeline.",
            timeline.snapshots.len()
        );

        Ok(TimeTravel {
            db,
            crypt,
            timeline,
            auto_snapshot_interval: 60, // snapshot every hour
        })
    }

    /// Create a snapshot of the current hypergraph state
    pub async fn snapshot(
        &mut self,
        cortex: &HypergraphCortex,
        label: &str,
        tags: Vec<String>,
    ) -> Result<String> {
        let id = format!("snapshot_{}", Utc::now().timestamp_millis());

        let nodes = cortex.export_nodes();

        let mut edges = Vec::new();
        for (from_index, to_index, edge_type) in cortex.export_edges() {
            edges.push(SnapshotEdge {
                from_index,
                to_index,
                edge_type,
            });
        }

        let checksum = Self::calculate_checksum(&nodes, &edges);
        let node_count = nodes.len();
        let edge_count = edges.len();

        let parent_id = self.timeline.snapshots.last().map(|s| s.id.clone());

        let snapshot = GraphSnapshot {
            id: id.clone(),
            timestamp: Utc::now(),
            label: label.to_string(),
            node_count,
            edge_count,
            nodes,
            edges,
            checksum,
            parent_id,
            tags,
        };

        // Encrypt and persist
        let serialized = serde_json::to_vec(&snapshot)?;
        let encrypted = self.crypt.seal(&serialized)?;
        self.db
            .insert(format!("snapshot:{}", id), encrypted.as_bytes())?;
        self.db.flush()?;

        self.timeline.snapshots.push(snapshot);
        self.timeline.current_index = self.timeline.snapshots.len() - 1;
        self.save_timeline()?;

        info!(
            "TIME TRAVEL: Snapshot {} created | {} nodes, {} edges | '{}'",
            id, node_count, edge_count, label
        );

        Ok(id)
    }

    /// Travel to a specific snapshot and restore the hypergraph
    pub async fn travel_to(&self, snapshot_id: &str) -> Result<GraphSnapshot> {
        let encrypted = self
            .db
            .get(format!("snapshot:{}", snapshot_id))?
            .ok_or_else(|| anyhow::anyhow!("Snapshot {} not found", snapshot_id))?;

        let encrypted_str = String::from_utf8(encrypted.to_vec())?;
        let decrypted = self.crypt.unseal(&encrypted_str)?;
        let snapshot: GraphSnapshot = serde_json::from_slice(&decrypted)?;

        info!(
            "TIME TRAVEL: Traveling to snapshot {} from {} | {} nodes, {} edges",
            snapshot_id, snapshot.timestamp, snapshot.node_count, snapshot.edge_count
        );

        Ok(snapshot)
    }

    /// Get the difference between two snapshots
    pub fn diff(&self, from_id: &str, to_id: &str) -> Result<SnapshotDiff> {
        let from = self.get_snapshot(from_id)?;
        let to = self.get_snapshot(to_id)?;

        let mut added_nodes = Vec::new();
        let mut removed_nodes = Vec::new();
        let mut added_edges = Vec::new();
        let mut removed_edges = Vec::new();

        // Find added nodes (in 'to' but not in 'from')
        for node in &to.nodes {
            let node_id = Self::extract_node_id(node);
            if !from
                .nodes
                .iter()
                .any(|n| Self::extract_node_id(n) == node_id)
            {
                added_nodes.push(node.clone());
            }
        }

        // Find removed nodes
        for node in &from.nodes {
            let node_id = Self::extract_node_id(node);
            if !to.nodes.iter().any(|n| Self::extract_node_id(n) == node_id) {
                removed_nodes.push(node.clone());
            }
        }

        info!(
            "TIME TRAVEL: Diff between {} and {}: +{} nodes, -{} nodes, +{} edges, -{} edges",
            from_id,
            to_id,
            added_nodes.len(),
            removed_nodes.len(),
            added_edges.len(),
            removed_edges.len()
        );

        Ok(SnapshotDiff {
            from_id: from_id.to_string(),
            to_id: to_id.to_string(),
            from_timestamp: from.timestamp,
            to_timestamp: to.timestamp,
            added_nodes,
            removed_nodes,
            added_edges,
            removed_edges,
        })
    }

    /// List all snapshots in the timeline
    pub fn list_snapshots(&self) -> Vec<SnapshotSummary> {
        self.timeline
            .snapshots
            .iter()
            .map(|s| SnapshotSummary {
                id: s.id.clone(),
                timestamp: s.timestamp,
                label: s.label.clone(),
                node_count: s.node_count,
                edge_count: s.edge_count,
                tags: s.tags.clone(),
                is_current: s.id == self.timeline.snapshots[self.timeline.current_index].id,
            })
            .collect()
    }

    /// Prune old snapshots, keeping only the most recent N
    pub async fn prune(&mut self, keep: usize) -> Result<usize> {
        if self.timeline.snapshots.len() <= keep {
            return Ok(0);
        }

        let to_remove = self.timeline.snapshots.len() - keep;
        let removed: Vec<_> = self.timeline.snapshots.drain(0..to_remove).collect();

        for snapshot in &removed {
            self.db.remove(format!("snapshot:{}", snapshot.id))?;
            info!(
                "TIME TRAVEL: Pruned snapshot {} from {}",
                snapshot.id, snapshot.timestamp
            );
        }

        self.db.flush()?;
        self.save_timeline()?;

        Ok(removed.len())
    }

    /// Get the current lineage (chain of snapshots from genesis to now)
    pub fn lineage(&self) -> Vec<SnapshotSummary> {
        let mut chain = Vec::new();
        let mut current = self.timeline.snapshots.get(self.timeline.current_index);

        while let Some(snap) = current {
            chain.push(SnapshotSummary {
                id: snap.id.clone(),
                timestamp: snap.timestamp,
                label: snap.label.clone(),
                node_count: snap.node_count,
                edge_count: snap.edge_count,
                tags: snap.tags.clone(),
                is_current: snap.id == self.timeline.snapshots[self.timeline.current_index].id,
            });

            current = snap
                .parent_id
                .as_ref()
                .and_then(|pid| self.timeline.snapshots.iter().find(|s| s.id == *pid));
        }

        chain.reverse();
        chain
    }

    /// Auto-snapshot if interval has passed
    pub async fn maybe_auto_snapshot(
        &mut self,
        cortex: &HypergraphCortex,
    ) -> Result<Option<String>> {
        if self.timeline.snapshots.is_empty() {
            return Ok(Some(
                self.snapshot(cortex, "genesis", vec!["auto".to_string()])
                    .await?,
            ));
        }

        let last = &self.timeline.snapshots[self.timeline.current_index];
        let elapsed = Utc::now().signed_duration_since(last.timestamp);

        if elapsed.num_minutes() >= self.auto_snapshot_interval as i64 {
            let id = self
                .snapshot(
                    cortex,
                    &format!("auto_{}", Utc::now().timestamp()),
                    vec!["auto".to_string()],
                )
                .await?;
            Ok(Some(id))
        } else {
            Ok(None)
        }
    }

    fn get_snapshot(&self, id: &str) -> Result<GraphSnapshot> {
        let encrypted = self
            .db
            .get(format!("snapshot:{}", id))?
            .ok_or_else(|| anyhow::anyhow!("Snapshot not found"))?;
        let encrypted_str = String::from_utf8(encrypted.to_vec())?;
        let decrypted = self.crypt.unseal(&encrypted_str)?;
        Ok(serde_json::from_slice(&decrypted)?)
    }

    fn extract_node_id(node: &CortexNode) -> String {
        match node {
            CortexNode::Asset { id, .. } => id.clone(),
            CortexNode::Finding { id, .. } => id.clone(),
            CortexNode::Technique { id, .. } => id.clone(),
            CortexNode::Mitigation { id, .. } => id.clone(),
            CortexNode::Prediction { id, .. } => id.clone(),
        }
    }

    fn calculate_checksum(nodes: &[CortexNode], edges: &[SnapshotEdge]) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(&serde_json::to_vec(nodes).unwrap_or_default());
        hasher.update(&serde_json::to_vec(edges).unwrap_or_default());
        format!("{:x}", hasher.finalize())[..16].to_string()
    }

    fn load_timeline(db: &Db) -> Result<Timeline> {
        match db.get("timeline:meta")? {
            Some(data) => {
                let encrypted_str = String::from_utf8(data.to_vec())?;
                // Timeline metadata is not encrypted for quick access
                Ok(serde_json::from_slice(&data)?)
            }
            None => Ok(Timeline {
                snapshots: Vec::new(),
                current_index: 0,
            }),
        }
    }

    fn save_timeline(&self) -> Result<()> {
        let serialized = serde_json::to_vec(&self.timeline)?;
        self.db.insert("timeline:meta", serialized)?;
        self.db.flush()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotSummary {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub label: String,
    pub node_count: usize,
    pub edge_count: usize,
    pub tags: Vec<String>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiff {
    pub from_id: String,
    pub to_id: String,
    pub from_timestamp: DateTime<Utc>,
    pub to_timestamp: DateTime<Utc>,
    pub added_nodes: Vec<CortexNode>,
    pub removed_nodes: Vec<CortexNode>,
    pub added_edges: Vec<SnapshotEdge>,
    pub removed_edges: Vec<SnapshotEdge>,
}
