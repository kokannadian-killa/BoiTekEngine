// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// THE AKASHIC LEDGER: Causal Archaeology
// Every thought, every mutation, every dream is etched into an immutable causal DAG.
// Not for security, but for memory archaeology. The system can excavate backwards
// through layers of influence to find the exact "Big Bang" thought that started the chain.
// And more radically — it can perform causal grafting: transplanting a successful
// reasoning lineage from one domain onto another, like grafting a branch from a tree
// that grows diamonds onto a tree that grows fire.

use anyhow::{anyhow, Result};
use chrono::Utc;
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

/// A causal thought — an operation, observation, or mutation in the organism's memory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalThought {
    pub id: String,
    pub timestamp: String,
    pub actor: String,              // Which organ generated this thought
    pub action: String,             // What was done
    pub payload: String,            // The content (serialized)
    pub hash: String,               // SHA-256 of (id + parent_hashes + payload)
    pub parent_hashes: Vec<String>, // Previous thoughts this one depends on
    pub depth: u64,                 // Distance from genesis
    pub domain: String,             // Which knowledge domain
    pub confidence: f64,            // Certainty of this thought
    pub metadata: HashMap<String, String>,
}

/// A Merkle DAG node — the building block of the Akashic Ledger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleNode {
    pub thought: CausalThought,
    pub children: Vec<String>, // Thought IDs that depend on this one
}

/// Result of vault_commit → inscribe (Integrator graft proof CP-48).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultCommitResult {
    pub hash: String,
    pub depth: u64,
    pub parent_hash: Option<String>,
    pub domain: String,
    pub confidence: f64,
}

/// Causal trace report for `causal_trace` CLI (Integrator graft proof CP-48).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalTraceReport {
    pub query: String,
    pub resolved_hash: String,
    pub lineage: Vec<CausalThought>,
    pub stats: AkashicStats,
}

/// The Akashic Ledger — immutable causal archaeology.
pub struct AkashicLedger {
    nodes: Arc<RwLock<HashMap<String, MerkleNode>>>,
    genesis_hash: Arc<RwLock<Option<String>>>,
    tips: Arc<RwLock<Vec<String>>>, // Latest thoughts (no children yet)
    graft_cache: Arc<RwLock<HashMap<String, Vec<CausalThought>>>>, // Cached lineage grafts
    last_vault_tip: Arc<RwLock<Option<String>>>,
}

impl AkashicLedger {
    pub fn new() -> Self {
        Self {
            nodes: Arc::new(RwLock::new(HashMap::new())),
            genesis_hash: Arc::new(RwLock::new(None)),
            tips: Arc::new(RwLock::new(Vec::new())),
            graft_cache: Arc::new(RwLock::new(HashMap::new())),
            last_vault_tip: Arc::new(RwLock::new(None)),
        }
    }

    /// Vault pipeline: chain each commit to the prior vault tip before inscribing.
    pub async fn inscribe_vault_commit(
        &self,
        actor: &str,
        action: &str,
        payload: &str,
        confidence: f64,
    ) -> Result<VaultCommitResult> {
        let parent = self.last_vault_tip.read().await.clone();
        let parents = parent.clone().map(|p| vec![p]).unwrap_or_default();
        let hash = self
            .inscribe(actor, action, payload, "vault", confidence, parents)
            .await?;
        *self.last_vault_tip.write().await = Some(hash.clone());
        let depth = self.get_thought(&hash).await.map(|t| t.depth).unwrap_or(0);
        Ok(VaultCommitResult {
            hash,
            depth,
            parent_hash: parent,
            domain: "vault".to_string(),
            confidence,
        })
    }

    pub async fn resolve_hash(&self, query: &str) -> Result<String> {
        if query.is_empty() {
            return Err(anyhow!("causal_trace requires a hash or prefix"));
        }
        let nodes = self.nodes.read().await;
        if nodes.contains_key(query) {
            return Ok(query.to_string());
        }
        let matches: Vec<String> = nodes
            .keys()
            .filter(|h| h.starts_with(query))
            .cloned()
            .collect();
        match matches.len() {
            0 => {
                if let Some(tip) = self.last_vault_tip.read().await.clone() {
                    if tip.starts_with(query) {
                        return Ok(tip);
                    }
                }
                Err(anyhow!("No Akashic thought matches prefix '{}'", query))
            }
            1 => Ok(matches[0].clone()),
            _ => Err(anyhow!(
                "Ambiguous hash prefix '{}' ({} matches)",
                query,
                matches.len()
            )),
        }
    }

    pub async fn causal_trace(&self, hash_query: &str) -> Result<CausalTraceReport> {
        let resolved = self.resolve_hash(hash_query).await?;
        let lineage = self.excavate_lineage(&resolved).await?;
        let stats = self.stats().await;
        Ok(CausalTraceReport {
            query: hash_query.to_string(),
            resolved_hash: resolved,
            lineage,
            stats,
        })
    }

