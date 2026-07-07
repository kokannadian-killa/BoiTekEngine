// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::hypergraph_cortex::{CortexNode, Finding, HypergraphCortex};
use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use anyhow::Result;
use chrono::Datelike;
use log::{debug, info};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// The Pattern Recognizer finds hidden connections across domains.
/// It sees that a vulnerability in Apache is like a trend in Bitcoin —
/// both follow S-curves, both have inflection points, both can be predicted.
/// This is analogical reasoning at scale.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub pattern_type: PatternType,
    pub source_domain: String,
    pub target_domain: String,
    pub description: String,
    pub confidence: f64,
    pub frequency: usize,
    pub examples: Vec<String>,
    pub temporal_signature: Vec<f64>,
    pub spatial_signature: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PatternType {
    TemporalCycle,    // Repeats over time (seasonal, weekly, etc.)
    CausalChain,      // A -> B -> C causality
    AnalogicalMatch,  // Similar structure across domains
    EmergentBehavior, // Complex system behavior
    PhaseTransition,  // Sudden state change
    FeedbackLoop,     // Self-reinforcing cycle
    FractalStructure, // Self-similar at different scales
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossDomainInsight {
    pub source_pattern: String,
    pub target_domain: String,
    pub insight: String,
    pub confidence: f64,
    pub action_items: Vec<String>,
}

pub struct PatternRecognizer {
    patterns: Vec<Pattern>,
    domain_mappings: HashMap<String, Vec<String>>,
}

impl PatternRecognizer {
    pub fn new() -> Self {
        let mut mappings = HashMap::new();
        mappings.insert(
            "security".to_string(),
            vec![
                "market".to_string(),
                "social".to_string(),
                "biology".to_string(),
                "physics".to_string(),
            ],
        );
        mappings.insert(
            "market".to_string(),
            vec![
                "security".to_string(),
                "social".to_string(),
                "ecology".to_string(),
            ],
        );
        mappings.insert(
            "social".to_string(),
            vec![
                "security".to_string(),
                "market".to_string(),
                "epidemiology".to_string(),
            ],
        );

        PatternRecognizer {
            patterns: Vec::new(),
            domain_mappings: mappings,
        }
    }

    /// Extract patterns from the hypergraph
    pub fn extract_from_hypergraph(&mut self, cortex: &HypergraphCortex) -> Vec<Pattern> {
        let mut new_patterns = Vec::new();

        // Find temporal cycles in findings
        let cycle = self.detect_temporal_cycles(cortex);
        if let Some(p) = cycle {
            new_patterns.push(p);
        }

        // Find causal chains
        let chains = self.detect_causal_chains(cortex);
        new_patterns.extend(chains);

        // Find emergent behaviors
        let emergent = self.detect_emergent_behaviors(cortex);
        new_patterns.extend(emergent);

        self.patterns.extend(new_patterns.clone());
        info!(
            "PATTERN: Extracted {} new patterns from hypergraph",
            new_patterns.len()
        );
        new_patterns
    }

    /// Find cross-domain analogies
    pub fn find_cross_domain_analogies(
        &self,
        source_domain: &str,
        target_domain: &str,
    ) -> Vec<CrossDomainInsight> {
        let mut insights = Vec::new();

        let source_patterns: Vec<_> = self
            .patterns
            .iter()
            .filter(|p| p.source_domain == source_domain)
            .collect();

        for pattern in source_patterns {
            // Map temporal signature to target domain
            let mapped_insight = self.map_pattern_to_domain(pattern, target_domain);
            insights.push(CrossDomainInsight {
                source_pattern: pattern.id.clone(),
                target_domain: target_domain.to_string(),
                insight: mapped_insight,
                confidence: pattern.confidence * 0.8,
                action_items: vec![
                    format!("Monitor {} for similar pattern emergence", target_domain),
                    format!(
                        "Apply {} mitigation strategy to {}",
                        source_domain, target_domain
                    ),
                ],
            });
        }

        insights
    }

    /// Detect fractal patterns — self-similar structures at different scales
    pub fn detect_fractals(&self, data: &[f64]) -> Option<Pattern> {
        if data.len() < 8 {
            return None;
        }

        // Check for self-similarity at different scales
        let scale1: Vec<f64> = data.iter().step_by(2).cloned().collect();
        let scale2: Vec<f64> = data.iter().step_by(4).cloned().collect();

        let correlation = Self::pearson_correlation(&scale1[..scale2.len()], &scale2);

        if correlation > 0.7 {
            Some(Pattern {
                id: format!("fractal-{}", Uuid::new_v4()),
                pattern_type: PatternType::FractalStructure,
                source_domain: "unknown".to_string(),
                target_domain: "unknown".to_string(),
                description: format!(
                    "Fractal structure detected (correlation: {:.2})",
                    correlation
                ),
                confidence: correlation,
                frequency: 1,
                examples: vec!["self_similar_at_multiple_scales".to_string()],
                temporal_signature: data.to_vec(),
                spatial_signature: vec![],
            })
        } else {
            None
        }
    }

    /// Detect phase transitions — sudden state changes
    pub fn detect_phase_transitions(&self, data: &[(f64, f64)]) -> Vec<Pattern> {
        let mut transitions = Vec::new();

        for window in data.windows(5) {
            let before: f64 = window[..2].iter().map(|(_, v)| v).sum::<f64>() / 2.0;
            let after: f64 = window[3..].iter().map(|(_, v)| v).sum::<f64>() / 2.0;
            let change = (after - before).abs();

            if change > 2.0 * Self::std_dev(&window.iter().map(|(_, v)| *v).collect::<Vec<_>>()) {
                transitions.push(Pattern {
                    id: format!("phase-{}", Uuid::new_v4()),
                    pattern_type: PatternType::PhaseTransition,
                    source_domain: "unknown".to_string(),
                    target_domain: "unknown".to_string(),
                    description: format!(
                        "Phase transition detected: {:.2} -> {:.2}",
                        before, after
                    ),
                    confidence: 0.85,
                    frequency: 1,
                    examples: vec![format!("t={:.0}", window[2].0)],
                    temporal_signature: vec![before, after],
                    spatial_signature: vec![],
                });
            }
        }

        transitions
    }

    fn detect_temporal_cycles(&self, cortex: &HypergraphCortex) -> Option<Pattern> {
        let findings = cortex.get_all_findings();
        if findings.len() < 10 {
            return None;
        }

        // Group findings by day of week
        let mut day_counts = [0; 7];
        for f in &findings {
            let weekday = f.discovered_at.weekday().num_days_from_monday() as usize;
            day_counts[weekday] += 1;
        }

        let max_day = day_counts
            .iter()
            .enumerate()
            .max_by_key(|(_, c)| *c)
            .map(|(i, _)| i)
            .unwrap_or(0);
        let max_count = day_counts[max_day];
        let total: usize = day_counts.iter().sum();

        if max_count > total / 3 {
            Some(Pattern {
                id: format!("cycle-{}", Uuid::new_v4()),
                pattern_type: PatternType::TemporalCycle,
                source_domain: "security".to_string(),
                target_domain: "security".to_string(),
                description: format!("Weekly cycle detected: peak activity on day {}", max_day),
                confidence: max_count as f64 / total as f64,
                frequency: max_count,
                examples: vec!["weekly_release_pattern".to_string()],
                temporal_signature: day_counts.iter().map(|&c| c as f64).collect(),
                spatial_signature: vec![],
            })
        } else {
            None
        }
    }

    fn detect_causal_chains(&self, cortex: &HypergraphCortex) -> Vec<Pattern> {
        let mut chains = Vec::new();
        let findings = cortex.get_all_findings();

        // Find chains: Recon -> Exploit -> Persistence
        let recon = findings
            .iter()
            .filter(|f| f.title.contains("recon") || f.title.contains("scan"))
            .count();
        let exploit = findings
            .iter()
            .filter(|f| f.title.contains("exploit") || f.title.contains("RCE"))
            .count();
        let persist = findings
            .iter()
            .filter(|f| f.title.contains("persist") || f.title.contains("backdoor"))
            .count();

        if recon > 0 && exploit > 0 {
            chains.push(Pattern {
                id: format!("chain-{}", Uuid::new_v4()),
                pattern_type: PatternType::CausalChain,
                source_domain: "security".to_string(),
                target_domain: "security".to_string(),
                description: format!(
                    "Kill chain detected: Recon({}) -> Exploit({}) -> Persist({})",
                    recon, exploit, persist
                ),
                confidence: 0.8,
                frequency: recon.min(exploit),
                examples: vec!["apt_lifecycle".to_string()],
                temporal_signature: vec![recon as f64, exploit as f64, persist as f64],
                spatial_signature: vec![],
            });
        }

        chains
    }

    fn detect_emergent_behaviors(&self, cortex: &HypergraphCortex) -> Vec<Pattern> {
        let mut emergent = Vec::new();
        let findings = cortex.get_all_findings();

        // Check for clustering — many findings around same target
        let mut target_counts: HashMap<String, usize> = HashMap::new();
        for f in &findings {
            *target_counts.entry(f.target.clone()).or_insert(0) += 1;
        }

        for (target, count) in target_counts {
            if count > 5 {
                emergent.push(Pattern {
                    id: format!("emergent-{}", Uuid::new_v4()),
                    pattern_type: PatternType::EmergentBehavior,
                    source_domain: "security".to_string(),
                    target_domain: "security".to_string(),
                    description: format!(
                        "Emergent behavior: {} findings clustered on {}",
                        count, target
                    ),
                    confidence: (count as f64 / 10.0).min(0.95),
                    frequency: count,
                    examples: vec![target.clone()],
                    temporal_signature: vec![count as f64],
                    spatial_signature: vec![target],
                });
            }
        }

        emergent
    }

    fn map_pattern_to_domain(&self, pattern: &Pattern, target_domain: &str) -> String {
        match pattern.pattern_type {
            PatternType::TemporalCycle => format!(
                "The {} cycle in {} suggests {} will exhibit similar periodic behavior in {}",
                pattern.source_domain, pattern.description, target_domain, target_domain
            ),
            PatternType::CausalChain => format!(
                "The causal chain {} in {} maps to {} as: initial_condition -> escalation -> outcome",
                pattern.description, pattern.source_domain, target_domain
            ),
            PatternType::PhaseTransition => format!(
                "The phase transition in {} indicates {} may undergo sudden state changes under similar stress",
                pattern.source_domain, target_domain
            ),
            _ => format!(
                "Pattern {} from {} is analogous to {} behavior",
                pattern.id, pattern.source_domain, target_domain
            ),
        }
    }

    fn pearson_correlation(a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() || a.len() < 2 {
            return 0.0;
        }
        let n = a.len() as f64;
        let sum_a: f64 = a.iter().sum();
        let sum_b: f64 = b.iter().sum();
        let sum_a_sq: f64 = a.iter().map(|x| x * x).sum();
        let sum_b_sq: f64 = b.iter().map(|x| x * x).sum();
        let sum_ab: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();

        let numerator = n * sum_ab - sum_a * sum_b;
        let denominator = ((n * sum_a_sq - sum_a * sum_a) * (n * sum_b_sq - sum_b * sum_b)).sqrt();

        if denominator == 0.0 {
            0.0
        } else {
            numerator / denominator
        }
    }

    fn std_dev(data: &[f64]) -> f64 {
        if data.len() < 2 {
            return 0.0;
        }
        let mean = data.iter().sum::<f64>() / data.len() as f64;
        let variance = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / data.len() as f64;
        variance.sqrt()
    }

    pub fn get_patterns(&self) -> &[Pattern] {
        &self.patterns
    }

    pub fn get_patterns_by_type(&self, ptype: PatternType) -> Vec<&Pattern> {
        self.patterns
            .iter()
            .filter(|p| std::mem::discriminant(&p.pattern_type) == std::mem::discriminant(&ptype))
            .collect()
    }
}
