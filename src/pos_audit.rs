// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

/// Severity of a POS audit finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PosSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

/// A single POS retail audit finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosFinding {
    pub id: Uuid,
    pub terminal_id: String,
    pub category: String,
    pub description: String,
    pub severity: PosSeverity,
    pub pci_relevant: bool,
    pub detected_at: DateTime<Utc>,
    pub evidence_hash: String,
}

/// POS retail audit vertical — terminal compliance and skimmer detection.
pub struct PosAudit {
    terminals: HashMap<String, TerminalProfile>,
    findings: Vec<PosFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalProfile {
    pub terminal_id: String,
    pub merchant_id: String,
    pub firmware_version: String,
    pub last_transaction: Option<DateTime<Utc>>,
    pub emv_enabled: bool,
    pub pci_dss_version: String,
}

impl PosAudit {
    pub fn new() -> Self {
        PosAudit {
            terminals: HashMap::new(),
            findings: Vec::new(),
        }
    }

    pub fn register_terminal(&mut self, profile: TerminalProfile) {
        self.terminals
            .insert(profile.terminal_id.clone(), profile);
    }

    pub fn audit_terminal(&mut self, terminal_id: &str) -> Vec<Uuid> {
        let Some(profile) = self.terminals.get(terminal_id).cloned() else {
            return Vec::new();
        };
        let mut new_ids = Vec::new();

        if !profile.emv_enabled {
            let id = self.record_finding(
                terminal_id,
                "emv_disabled",
                "EMV chip processing disabled — magstripe fallback active",
                PosSeverity::High,
                true,
            );
            new_ids.push(id);
        }

        if profile.pci_dss_version.starts_with("3.") {
            let id = self.record_finding(
                terminal_id,
                "pci_outdated",
                "PCI-DSS version below 4.0 requirement",
                PosSeverity::Medium,
                true,
            );
            new_ids.push(id);
        }

        if profile.firmware_version.contains("debug") {
            let id = self.record_finding(
                terminal_id,
                "debug_firmware",
                "Debug firmware build detected on production terminal",
                PosSeverity::Critical,
                true,
            );
            new_ids.push(id);
        }

        if let Some(last_tx) = profile.last_transaction {
            let stale_hours = (Utc::now() - last_tx).num_hours();
            if stale_hours > 72 {
                let id = self.record_finding(
                    terminal_id,
                    "stale_terminal",
                    &format!("No transactions in {} hours — possible offline skimmer", stale_hours),
                    PosSeverity::Low,
                    false,
                );
                new_ids.push(id);
            }
        }

        new_ids
    }

    pub fn audit_all(&mut self) -> usize {
        let ids: Vec<String> = self.terminals.keys().cloned().collect();
        let mut total = 0usize;
        for id in ids {
            total += self.audit_terminal(&id).len();
        }
        total
    }

    pub fn check_card_reader_integrity(&mut self, terminal_id: &str, reader_hash: &str) -> bool {
        let expected_prefix = "a3f2";
        if !reader_hash.starts_with(expected_prefix) {
            self.record_finding(
                terminal_id,
                "reader_tamper",
                "Card reader firmware hash mismatch — possible overlay skimmer",
                PosSeverity::Critical,
                true,
            );
            return false;
        }
        true
    }

    fn record_finding(
        &mut self,
        terminal_id: &str,
        category: &str,
        description: &str,
        severity: PosSeverity,
        pci_relevant: bool,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let evidence = format!("{}|{}|{}", terminal_id, category, description);
        let hash = Sha256::digest(evidence.as_bytes());
        let finding = PosFinding {
            id,
            terminal_id: terminal_id.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            severity,
            pci_relevant,
            detected_at: Utc::now(),
            evidence_hash: format!("{:x}", hash),
        };
        self.findings.push(finding);
        id
    }

    pub fn findings(&self) -> &[PosFinding] {
        &self.findings
    }

    pub fn findings_for_terminal(&self, terminal_id: &str) -> Vec<&PosFinding> {
        self.findings
            .iter()
            .filter(|f| f.terminal_id == terminal_id)
            .collect()
    }

    pub fn pci_report(&self) -> serde_json::Value {
        let pci: Vec<_> = self.findings.iter().filter(|f| f.pci_relevant).collect();
        serde_json::json!({
            "terminal_count": self.terminals.len(),
            "total_findings": self.findings.len(),
            "pci_findings": pci.len(),
            "critical": self.findings.iter().filter(|f| f.severity == PosSeverity::Critical).count(),
            "high": self.findings.iter().filter(|f| f.severity == PosSeverity::High).count(),
        })
    }
}

impl Default for PosAudit {
    fn default() -> Self {
        Self::new()
    }
}