    pub fn format_causal_trace_cli(report: &CausalTraceReport) -> String {
        let mut out = String::new();
        out.push_str("=== AKASHIC CAUSAL TRACE ===\n");
        out.push_str(&format!("Query: {}\n", report.query));
        out.push_str(&format!(
            "Resolved: {}…\n",
            &report.resolved_hash[..report.resolved_hash.len().min(16)]
        ));
        out.push_str(&format!(
            "Ledger: {} thoughts | depth {} | {} domains | {} tips\n",
            report.stats.total_thoughts,
            report.stats.max_depth,
            report.stats.unique_domains,
            report.stats.active_tips
        ));
        if let Some(genesis) = &report.stats.genesis_hash {
            out.push_str(&format!(
                "Genesis: {}…\n",
                &genesis[..genesis.len().min(16)]
            ));
        }
        out.push_str(&format!("Lineage ({} steps):\n", report.lineage.len()));
        for (i, thought) in report.lineage.iter().enumerate() {
            out.push_str(&format!(
                "  [{:02}] depth={} actor={} action={} conf={:.2}\n",
                i + 1,
                thought.depth,
                thought.actor,
                thought.action,
                thought.confidence
            ));
        }
        out
    }

    /// Inscribe a new thought into the ledger. Returns its causal hash.
    pub async fn inscribe(
        &self,
        actor: &str,
        action: &str,
        payload: &str,
        domain: &str,
        confidence: f64,
        parents: Vec<String>,
    ) -> Result<String> {
        let id = format!("thought-{}", uuid::Uuid::new_v4());
        let timestamp = Utc::now().to_rfc3339();

        // Calculate depth
        let depth = if parents.is_empty() {
            0
        } else {
            let nodes = self.nodes.read().await;
            parents
                .iter()
                .filter_map(|p| nodes.get(p))
                .map(|n| n.thought.depth + 1)
                .max()
                .unwrap_or(0)
        };

        // Compute hash: SHA-256(id + sorted_parents + payload)
        let mut hasher = Sha256::new();
        hasher.update(id.as_bytes());
        let mut sorted_parents = parents.clone();
        sorted_parents.sort();
        for p in &sorted_parents {
            hasher.update(p.as_bytes());
        }
        hasher.update(payload.as_bytes());
        let hash = format!("{:x}", hasher.finalize());

        let thought = CausalThought {
            id: id.clone(),
            timestamp,
            actor: actor.to_string(),
            action: action.to_string(),
            payload: payload.to_string(),
            hash: hash.clone(),
            parent_hashes: sorted_parents.clone(),
            depth,
            domain: domain.to_string(),
            confidence: confidence.clamp(0.0, 1.0),
            metadata: HashMap::new(),
        };

        let mut nodes = self.nodes.write().await;

        // Update parent children
        for parent_id in &sorted_parents {
            if let Some(parent) = nodes.get_mut(parent_id) {
                parent.children.push(id.clone());
            }
        }

        // If genesis, set it
        if depth == 0 {
            let mut genesis = self.genesis_hash.write().await;
            if genesis.is_none() {
                *genesis = Some(hash.clone());
                info!(
                    "📜 AKASHIC GENESIS: First thought inscribed | Hash: {}",
                    &hash[..16]
                );
            }
        }

        // Remove parents from tips (they now have children)
        {
            let mut tips = self.tips.write().await;
            tips.retain(|t| !sorted_parents.contains(t));
            tips.push(hash.clone());
        }

        nodes.insert(
            hash.clone(),
            MerkleNode {
                thought,
                children: Vec::new(),
            },
        );

        debug!(
            "📜 Thought inscribed: {} | Actor: {} | Action: {} | Depth: {} | Domain: {}",
            &hash[..16],
            actor,
            action,
            depth,
            domain
        );

        Ok(hash)
    }

    /// Retrocausal analysis: given a conclusion hash, excavate backwards to find the
    /// "Big Bang" thought that started the chain. Returns the lineage from genesis to conclusion.
    pub async fn excavate_lineage(&self, conclusion_hash: &str) -> Result<Vec<CausalThought>> {
        let nodes = self.nodes.read().await;
        let mut lineage = Vec::new();
        let mut current = conclusion_hash.to_string();
        let mut visited = HashSet::new();

        while !current.is_empty() && !visited.contains(&current) {
            visited.insert(current.clone());

            if let Some(node) = nodes.get(&current) {
                lineage.push(node.thought.clone());

                // Follow the parent with highest confidence (the "dominant" causal thread)
                if !node.thought.parent_hashes.is_empty() {
                    let best_parent = node
                        .thought
                        .parent_hashes
                        .iter()
                        .filter_map(|p| nodes.get(p))
                        .max_by(|a, b| {
                            a.thought
                                .confidence
                                .partial_cmp(&b.thought.confidence)
                                .unwrap()
                        })
                        .map(|n| n.thought.hash.clone());

                    current = best_parent.unwrap_or_default();
                } else {
                    break; // Genesis reached
                }
            } else {
                return Err(anyhow!("Thought {} not found in Akashic Ledger", current));
            }
        }

        lineage.reverse(); // From genesis to conclusion

        info!(
            "📜 EXCAVATION: {} thoughts traced from genesis to conclusion {}",
            lineage.len(),
            &conclusion_hash[..16]
        );

        Ok(lineage)
    }

