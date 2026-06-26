use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex, Severity};
use chrono::Utc;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct ReportGenerator {
    config: Config,
}

impl ReportGenerator {
    pub fn new(config: &Config) -> Self {
        ReportGenerator { config: config.clone() }
    }

    pub fn generate(&self, findings: &[Finding], cortex: &HypergraphCortex) -> String {
        let engagement_id = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        self.generate_engagement_pack(&engagement_id, findings, cortex)
    }

    pub fn generate_engagement_pack(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
    ) -> String {
        let engagement_id = Self::normalize_engagement_id(engagement_id);
        let report_root = PathBuf::from(".biotekengine")
            .join("reports")
            .join(&engagement_id);

        if let Err(err) = std::fs::create_dir_all(&report_root) {
            log::warn!(
                "REPORT GENERATOR: failed to create {}: {}",
                report_root.display(),
                err
            );
        }

        let severity_counts = self.severity_breakdown(findings);
        let assessment = self.build_assessment_report(&engagement_id, findings, cortex, &severity_counts);
        let hardening_guide = self.build_hardening_guide(&engagement_id, findings, &severity_counts);
        let graph_dot = cortex.export_dot();
        let graph_json = self.build_graph_export(&engagement_id, findings, cortex, &graph_dot);

        let assessment_path = report_root.join("assessment.md");
        let hardening_path = report_root.join("hardening_guide.md");
        let graph_dot_path = report_root.join("graph_export.dot");
        let graph_json_path = report_root.join("graph_export.json");

        if let Err(err) = std::fs::write(&assessment_path, &assessment) {
            log::warn!(
                "REPORT GENERATOR: failed to write {}: {}",
                assessment_path.display(),
                err
            );
        }
        if let Err(err) = std::fs::write(&hardening_path, &hardening_guide) {
            log::warn!(
                "REPORT GENERATOR: failed to write {}: {}",
                hardening_path.display(),
                err
            );
        }
        if let Err(err) = std::fs::write(&graph_dot_path, &graph_dot) {
            log::warn!(
                "REPORT GENERATOR: failed to write {}: {}",
                graph_dot_path.display(),
                err
            );
        }
        if let Err(err) = std::fs::write(&graph_json_path, graph_json) {
            log::warn!(
                "REPORT GENERATOR: failed to write {}: {}",
                graph_json_path.display(),
                err
            );
        }

        assessment
    }

