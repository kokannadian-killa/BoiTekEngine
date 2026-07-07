// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::config::Config;
use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{debug, info, warn};
use petgraph::graph::{Graph, NodeIndex};
use petgraph::Direction;
use serde::{Deserialize, Serialize};
use sled::Db;
use std::collections::HashMap;
use uuid::Uuid;

/// The Hypergraph Cortex is the organism's memory.
/// Every node, every edge, every finding, every prediction is persisted to sled.
/// The organism NEVER forgets. It only grows.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CortexNode {
    Asset {
        id: String,
        name: String,
        asset_type: String,
        metadata: serde_json::Value,
    },
    Finding {
        id: String,
        severity: Severity,
        title: String,
        description: String,
        proof_of_concept: String,
        discovered_at: DateTime<Utc>,
        confidence: f64,
    },
    Technique {
        id: String,
        name: String,
        mitre_id: Option<String>,
    },
    Mitigation {
        id: String,
        description: String,
        difficulty: String,
    },
    Prediction {
        id: String,
        target: String,
        description: String,
        confidence: f64,
        predicted_at: DateTime<Utc>,
        technique: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CortexEdge {
    Affects,
    Mitigates,
    Predicts,
    DependsOn,
    SimilarTo,
    EvolvedFrom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub target: String,
    pub severity: Severity,
    pub title: String,
    pub description: String,
    pub proof_of_concept: String,
    pub discovered_at: DateTime<Utc>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub id: String,
    pub target: String,
    pub description: String,
    pub confidence: f64,
    pub predicted_at: DateTime<Utc>,
    pub technique: String,
}

pub struct HypergraphCortex {
    graph: Graph<CortexNode, CortexEdge>,
    node_map: HashMap<String, NodeIndex>,
    db: Db,
    db_path: String,
}

impl HypergraphCortex {
    pub fn new(config: &Config) -> Result<Self> {
        let path = std::path::Path::new(&config.cortex.data_dir).join("cortex");
        std::fs::create_dir_all(&path)?;
        let db = sled::open(&path)?;

        let mut cortex = HypergraphCortex {
            graph: Graph::new(),
            node_map: HashMap::new(),
            db,
            db_path: path.to_string_lossy().to_string(),
        };

        // Load persisted graph from sled
        cortex.load_from_db()?;

        info!(
            "HYPERGRAPH CORTEX LOADED: {} nodes, {} edges from {}",
            cortex.graph.node_count(),
            cortex.graph.edge_count(),
            cortex.db_path
        );

        Ok(cortex)
    }

    /// Persist ALL nodes to sled
    fn persist_node(&self, id: &str, node: &CortexNode) -> Result<()> {
        let key = format!("node:{}", id);
        let value = serde_json::to_vec(node)?;
        self.db.insert(key, value)?;
        self.db.flush()?;
        Ok(())
    }

    /// Persist ALL edges to sled
    fn persist_edge(&self, from: &str, to: &str, edge: &CortexEdge) -> Result<()> {
        let key = format!("edge:{}:{}", from, to);
        let value = serde_json::to_vec(edge)?;
        self.db.insert(key, value)?;
        self.db.flush()?;
        Ok(())
    }

    /// Load the entire graph from sled on startup
    fn load_from_db(&mut self) -> Result<()> {
        // Load nodes
        for item in self.db.iter() {
            let (key, value) = item?;
            let key_str = String::from_utf8_lossy(&key);
            if key_str.starts_with("node:") {
                let node: CortexNode = serde_json::from_slice(&value)?;
                let id = match &node {
                    CortexNode::Asset { id, .. } => id.clone(),
                    CortexNode::Finding { id, .. } => id.clone(),
                    CortexNode::Technique { id, .. } => id.clone(),
                    CortexNode::Mitigation { id, .. } => id.clone(),
                    CortexNode::Prediction { id, .. } => id.clone(),
                };
                let idx = self.graph.add_node(node);
                self.node_map.insert(id, idx);
            }
        }

        // Load edges
        for item in self.db.iter() {
            let (key, value) = item?;
            let key_str = String::from_utf8_lossy(&key);
            if key_str.starts_with("edge:") {
                let parts: Vec<&str> = key_str.split(':').collect();
                if parts.len() == 3 {
                    let from_id = parts[1];
                    let to_id = parts[2];
                    let edge: CortexEdge = serde_json::from_slice(&value)?;
                    if let (Some(&from_idx), Some(&to_idx)) =
                        (self.node_map.get(from_id), self.node_map.get(to_id))
                    {
                        self.graph.add_edge(from_idx, to_idx, edge);
                    }
                }
            }
        }

        Ok(())
    }

    pub fn add_finding(&mut self, finding: &Finding) -> Result<()> {
        let node = CortexNode::Finding {
            id: finding.id.clone(),
            severity: finding.severity.clone(),
            title: finding.title.clone(),
            description: finding.description.clone(),
            proof_of_concept: finding.proof_of_concept.clone(),
            discovered_at: finding.discovered_at,
            confidence: finding.confidence,
        };

        let idx = self.graph.add_node(node.clone());
        self.node_map.insert(finding.id.clone(), idx);
        self.persist_node(&finding.id, &node)?;

        // Link to target asset if exists
        if let Some(&target_idx) = self.node_map.get(&finding.target) {
            self.graph.add_edge(idx, target_idx, CortexEdge::Affects);
            self.persist_edge(&finding.id, &finding.target, &CortexEdge::Affects)?;
        }

        debug!(
            "Hypergraph: Added finding {} — {}",
            finding.id, finding.title
        );
        Ok(())
    }

    pub fn add_prediction(&mut self, prediction: &Prediction) -> Result<()> {
        let node = CortexNode::Prediction {
            id: prediction.id.clone(),
            target: prediction.target.clone(),
            description: prediction.description.clone(),
            confidence: prediction.confidence,
            predicted_at: prediction.predicted_at,
            technique: prediction.technique.clone(),
        };

        let idx = self.graph.add_node(node.clone());
        self.node_map.insert(prediction.id.clone(), idx);
        self.persist_node(&prediction.id, &node)?;

        if let Some(&target_idx) = self.node_map.get(&prediction.target) {
            self.graph.add_edge(idx, target_idx, CortexEdge::Predicts);
            self.persist_edge(&prediction.id, &prediction.target, &CortexEdge::Predicts)?;
        }

        debug!(
            "Hypergraph: Added prediction {} — {}",
            prediction.id, prediction.technique
        );
        Ok(())
    }

    pub fn add_asset(
        &mut self,
        name: &str,
        asset_type: &str,
        metadata: serde_json::Value,
    ) -> Result<String> {
        let id = format!("asset-{}", Uuid::new_v4());
        let node = CortexNode::Asset {
            id: id.clone(),
            name: name.to_string(),
            asset_type: asset_type.to_string(),
            metadata,
        };

        let idx = self.graph.add_node(node.clone());
        self.node_map.insert(id.clone(), idx);
        self.persist_node(&id, &node)?;

        info!("Hypergraph: Added asset {} — {} ({})", id, name, asset_type);
        Ok(id)
    }

    pub fn get_all_findings(&self) -> Vec<Finding> {
        let mut findings = Vec::new();
        for idx in self.graph.node_indices() {
            if let CortexNode::Finding {
                id,
                severity,
                title,
                description,
                proof_of_concept,
                discovered_at,
                confidence,
            } = &self.graph[idx]
            {
                // Find target by following Affects edge backwards
                let mut target = "unknown".to_string();
                for neighbor in self.graph.neighbors_directed(idx, Direction::Outgoing) {
                    if let CortexNode::Asset { name, .. } = &self.graph[neighbor] {
                        target = name.clone();
                        break;
                    }
                }
                findings.push(Finding {
                    id: id.clone(),
                    target,
                    severity: severity.clone(),
                    title: title.clone(),
                    description: description.clone(),
                    proof_of_concept: proof_of_concept.clone(),
                    discovered_at: *discovered_at,
                    confidence: *confidence,
                });
            }
        }
        findings.sort_by(|a, b| b.discovered_at.cmp(&a.discovered_at));
        findings
    }

    pub fn get_all_predictions(&self) -> Vec<Prediction> {
        let mut predictions = Vec::new();
        for idx in self.graph.node_indices() {
            if let CortexNode::Prediction {
                id,
                target,
                description,
                confidence,
                predicted_at,
                technique,
            } = &self.graph[idx]
            {
                predictions.push(Prediction {
                    id: id.clone(),
                    target: target.clone(),
                    description: description.clone(),
                    confidence: *confidence,
                    predicted_at: *predicted_at,
                    technique: technique.clone(),
                });
            }
        }
        predictions.sort_by(|a, b| b.predicted_at.cmp(&a.predicted_at));
        predictions
    }

    pub fn get_context_for_ai(&self, target: &str) -> String {
        let mut context = String::new();
        context.push_str(&format!("Hypergraph Context for {}:\n", target));
        context.push_str(&format!(
            "Total nodes: {} | Total edges: {}\n",
            self.graph.node_count(),
            self.graph.edge_count()
        ));

        // Find related findings
        let findings = self.get_all_findings();
        let related: Vec<_> = findings
            .iter()
            .filter(|f| f.target == target)
            .take(10)
            .collect();

        if !related.is_empty() {
            context.push_str("\nRelated Findings:\n");
            for f in related {
                context.push_str(&format!(
                    "- [{}] {} (confidence: {:.0}%)\n",
                    match f.severity {
                        Severity::Critical => "CRIT",
                        Severity::High => "HIGH",
                        Severity::Medium => "MED",
                        Severity::Low => "LOW",
                        Severity::Info => "INFO",
                    },
                    f.title,
                    f.confidence * 100.0
                ));
            }
        }

        context.push_str(&format!("\nTotal findings in graph: {}\n", findings.len()));
        context
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// Export all nodes for time-travel snapshots.
    pub fn export_nodes(&self) -> Vec<CortexNode> {
        self.graph
            .node_indices()
            .map(|idx| self.graph[idx].clone())
            .collect()
    }

    /// Export all edges for time-travel snapshots.
    pub fn export_edges(&self) -> Vec<(usize, usize, CortexEdge)> {
        let mut index_map = std::collections::HashMap::new();
        for (i, idx) in self.graph.node_indices().enumerate() {
            index_map.insert(idx, i);
        }
        let mut edges = Vec::new();
        for edge_idx in self.graph.edge_indices() {
            if let Some((from, to)) = self.graph.edge_endpoints(edge_idx) {
                if let (Some(&fi), Some(&ti)) = (index_map.get(&from), index_map.get(&to)) {
                    edges.push((fi, ti, self.graph[edge_idx].clone()));
                }
            }
        }
        edges
    }

    /// Export graph to GraphViz DOT format for visualization
    pub fn export_dot(&self) -> String {
        let mut dot = String::from("digraph Hypergraph {\n");
        dot.push_str("  rankdir=LR;\n");
        dot.push_str("  node [shape=box, style=\"rounded,filled\"];\n\n");

        for idx in self.graph.node_indices() {
            let label = match &self.graph[idx] {
                CortexNode::Asset { name, .. } => format!("Asset: {}", name),
                CortexNode::Finding {
                    title, severity, ..
                } => format!(
                    "Finding: [{}] {}",
                    match severity {
                        Severity::Critical => "CRIT",
                        Severity::High => "HIGH",
                        Severity::Medium => "MED",
                        Severity::Low => "LOW",
                        Severity::Info => "INFO",
                    },
                    title
                ),
                CortexNode::Technique { name, .. } => format!("Technique: {}", name),
                CortexNode::Mitigation { description, .. } => format!(
                    "Mitigation: {}",
                    description.chars().take(30).collect::<String>()
                ),
                CortexNode::Prediction { technique, .. } => format!("Prediction: {}", technique),
            };
            dot.push_str(&format!(
                "  \"{}\" [label=\"{}\"];\n",
                idx.index(),
                label.replace("\"", "\\\"")
            ));
        }

        for edge in self.graph.edge_indices() {
            let (from, to) = self.graph.edge_endpoints(edge).unwrap();
            let label = match self.graph[edge] {
                CortexEdge::Affects => "affects",
                CortexEdge::Mitigates => "mitigates",
                CortexEdge::Predicts => "predicts",
                CortexEdge::DependsOn => "depends_on",
                CortexEdge::SimilarTo => "similar_to",
                CortexEdge::EvolvedFrom => "evolved_from",
            };
            dot.push_str(&format!(
                "  \"{}\" -> \"{}\" [label=\"{}\"];\n",
                from.index(),
                to.index(),
                label
            ));
        }

        dot.push_str("}\n");
        dot
    }

    /// Backup the entire graph to a timestamped file
    pub fn backup(&self) -> Result<String> {
        let backup_path = format!(
            "{}/backup_{}.sled",
            self.db_path,
            Utc::now().format("%Y%m%d_%H%M%S")
        );
        std::fs::create_dir_all(&backup_path)?;
        let backup_db = sled::open(&backup_path)?;

        for item in self.db.iter() {
            let (key, value) = item?;
            backup_db.insert(key, value)?;
        }
        backup_db.flush()?;

        info!("Hypergraph backed up to {}", backup_path);
        Ok(backup_path)
    }
}