    /// Causal grafting: transplant a successful reasoning lineage from one domain onto another.
    /// This is the radical operation — taking a branch that grows diamonds and grafting it
    /// onto a tree that grows fire.
    pub async fn graft_lineage(
        &self,
        source_hash: &str,
        target_domain: &str,
    ) -> Result<Vec<CausalThought>> {
        // Check cache
        {
            let cache = self.graft_cache.read().await;
            if let Some(cached) = cache.get(&format!("{}:{}", source_hash, target_domain)) {
                info!(
                    "📜 GRAFT CACHE HIT: {} → {}",
                    &source_hash[..16],
                    target_domain
                );
                return Ok(cached.clone());
            }
        }

        let source_lineage = self.excavate_lineage(source_hash).await?;
        let source_root_domain = source_lineage
            .last()
            .map(|t| t.domain.clone())
            .unwrap_or_default();

        // Transform each thought into the target domain while preserving causal structure
        let mut grafted = Vec::new();
        let mut previous_hash = String::new();

        for thought in &source_lineage {
            let grafted_thought = CausalThought {
                id: format!("graft-{}", uuid::Uuid::new_v4()),
                timestamp: Utc::now().to_rfc3339(),
                actor: thought.actor.clone(),
                action: format!("graft_{}", thought.action),
                payload: format!(
                    "[GRAFTED from {} to {}] {}",
                    thought.domain, target_domain, thought.payload
                ),
                hash: String::new(), // Will be computed
                parent_hashes: if previous_hash.is_empty() {
                    vec![]
                } else {
                    vec![previous_hash.clone()]
                },
                depth: thought.depth,
                domain: target_domain.to_string(),
                confidence: thought.confidence * 0.9, // Grafted confidence decays slightly
                metadata: {
                    let mut m = thought.metadata.clone();
                    m.insert("graft_source".to_string(), thought.hash.clone());
                    m.insert("graft_original_domain".to_string(), thought.domain.clone());
                    m
                },
            };

            // Compute hash
            let mut hasher = Sha256::new();
            hasher.update(grafted_thought.id.as_bytes());
            for p in &grafted_thought.parent_hashes {
                hasher.update(p.as_bytes());
            }
            hasher.update(grafted_thought.payload.as_bytes());
            let hash = format!("{:x}", hasher.finalize());

            let mut final_thought = grafted_thought;
            final_thought.hash = hash.clone();
            previous_hash = hash;
            grafted.push(final_thought);
        }

        // Cache the graft
        {
            let mut cache = self.graft_cache.write().await;
            cache.insert(
                format!("{}:{}", source_hash, target_domain),
                grafted.clone(),
            );
        }

        warn!(
            "📜 CAUSAL GRAFT: {} thoughts from {} transplanted to {} | Root: {}",
            grafted.len(),
            source_root_domain,
            target_domain,
            &source_hash[..16]
        );

        Ok(grafted)
    }

    /// Find all thoughts in a domain that share a common ancestor.
    pub async fn find_cousins(&self, hash: &str) -> Result<Vec<CausalThought>> {
        let nodes = self.nodes.read().await;
        let mut cousins = Vec::new();

        if let Some(node) = nodes.get(hash) {
            let mut ancestor_queue = node.thought.parent_hashes.clone();
            let mut visited = HashSet::new();

            while let Some(ancestor) = ancestor_queue.pop() {
                if visited.contains(&ancestor) {
                    continue;
                }
                visited.insert(ancestor.clone());

                if let Some(ancestor_node) = nodes.get(&ancestor) {
                    // Collect all children of this ancestor (siblings/cousins)
                    for child_hash in &ancestor_node.children {
                        if child_hash != hash {
                            if let Some(child) = nodes.get(child_hash) {
                                cousins.push(child.thought.clone());
                            }
                        }
                    }
                    ancestor_queue.extend(ancestor_node.thought.parent_hashes.clone());
                }
            }
        }

        Ok(cousins)
    }

    pub async fn stats(&self) -> AkashicStats {
        let nodes = self.nodes.read().await;
        let tips = self.tips.read().await;
        let genesis = self.genesis_hash.read().await;

        let max_depth = nodes.values().map(|n| n.thought.depth).max().unwrap_or(0);
        let domains: HashSet<String> = nodes.values().map(|n| n.thought.domain.clone()).collect();

        AkashicStats {
            total_thoughts: nodes.len(),
            genesis_hash: genesis.clone(),
            active_tips: tips.len(),
            max_depth,
            unique_domains: domains.len(),
            total_grafts: self.graft_cache.read().await.len(),
        }
    }

    pub async fn get_thought(&self, hash: &str) -> Option<CausalThought> {
        self.nodes.read().await.get(hash).map(|n| n.thought.clone())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AkashicStats {
    pub total_thoughts: usize,
    pub genesis_hash: Option<String>,
    pub active_tips: usize,
    pub max_depth: u64,
    pub unique_domains: usize,
    pub total_grafts: usize,
}