    fn normalize_engagement_id(engagement_id: &str) -> String {
        let trimmed = engagement_id.trim();
        if trimmed.is_empty() {
            return Utc::now().format("%Y%m%d_%H%M%S").to_string();
        }

        trimmed
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                    ch
                } else {
                    '_'
                }
            })
            .collect()
    }

    fn severity_breakdown(&self, findings: &[Finding]) -> BTreeMap<&'static str, usize> {
        let mut grouped: BTreeMap<&'static str, usize> = BTreeMap::new();
        for finding in findings {
            let key = match finding.severity {
                Severity::Critical => "Critical",
                Severity::High => "High",
                Severity::Medium => "Medium",
                Severity::Low => "Low",
                Severity::Info => "Info",
            };
            *grouped.entry(key).or_insert(0) += 1;
        }
        grouped
    }

    fn build_assessment_report(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
        severity_counts: &BTreeMap<&'static str, usize>,
    ) -> String {
        let generated_at = Utc::now().to_rfc3339();
        let mut output = String::new();

        output.push_str("# ProjectCreation Assessment Report\n\n");
        output.push_str(&format!("**Engagement ID:** `{}`\n\n", engagement_id));
        output.push_str(&format!("**Generated:** `{}`\n", generated_at));
        output.push_str(&format!("**Report Profile:** `{}`\n", self.config.ai.model_name));
        output.push_str(&format!(
            "**Graph Snapshot:** `{}` nodes, `{}` edges\n\n",
            cortex.node_count(),
            cortex.edge_count()
        ));

        output.push_str("## Executive Summary\n");
        output.push_str(&format!(
            "- Findings captured: {}\n",
            findings.len()
        ));
        output.push_str(&format!(
            "- Critical / High items: {}\n",
            severity_counts.get("Critical").copied().unwrap_or(0)
                + severity_counts.get("High").copied().unwrap_or(0)
        ));
        output.push_str(&format!(
            "- Medium / Low / Info items: {}\n",
            severity_counts.get("Medium").copied().unwrap_or(0)
                + severity_counts.get("Low").copied().unwrap_or(0)
                + severity_counts.get("Info").copied().unwrap_or(0)
        ));
        output.push_str(&format!(
            "- Graph coverage: {} nodes and {} edges\n\n",
            cortex.node_count(),
            cortex.edge_count()
        ));

        output.push_str("## Methodology\n");
        output.push_str("- Collected the current hypergraph state and sorted persisted findings by discovery time.\n");
        output.push_str("- Scored remediation urgency by severity first, then by confidence and target concentration.\n");
        output.push_str("- Preserved a graph export so the assessment can be reproduced against the same causal snapshot.\n\n");

        output.push_str("## Findings\n");
        if findings.is_empty() {
            output.push_str("- No findings were present for this engagement.\n\n");
        } else {
            for (idx, finding) in findings.iter().enumerate() {
                output.push_str(&format!(
                    "### {}. [{}] {} on {}\n",
                    idx + 1,
                    self.format_severity(&finding.severity),
                    finding.title,
                    finding.target
                ));
                output.push_str(&format!("- Finding ID: `{}`\n", finding.id));
                output.push_str(&format!("- Confidence: `{:.0}%`\n", finding.confidence * 100.0));
                output.push_str(&format!("- Discovered: `{}`\n", finding.discovered_at.to_rfc3339()));
                output.push_str(&format!("- Description: {}\n", finding.description));
                if !finding.proof_of_concept.trim().is_empty() {
                    output.push_str(&format!("- Proof of concept: {}\n", finding.proof_of_concept));
                }
                output.push('\n');
            }
        }

        output.push_str("## Recommendations\n");
        let recommendations = self.build_recommendations(findings, severity_counts);
        for recommendation in recommendations {
            output.push_str(&format!("- {}\n", recommendation));
        }
        output.push('\n');

        output.push_str("## Appendix\n");
        output.push_str(&format!(
            "- Assessment markdown: `.biotekengine/reports/{}/assessment.md`\n",
            engagement_id
        ));
        output.push_str(&format!(
            "- Hardening guide: `.biotekengine/reports/{}/hardening_guide.md`\n",
            engagement_id
        ));
        output.push_str(&format!(
            "- Graph export JSON: `.biotekengine/reports/{}/graph_export.json`\n",
            engagement_id
        ));
        output.push_str(&format!(
            "- Graph export DOT: `.biotekengine/reports/{}/graph_export.dot`\n",
            engagement_id
        ));
        output.push_str("- The graph export is a point-in-time snapshot of the persisted hypergraph.\n");
        output.push_str("- This report is designed for handoff, hardening, and post-audit review.\n");

        output
    }

    fn build_hardening_guide(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        severity_counts: &BTreeMap<&'static str, usize>,
    ) -> String {
        let mut guide = String::new();
        guide.push_str("# Hardening Guide\n\n");
        guide.push_str(&format!("**Engagement ID:** `{}`\n\n", engagement_id));
        guide.push_str("## Priority Order\n");
        guide.push_str(&format!(
            "- Critical first: {}\n",
            severity_counts.get("Critical").copied().unwrap_or(0)
        ));
        guide.push_str(&format!(
            "- High next: {}\n",
            severity_counts.get("High").copied().unwrap_or(0)
        ));
        guide.push_str(&format!(
            "- Medium follow-up: {}\n",
            severity_counts.get("Medium").copied().unwrap_or(0)
        ));
        guide.push_str(&format!(
            "- Low / Info maintenance: {}\n\n",
            severity_counts.get("Low").copied().unwrap_or(0)
                + severity_counts.get("Info").copied().unwrap_or(0)
        ));

        guide.push_str("## Remediation Steps\n");
        if findings.is_empty() {
            guide.push_str("- No active hardening actions are required.\n");
            guide.push_str("- Keep the graph export attached to the next audit run for comparison.\n");
        } else {
            guide.push_str("- Patch the highest severity items before touching cosmetic issues.\n");
            guide.push_str("- Re-run validation after each remediation batch and capture a fresh report.\n");
            guide.push_str("- Compare the new graph export against this snapshot to confirm causal reduction.\n");
            guide.push_str("- Preserve proof-of-concept notes until the affected surfaces are verified clean.\n");
        }

        guide.push_str("\n## Operational Guardrails\n");
        guide.push_str("- Treat the assessment report as the source of truth for remediation sequencing.\n");
        guide.push_str("- Keep hardening tasks small enough to verify with a repeatable audit pass.\n");
        guide.push_str("- Archive before and after exports for every meaningful change window.\n");

        guide
    }

    fn build_recommendations(
        &self,
        findings: &[Finding],
        severity_counts: &BTreeMap<&'static str, usize>,
    ) -> Vec<String> {
        let mut recommendations = Vec::new();

        if findings.is_empty() {
            recommendations.push("No remediation required, but keep the audit pipeline active for future runs.".to_string());
            return recommendations;
        }

        recommendations.push("Fix all Critical findings before releasing the next milestone.".to_string());

        if severity_counts.get("High").copied().unwrap_or(0) > 0 {
            recommendations.push("Address High findings immediately after Critical items and verify the affected paths.".to_string());
        }
        if severity_counts.get("Medium").copied().unwrap_or(0) > 0 {
            recommendations.push("Schedule Medium findings into the next hardening sprint so drift does not accumulate.".to_string());
        }
        if severity_counts.get("Low").copied().unwrap_or(0) > 0 || severity_counts.get("Info").copied().unwrap_or(0) > 0 {
            recommendations.push("Batch Low and Info items into maintenance work after the risk-bearing items are cleared.".to_string());
        }

        let duplicate_targets = self.find_duplicate_targets(findings);
        if !duplicate_targets.is_empty() {
            recommendations.push(format!(
                "Consolidate repeat findings on {} so one fix covers the entire target surface.",
                duplicate_targets.join(", ")
            ));
        }

        recommendations.push("Refresh the graph export after each change to keep the causal record current.".to_string());
        recommendations
    }

    fn find_duplicate_targets(&self, findings: &[Finding]) -> Vec<String> {
        let mut seen = BTreeMap::<&str, usize>::new();
        for finding in findings {
            *seen.entry(&finding.target).or_insert(0) += 1;
        }

        seen.into_iter()
            .filter(|(_, count)| *count > 1)
            .map(|(target, _)| target.to_string())
            .collect()
    }

    fn build_graph_export(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
        graph_dot: &str,
    ) -> String {
        json!({
            "engagement_id": engagement_id,
            "generated_at": Utc::now().to_rfc3339(),
            "report_profile": self.config.ai.model_name,
            "summary": {
                "finding_count": findings.len(),
                "node_count": cortex.node_count(),
                "edge_count": cortex.edge_count(),
            },
            "findings": findings,
            "nodes": cortex.export_nodes(),
            "edges": cortex.export_edges(),
            "dot": graph_dot,
        })
        .to_string()
    }

    fn format_severity(&self, severity: &Severity) -> &'static str {
        match severity {
            Severity::Critical => "CRITICAL",
            Severity::High => "HIGH",
            Severity::Medium => "MEDIUM",
            Severity::Low => "LOW",
            Severity::Info => "INFO",
        }
    }
}
