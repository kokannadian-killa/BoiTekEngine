// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub const COLLAPSE_THRESHOLD: f64 = 0.7;

/// A hypothesis held in quantum superposition until confidence collapses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    pub id: Uuid,
    pub label: String,
    pub confidence: f64,
    pub evidence: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub collapsed: bool,
}

/// Stores sub-threshold hypotheses; collapses those reaching 0.7+ confidence.
#[derive(Debug, Default)]
pub struct SuperpositionStore {
    hypotheses: HashMap<Uuid, Hypothesis>,
    collapsed: Vec<Hypothesis>,
}

impl SuperpositionStore {
    pub fn new() -> Self {
        SuperpositionStore {
            hypotheses: HashMap::new(),
            collapsed: Vec::new(),
        }
    }

    pub fn hold(&mut self, label: impl Into<String>, confidence: f64) -> Option<Uuid> {
        if confidence >= COLLAPSE_THRESHOLD {
            return None;
        }
        let id = Uuid::new_v4();
        let h = Hypothesis {
            id,
            label: label.into(),
            confidence,
            evidence: Vec::new(),
            created_at: Utc::now(),
            collapsed: false,
        };
        self.hypotheses.insert(id, h);
        Some(id)
    }

    pub fn add_evidence(&mut self, id: Uuid, evidence: impl Into<String>, boost: f64) -> bool {
        let Some(h) = self.hypotheses.get_mut(&id) else {
            return false;
        };
        h.evidence.push(evidence.into());
        h.confidence = (h.confidence + boost).clamp(0.0, 1.0);
        if h.confidence >= COLLAPSE_THRESHOLD {
            let mut collapsed = h.clone();
            collapsed.collapsed = true;
            self.collapsed.push(collapsed);
            self.hypotheses.remove(&id);
            return true;
        }
        false
    }

    pub fn observe(&mut self, id: Uuid) -> Option<Hypothesis> {
        self.hypotheses.remove(&id)
    }

    pub fn pending(&self) -> Vec<&Hypothesis> {
        self.hypotheses.values().collect()
    }

    pub fn collapsed(&self) -> &[Hypothesis] {
        &self.collapsed
    }

    pub fn pending_count(&self) -> usize {
        self.hypotheses.len()
    }

    pub fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "threshold": COLLAPSE_THRESHOLD,
            "pending": self.pending().iter().map(|h| serde_json::json!({
                "id": h.id,
                "label": h.label,
                "confidence": h.confidence,
                "evidence_count": h.evidence.len(),
            })).collect::<Vec<_>>(),
            "collapsed_count": self.collapsed.len(),
        })
    }
}
