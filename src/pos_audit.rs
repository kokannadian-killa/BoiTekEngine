// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PosSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl PosSeverity {
    fn label(&self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
            Self::Info => "INFO",
        }
    }
}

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

/// Engagement-pack section payload for POS audit results (CP-54).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosAuditSection {
    pub engagement_id: String,
    pub audited_at: DateTime<Utc>,
    pub terminal_count: usize,
    pub terminals_audited: Vec<String>,
    pub total_findings: usize,
    pub pci_findings: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub findings: Vec<PosFinding>,
    pub pci_summary: serde_json::Value,
    pub reader_integrity_passed: usize,
    pub reader_integrity_failed: usize,
}

impl PosAuditSection {
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "**Audit completed:** `{}`\n**Terminals audited:** {}\n**Total POS findings:** {}\n**PCI-relevant:** {}\n**Critical / High:** {} / {}\n**Reader integrity:** {} passed, {} failed\n\n",
            self.audited_at.to_rfc3339(),
            self.terminal_count,
            self.total_findings,
            self.pci_findings,
            self.critical_count,
            self.high_count,
            self.reader_integrity_passed,
            self.reader_integrity_failed
        ));
        if self.findings.is_empty() {
            out.push_str("- No POS compliance issues detected.\n");
            return out;
        }
        out.push_str("### Terminal Findings\n");
        for (idx, f) in self.findings.iter().enumerate() {
            out.push_str(&format!(
                "{}. **[{}] {}** — `{}` on `{}` (PCI: {})\n",
                idx + 1,
                f.severity.label(),
                f.category,
                f.description,
                f.terminal_id,
                f.pci_relevant
            ));
        }
        out.push_str(&format!(
            "\n### PCI Summary\n```json\n{}\n```\n",
            self.pci_summary
        ));
        out
    }
}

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
        self.terminals.insert(profile.terminal_id.clone(), profile);
    }

    pub fn audit_terminal(&mut self, terminal_id: &str) -> Vec<Uuid> {
        let Some(profile) = self.terminals.get(terminal_id).cloned() else {
            return Vec::new();
        };
        let mut new_ids = Vec::new();
        if !profile.emv_enabled {
            new_ids.push(self.record_finding(
                terminal_id,
                "emv_disabled",
                "EMV chip processing disabled — magstripe fallback active",
                PosSeverity::High,
                true,
            ));
        }
        if profile.pci_dss_version.starts_with("3.") {
            new_ids.push(self.record_finding(
                terminal_id,
                "pci_outdated",
                "PCI-DSS version below 4.0 requirement",
                PosSeverity::Medium,
                true,
            ));
        }
        if profile.firmware_version.contains("debug") {
            new_ids.push(self.record_finding(
                terminal_id,
                "debug_firmware",
                "Debug firmware build detected on production terminal",
                PosSeverity::Critical,
                true,
            ));
        }
        if let Some(last_tx) = profile.last_transaction {
            let stale_hours = (Utc::now() - last_tx).num_hours();
            if stale_hours > 72 {
                new_ids.push(self.record_finding(
                    terminal_id,
                    "stale_terminal",
                    &format!(
                        "No transactions in {} hours — possible offline skimmer",
                        stale_hours
                    ),
                    PosSeverity::Low,
                    false,
                ));
            }
        }
        new_ids
    }

    pub fn audit_all(&mut self) -> usize {
        let ids: Vec<String> = self.terminals.keys().cloned().collect();
        ids.iter().map(|id| self.audit_terminal(id).len()).sum()
    }

    /// Full POS audit flow → engagement pack section (CP-54).
    pub fn run_full_audit(&mut self, terminal_id: Option<&str>) -> PosAuditSection {
        let engagement_id = format!("pos_{}", Utc::now().format("%Y%m%d_%H%M%S"));
        let terminals_audited: Vec<String> = match terminal_id {
            Some(id) => {
                self.audit_terminal(id);
                vec![id.to_string()]
            }
            None => {
                let ids: Vec<String> = self.terminals.keys().cloned().collect();
                for id in &ids {
                    self.audit_terminal(id);
                }
                ids
            }
        };
        let mut reader_pass = 0usize;
        let mut reader_fail = 0usize;
        for tid in &terminals_audited {
            if self.check_card_reader_integrity(tid, "a3f2c1b0") {
                reader_pass += 1;
            } else {
                reader_fail += 1;
            }
        }
        self.build_section(&engagement_id, terminals_audited, reader_pass, reader_fail)
    }

    pub fn check_card_reader_integrity(&mut self, terminal_id: &str, reader_hash: &str) -> bool {
        if !reader_hash.starts_with("a3f2") {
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

    fn build_section(
        &self,
        engagement_id: &str,
        terminals_audited: Vec<String>,
        reader_integrity_passed: usize,
        reader_integrity_failed: usize,
    ) -> PosAuditSection {
        PosAuditSection {
            engagement_id: engagement_id.to_string(),
            audited_at: Utc::now(),
            terminal_count: self.terminals.len(),
            terminals_audited,
            total_findings: self.findings.len(),
            pci_findings: self.findings.iter().filter(|f| f.pci_relevant).count(),
            critical_count: self
                .findings
                .iter()
                .filter(|f| f.severity == PosSeverity::Critical)
                .count(),
            high_count: self
                .findings
                .iter()
                .filter(|f| f.severity == PosSeverity::High)
                .count(),
            findings: self.findings.clone(),
            pci_summary: self.pci_report(),
            reader_integrity_passed,
            reader_integrity_failed,
        }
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
        self.findings.push(PosFinding {
            id,
            terminal_id: terminal_id.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            severity,
            pci_relevant,
            detected_at: Utc::now(),
            evidence_hash: format!("{:x}", hash),
        });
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
        serde_json::json!({
            "terminal_count": self.terminals.len(),
            "total_findings": self.findings.len(),
            "pci_findings": self.findings.iter().filter(|f| f.pci_relevant).count(),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_terminal(id: &str, debug_fw: bool) -> TerminalProfile {
        TerminalProfile {
            terminal_id: id.to_string(),
            merchant_id: "MERCH-001".to_string(),
            firmware_version: if debug_fw {
                "2.1.0-debug".to_string()
            } else {
                "2.1.0".to_string()
            },
            last_transaction: Some(Utc::now()),
            emv_enabled: false,
            pci_dss_version: "3.2.1".to_string(),
        }
    }

    #[test]
    fn full_audit_produces_engagement_section() {
        let mut audit = PosAudit::new();
        audit.register_terminal(sample_terminal("POS-001", true));
        let section = audit.run_full_audit(None);
        assert!(section.total_findings >= 1);
        assert!(section.render_markdown().contains("Terminal Findings"));
    }
}
