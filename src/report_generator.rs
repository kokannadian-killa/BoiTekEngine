use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex, Severity};
use crate::pos_audit::PosAuditSection;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// BIOTEKENGINE service tier (T1+). Aligns with business plan pricing bands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ServiceTier {
    T1,
    T2,
    T3,
    T4,
}

impl ServiceTier {
    pub fn from_label(label: &str) -> Self {
        match label.trim().to_ascii_lowercase().as_str() {
            "t2" | "tier2" | "professional" | "assessment" => Self::T2,
            "t3" | "tier3" | "enterprise" | "pentest" => Self::T3,
            "t4" | "tier4" | "guardian" | "retainer" | "continuous" => Self::T4,
            _ => Self::T1,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::T4 => "T4",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::T1 => "Essential Audit",
            Self::T2 => "Professional Assessment",
            Self::T3 => "Enterprise Penetration Test",
            Self::T4 => "Continuous Guardian",
        }
    }

    pub fn price_band(&self) -> &'static str {
        match self {
            Self::T1 => "$2,500 – $5,000",
            Self::T2 => "$8,000 – $15,000",
            Self::T3 => "$25,000 – $75,000",
            Self::T4 => "$5,000 – $15,000/month",
        }
    }

    pub fn turnaround(&self) -> &'static str {
        match self {
            Self::T1 => "5 business days",
            Self::T2 => "10 business days",
            Self::T3 => "3–4 weeks",
            Self::T4 => "Monthly cycle + on-call",
        }
    }

    pub fn includes_pos_section(&self) -> bool {
        matches!(self, Self::T2 | Self::T3 | Self::T4)
    }

    pub fn includes_hardening_guide(&self) -> bool {
        !matches!(self, Self::T1)
    }

    pub fn includes_predictive_threats(&self) -> bool {
        matches!(self, Self::T2 | Self::T3 | Self::T4)
    }

    pub fn includes_executive_briefing(&self) -> bool {
        matches!(self, Self::T3 | Self::T4)
    }

    pub fn includes_retainer_sla(&self) -> bool {
        matches!(self, Self::T4)
    }
}

impl Default for ServiceTier {
    fn default() -> Self {
        Self::T1
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierMetadata {
    pub tier: ServiceTier,
    pub display_name: String,
    pub price_band: String,
    pub turnaround: String,
    pub deliverables: Vec<String>,
}

/// Report-facing snapshot of probability mining outcomes (Integrator supplies JSON).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProbabilitySummary {
    pub engagement_id: Option<String>,
    pub mined_at: Option<String>,
    pub top_veins: Vec<ProbabilityVeinSummary>,
    pub planted_seeds: Vec<ProbabilitySeedSummary>,
    pub dominant_branch: Option<DominantBranchSummary>,
    /// Human-readable engagement / prospect timing hint from mining rig.
    pub prospect_timing_hint: Option<String>,
    pub tree_entropy: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProbabilityVeinSummary {
    pub id: String,
    pub vein_type: String,
    pub collapse_probability: f64,
    pub estimated_value: f64,
    pub evidence_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProbabilitySeedSummary {
    pub id: String,
    pub action: String,
    pub confidence: f64,
    pub target_time: String,
    pub detonated: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DominantBranchSummary {
    pub id: String,
    pub path: Vec<String>,
    pub cumulative_probability: f64,
    pub final_state: String,
}

impl ProbabilitySummary {
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    pub fn load_from_path(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
    }

    /// Integrator-facing snapshot path keyed by engagement id.
    pub fn engagement_snapshot_path(engagement_id: &str) -> PathBuf {
        PathBuf::from(".biotekengine/probability").join(format!("summary_{engagement_id}.json"))
    }

    /// Latest mining snapshot when no engagement-specific file exists.
    pub fn latest_snapshot_path() -> PathBuf {
        PathBuf::from(".biotekengine/probability/last_summary.json")
    }

    /// Resolve summary from explicit options or on-disk Integrator snapshots.
    pub fn resolve_for_engagement(
        engagement_id: &str,
        explicit: Option<&ProbabilitySummary>,
    ) -> Option<Self> {
        if let Some(summary) = explicit {
            return Some(summary.clone());
        }
        for path in [
            Self::engagement_snapshot_path(engagement_id),
            Self::latest_snapshot_path(),
        ] {
            if let Some(summary) = Self::load_from_path(&path) {
                return Some(summary);
            }
        }
        None
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngagementPackOptions {
    pub tier: ServiceTier,
    pub pos_section: Option<PosAuditSection>,
    pub export_pdf: bool,
    pub probability_summary: Option<ProbabilitySummary>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngagementPackResult {
    pub engagement_id: String,
    pub report_root: String,
    pub tier: ServiceTier,
    pub tier_metadata_path: String,
    pub assessment: String,
    pub assessment_path: String,
    pub hardening_guide_path: String,
    pub graph_json_path: String,
    pub graph_dot_path: String,
    pub pos_section_path: Option<String>,
    pub probability_outlook_path: Option<String>,
    pub probability_summary_path: Option<String>,
    /// Inline snapshot for `audit_report_ready` when Integrator/GUI skip disk reads.
    pub probability_summary: Option<ProbabilitySummary>,
    pub pdf_path: Option<String>,
    pub pack_manifest_path: String,
}

pub struct ReportGenerator {
    config: Config,
}

impl ReportGenerator {
    pub fn new(config: &Config) -> Self {
        ReportGenerator {
            config: config.clone(),
        }
    }

    pub fn generate(&self, findings: &[Finding], cortex: &HypergraphCortex) -> String {
        let engagement_id = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        self.generate_engagement_pack(&engagement_id, findings, cortex)
            .assessment
    }

    pub fn generate_engagement_pack(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
    ) -> EngagementPackResult {
        self.generate_engagement_pack_with_options(
            engagement_id,
            findings,
            cortex,
            &EngagementPackOptions::default(),
        )
    }

    pub fn generate_engagement_pack_with_options(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
        options: &EngagementPackOptions,
    ) -> EngagementPackResult {
        let engagement_id = Self::normalize_engagement_id(engagement_id);
        let probability_summary = ProbabilitySummary::resolve_for_engagement(
            &engagement_id,
            options.probability_summary.as_ref(),
        );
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

        let sorted_findings = self.sort_findings(findings);
        let severity_counts = self.severity_breakdown(&sorted_findings);
        let tier_metadata = self.build_tier_metadata(options.tier);
        let pos_markdown = options
            .pos_section
            .as_ref()
            .map(|section| section.render_markdown());

        let assessment = self.build_assessment_report(
            &engagement_id,
            &sorted_findings,
            cortex,
            &severity_counts,
            options.tier,
            pos_markdown.as_deref(),
            probability_summary.as_ref(),
        );
        let hardening_guide = if options.tier.includes_hardening_guide() {
            self.build_hardening_guide(
                &engagement_id,
                &sorted_findings,
                &severity_counts,
                options.tier,
            )
        } else {
            self.build_t1_remediation_summary(&engagement_id, &sorted_findings, &severity_counts)
        };
        let graph_dot = cortex.export_dot();
        let graph_json = self.build_graph_export(
            &engagement_id,
            &sorted_findings,
            cortex,
            &graph_dot,
            options,
            &tier_metadata,
        );
        let probability_outlook =
            self.build_probability_outlook_markdown(&engagement_id, probability_summary.as_ref());

        let assessment_path = report_root.join("assessment.md");
        let hardening_path = report_root.join("hardening_guide.md");
        let graph_dot_path = report_root.join("graph_export.dot");
        let graph_json_path = report_root.join("graph_export.json");
        let tier_metadata_path = report_root.join("tier_metadata.json");
        let pack_manifest_path = report_root.join("pack_manifest.json");
        let probability_outlook_path = report_root.join("probability_outlook.md");

        Self::write_artifact(&assessment_path, &assessment);
        Self::write_artifact(&hardening_path, &hardening_guide);
        Self::write_artifact(&graph_dot_path, &graph_dot);
        Self::write_artifact(&graph_json_path, &graph_json);
        Self::write_artifact(
            &tier_metadata_path,
            &serde_json::to_string_pretty(&tier_metadata).unwrap_or_default(),
        );
        Self::write_artifact(&probability_outlook_path, &probability_outlook);

        let pos_section_path = options.pos_section.as_ref().map(|section| {
            let path = report_root.join("pos_audit.md");
            Self::write_artifact(&path, &section.render_markdown());
            path.to_string_lossy().into_owned()
        });
        let probability_summary_path = probability_summary.as_ref().map(|summary| {
            let path = report_root.join("probability_summary.json");
            Self::write_artifact(
                &path,
                &serde_json::to_string_pretty(summary).unwrap_or_default(),
            );
            path.to_string_lossy().into_owned()
        });
        let pdf_path = if options.export_pdf {
            Self::try_pandoc_pdf(&assessment_path, &report_root)
        } else {
            None
        };

        let pack_manifest = json!({
            "engagement_id": engagement_id,
            "generated_at": Utc::now().to_rfc3339(),
            "tier": options.tier.label(),
            "tier_display_name": options.tier.display_name(),
            "artifacts": {
                "assessment": assessment_path.to_string_lossy(),
                "hardening_guide": hardening_path.to_string_lossy(),
                "graph_json": graph_json_path.to_string_lossy(),
                "graph_dot": graph_dot_path.to_string_lossy(),
                "tier_metadata": tier_metadata_path.to_string_lossy(),
                "pos_section": pos_section_path,
                "probability_outlook": probability_outlook_path.to_string_lossy(),
                "probability_summary": probability_summary_path,
                "pdf": pdf_path,
            },
            "export_hooks": {
                "pandoc": Self::pandoc_available(),
                "printpdf": "deferred — use pandoc hook or external PDF pipeline",
            },
        });
        Self::write_artifact(&pack_manifest_path, &pack_manifest.to_string());

        EngagementPackResult {
            engagement_id,
            report_root: report_root.to_string_lossy().into_owned(),
            tier: options.tier,
            tier_metadata_path: tier_metadata_path.to_string_lossy().into_owned(),
            assessment,
            assessment_path: assessment_path.to_string_lossy().into_owned(),
            hardening_guide_path: hardening_path.to_string_lossy().into_owned(),
            graph_json_path: graph_json_path.to_string_lossy().into_owned(),
            graph_dot_path: graph_dot_path.to_string_lossy().into_owned(),
            pos_section_path,
            probability_outlook_path: Some(probability_outlook_path.to_string_lossy().into_owned()),
            probability_summary_path,
            probability_summary,
            pdf_path,
            pack_manifest_path: pack_manifest_path.to_string_lossy().into_owned(),
        }
    }

    fn build_tier_metadata(&self, tier: ServiceTier) -> TierMetadata {
        let mut deliverables = vec![
            "Findings report (assessment.md)".to_string(),
            "Graph export (JSON + DOT)".to_string(),
        ];
        if tier.includes_hardening_guide() {
            deliverables.push("Hardening guide with per-finding actions".to_string());
        } else {
            deliverables.push("Basic remediation guidance".to_string());
        }
        if tier.includes_predictive_threats() {
            deliverables.push("Predictive threat analysis".to_string());
        }
        deliverables.push("Probability Outlook (veins, seeds, dominant branch)".to_string());
        if tier.includes_executive_briefing() {
            deliverables.push("Executive briefing outline".to_string());
        }
        if tier.includes_pos_section() {
            deliverables.push("POS / retail terminal audit section".to_string());
        }
        if tier.includes_retainer_sla() {
            deliverables.push("Continuous monitoring SLA".to_string());
        }
        TierMetadata {
            tier,
            display_name: tier.display_name().to_string(),
            price_band: tier.price_band().to_string(),
            turnaround: tier.turnaround().to_string(),
            deliverables,
        }
    }

    fn try_pandoc_pdf(assessment_path: &Path, report_root: &Path) -> Option<String> {
        if !Self::pandoc_available() {
            return None;
        }
        let pdf_path = report_root.join("assessment.pdf");
        Command::new("pandoc")
            .arg(assessment_path)
            .arg("-o")
            .arg(&pdf_path)
            .status()
            .ok()
            .filter(|s| s.success())
            .and_then(|_| {
                pdf_path
                    .is_file()
                    .then(|| pdf_path.to_string_lossy().into_owned())
            })
    }

    fn pandoc_available() -> bool {
        Command::new("pandoc")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn write_artifact(path: &PathBuf, contents: &str) {
        if let Err(err) = std::fs::write(path, contents) {
            log::warn!(
                "REPORT GENERATOR: failed to write {}: {}",
                path.display(),
                err
            );
        }
    }

    fn sort_findings(&self, findings: &[Finding]) -> Vec<Finding> {
        let mut sorted = findings.to_vec();
        sorted.sort_by(|a, b| a.discovered_at.cmp(&b.discovered_at));
        sorted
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
        tier: ServiceTier,
        pos_section: Option<&str>,
        probability_summary: Option<&ProbabilitySummary>,
    ) -> String {
        let generated_at = Utc::now().to_rfc3339();
        let mut output = String::new();
        output.push_str("# BIOTEKENGINE Security Assessment Report\n\n");
        output.push_str(&format!("**Engagement ID:** `{}`\n\n", engagement_id));
        output.push_str(&format!("**Generated:** `{}`\n", generated_at));
        output.push_str(&format!(
            "**Service Tier:** `{} — {}`\n",
            tier.label(),
            tier.display_name()
        ));
        output.push_str(&format!("**Price Band:** `{}`\n", tier.price_band()));
        output.push_str(&format!("**Turnaround:** `{}`\n", tier.turnaround()));
        output.push_str(&format!(
            "**Report Profile:** `{}`\n",
            self.config.ai.model_name
        ));
        output.push_str(&format!(
            "**Graph Snapshot:** `{}` nodes, `{}` edges\n\n",
            cortex.node_count(),
            cortex.edge_count()
        ));

        output.push_str("## Executive Summary\n");
        output.push_str(&format!("- Findings captured: {}\n", findings.len()));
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
            "- Deliverable tier: {} ({})\n\n",
            tier.label(),
            tier.display_name()
        ));

        output.push_str("## Methodology\n");
        output.push_str("- Collected hypergraph state and sorted findings by discovery time.\n");
        output.push_str(
            "- Scored remediation urgency by severity, confidence, and target concentration.\n",
        );
        if tier.includes_predictive_threats() {
            output.push_str("- Included DreamingEngine predictive threat posture.\n");
        }
        output.push('\n');

        if let Some(pos) = pos_section {
            output.push_str("## POS / Retail Terminal Audit\n");
            output.push_str(pos);
            output.push('\n');
        }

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
                output.push_str(&format!(
                    "- Confidence: `{:.0}%`\n",
                    finding.confidence * 100.0
                ));
                output.push_str(&format!(
                    "- Discovered: `{}`\n",
                    finding.discovered_at.to_rfc3339()
                ));
                output.push_str(&format!("- Description: {}\n", finding.description));
                if !finding.proof_of_concept.trim().is_empty() {
                    output.push_str(&format!(
                        "- Proof of concept: {}\n",
                        finding.proof_of_concept
                    ));
                }
                output.push('\n');
            }
        }

        if tier.includes_predictive_threats() {
            output.push_str("## Predictive Threats\n");
            output.push_str("- Review graph export for forward-looking attack chains.\n\n");
        }

        output.push_str("## Probability Outlook\n");
        if let Some(summary) = probability_summary {
            if let Some(mined_at) = &summary.mined_at {
                output.push_str(&format!("- Last mined: `{}`\n", mined_at));
            }
            if let Some(hint) = &summary.prospect_timing_hint {
                output.push_str(&format!("- Prospect timing: {}\n", hint));
            }
            output.push_str(&format!("- Top veins: {}\n", summary.top_veins.len()));
            output.push_str(&format!(
                "- Planted seeds: {}\n",
                summary.planted_seeds.len()
            ));
            if let Some(branch) = &summary.dominant_branch {
                output.push_str(&format!(
                    "- Dominant branch: `{}` ({:.0}% → {})\n",
                    branch.id,
                    branch.cumulative_probability * 100.0,
                    branch.final_state
                ));
            }
            if let Some(entropy) = summary.tree_entropy {
                output.push_str(&format!("- Tree entropy: `{:.3}`\n", entropy));
            }
            for vein in summary.top_veins.iter().take(3) {
                output.push_str(&format!(
                    "  - Vein `{}` [{}]: {:.0}% collapse, {} evidence item(s)\n",
                    vein.id,
                    vein.vein_type,
                    vein.collapse_probability * 100.0,
                    vein.evidence_count
                ));
            }
        } else {
            output
                .push_str("- No probability mining snapshot was available for this engagement.\n");
            output.push_str("- Run `mine` or `mine-prospect` before report generation to populate outlook data.\n");
        }
        output.push_str(&format!(
            "- Full outlook artifact: `.biotekengine/reports/{}/probability_outlook.md`\n\n",
            engagement_id
        ));

        if tier.includes_retainer_sla() {
            output.push_str("## Continuous Guardian SLA\n");
            output.push_str("- Monthly scan cycle with priority patch generation.\n\n");
        }

        output.push_str("## Recommendations\n");
        for recommendation in self.build_recommendations(findings, severity_counts, tier) {
            output.push_str(&format!("- {}\n", recommendation));
        }
        output.push_str("\n## Appendix\n");
        output.push_str(&format!(
            "- Tier metadata: `.biotekengine/reports/{}/tier_metadata.json`\n",
            engagement_id
        ));
        output.push_str(&format!(
            "- Pack manifest: `.biotekengine/reports/{}/pack_manifest.json`\n",
            engagement_id
        ));
        if pos_section.is_some() {
            output.push_str(&format!(
                "- POS audit section: `.biotekengine/reports/{}/pos_audit.md`\n",
                engagement_id
            ));
        }
        output.push_str(&format!(
            "- Probability outlook: `.biotekengine/reports/{}/probability_outlook.md`\n",
            engagement_id
        ));
        if probability_summary.is_some() {
            output.push_str(&format!(
                "- Probability summary JSON: `.biotekengine/reports/{}/probability_summary.json`\n",
                engagement_id
            ));
        }
        output
    }

    fn build_probability_outlook_markdown(
        &self,
        engagement_id: &str,
        summary: Option<&ProbabilitySummary>,
    ) -> String {
        let mut output = String::new();
        output.push_str("# Probability Outlook\n\n");
        output.push_str(&format!("**Engagement ID:** `{}`\n\n", engagement_id));

        let Some(summary) = summary else {
            output.push_str(
                "No probability mining snapshot was available for this engagement.\n\n\
                 Run `mine` or `mine-prospect` before report generation to populate veins, \
                 planted seeds, and dominant branch data.\n",
            );
            return output;
        };

        if let Some(mined_at) = &summary.mined_at {
            output.push_str(&format!("**Last mined:** `{}`\n", mined_at));
        }
        if let Some(hint) = &summary.prospect_timing_hint {
            output.push_str(&format!("**Prospect timing:** {}\n", hint));
        }
        if let Some(entropy) = summary.tree_entropy {
            output.push_str(&format!("**Tree entropy:** `{:.3}`\n", entropy));
        }
        output.push('\n');

        output.push_str("## Top Veins\n");
        if summary.top_veins.is_empty() {
            output.push_str("- No veins recorded.\n\n");
        } else {
            for (idx, vein) in summary.top_veins.iter().enumerate() {
                output.push_str(&format!(
                    "{}. **{}** (`{}`)\n",
                    idx + 1,
                    vein.vein_type,
                    vein.id
                ));
                output.push_str(&format!(
                    "   - Collapse probability: `{:.0}%`\n",
                    vein.collapse_probability * 100.0
                ));
                output.push_str(&format!(
                    "   - Estimated value: `{:.1}`\n",
                    vein.estimated_value
                ));
                output.push_str(&format!(
                    "   - Evidence items: `{}`\n\n",
                    vein.evidence_count
                ));
            }
        }

        output.push_str("## Planted Seeds\n");
        if summary.planted_seeds.is_empty() {
            output.push_str("- No seeds planted.\n\n");
        } else {
            for (idx, seed) in summary.planted_seeds.iter().enumerate() {
                output.push_str(&format!(
                    "{}. **{}** (`{}`)\n",
                    idx + 1,
                    seed.action,
                    seed.id
                ));
                output.push_str(&format!(
                    "   - Confidence: `{:.0}%`\n",
                    seed.confidence * 100.0
                ));
                output.push_str(&format!("   - Target time: `{}`\n", seed.target_time));
                output.push_str(&format!("   - Detonated: `{}`\n\n", seed.detonated));
            }
        }

        output.push_str("## Dominant Branch\n");
        if let Some(branch) = &summary.dominant_branch {
            output.push_str(&format!("- Branch ID: `{}`\n", branch.id));
            output.push_str(&format!(
                "   - Cumulative probability: `{:.0}%`\n",
                branch.cumulative_probability * 100.0
            ));
            output.push_str(&format!("   - Final state: `{}`\n", branch.final_state));
            if !branch.path.is_empty() {
                output.push_str(&format!("   - Path: {}\n", branch.path.join(" → ")));
            }
            output.push('\n');
        } else {
            output.push_str("- No dominant branch collapsed yet.\n\n");
        }

        output
    }

    fn build_t1_remediation_summary(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        severity_counts: &BTreeMap<&'static str, usize>,
    ) -> String {
        format!(
            "# Remediation Summary (T1 Essential)\n\n**Engagement ID:** `{}`\n\n\
             Critical: {} | High: {} | Other: {}\n\n{}\n",
            engagement_id,
            severity_counts.get("Critical").copied().unwrap_or(0),
            severity_counts.get("High").copied().unwrap_or(0),
            severity_counts.get("Medium").copied().unwrap_or(0)
                + severity_counts.get("Low").copied().unwrap_or(0)
                + severity_counts.get("Info").copied().unwrap_or(0),
            if findings.is_empty() {
                "No active remediation required."
            } else {
                "Address Critical/High first. Upgrade to T2 for patch scripts and hardening guide."
            }
        )
    }

    fn build_hardening_guide(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        severity_counts: &BTreeMap<&'static str, usize>,
        tier: ServiceTier,
    ) -> String {
        let mut guide = String::new();
        guide.push_str("# Hardening Guide\n\n");
        guide.push_str(&format!(
            "**Engagement ID:** `{}` | **Tier:** `{} — {}`\n\n",
            engagement_id,
            tier.label(),
            tier.display_name()
        ));
        guide.push_str("## Priority Order\n");
        guide.push_str(&format!(
            "- Critical: {} | High: {} | Medium: {} | Low/Info: {}\n\n",
            severity_counts.get("Critical").copied().unwrap_or(0),
            severity_counts.get("High").copied().unwrap_or(0),
            severity_counts.get("Medium").copied().unwrap_or(0),
            severity_counts.get("Low").copied().unwrap_or(0)
                + severity_counts.get("Info").copied().unwrap_or(0)
        ));
        if !findings.is_empty() && tier >= ServiceTier::T2 {
            guide.push_str("### Per-Finding Actions\n");
            for (idx, finding) in findings.iter().enumerate() {
                guide.push_str(&format!(
                    "{}. **[{}] {}** on `{}`: {}\n",
                    idx + 1,
                    self.format_severity(&finding.severity),
                    finding.title,
                    finding.target,
                    self.hardening_action(finding)
                ));
            }
        }
        guide
    }

    fn hardening_action(&self, finding: &Finding) -> String {
        match finding.severity {
            Severity::Critical | Severity::High => {
                format!("Block or patch {} immediately.", finding.target)
            }
            Severity::Medium => format!("Schedule controlled fix for {}.", finding.target),
            Severity::Low | Severity::Info => {
                format!("Track {} in maintenance backlog.", finding.target)
            }
        }
    }

    fn build_recommendations(
        &self,
        findings: &[Finding],
        severity_counts: &BTreeMap<&'static str, usize>,
        tier: ServiceTier,
    ) -> Vec<String> {
        if findings.is_empty() {
            return vec!["No remediation required; keep audit pipeline active.".to_string()];
        }
        let mut recs = vec!["Fix all Critical findings before next milestone.".to_string()];
        if severity_counts.get("High").copied().unwrap_or(0) > 0 {
            recs.push("Address High findings immediately after Critical items.".to_string());
        }
        if tier.includes_predictive_threats() {
            recs.push("Review DreamingEngine predictions for proactive controls.".to_string());
        }
        recs.push("Refresh graph export after each remediation batch.".to_string());
        recs
    }

    fn build_graph_export(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
        graph_dot: &str,
        options: &EngagementPackOptions,
        tier_metadata: &TierMetadata,
    ) -> String {
        json!({
            "engagement_id": engagement_id,
            "generated_at": Utc::now().to_rfc3339(),
            "tier": options.tier.label(),
            "tier_metadata": tier_metadata,
            "pos_audit": options.pos_section,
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

impl PartialOrd for ServiceTier {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ServiceTier {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let rank = |t: ServiceTier| match t {
            ServiceTier::T1 => 1,
            ServiceTier::T2 => 2,
            ServiceTier::T3 => 3,
            ServiceTier::T4 => 4,
        };
        rank(*self).cmp(&rank(*other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::pos_audit::{PosAudit, TerminalProfile};
    use std::path::PathBuf;

    fn sample_finding(id: &str, severity: Severity) -> Finding {
        Finding {
            id: id.to_string(),
            target: "10.0.0.1".to_string(),
            severity,
            title: format!("Finding {id}"),
            description: "Test description".to_string(),
            proof_of_concept: "curl http://10.0.0.1".to_string(),
            discovered_at: Utc::now(),
            confidence: 0.9,
        }
    }

    fn agent_debug_log(hypothesis_id: &str, location: &str, message: &str, data: &str) {
        // #region agent log
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/home/ko-terminal/Projects/BIOTEKENGINEversion1.2/biotekengine_unified/.cursor/debug-600ddd.log")
        {
            use std::io::Write;
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let _ = writeln!(
                f,
                r#"{{"sessionId":"600ddd","hypothesisId":"{hypothesis_id}","location":"{location}","message":"{message}","data":{data},"timestamp":{ts},"runId":"pre-fix"}}"#
            );
        }
        // #endregion
    }

    fn test_config() -> Config {
        let data_dir = format!(".biotekengine/test_cortex_{}", uuid::Uuid::new_v4());
        agent_debug_log(
            "A",
            "report_generator.rs:test_config",
            "unique cortex test dir",
            &format!(
                r#"{{"data_dir":"{data_dir}","thread_id":"{:?}"}}"#,
                std::thread::current().id()
            ),
        );
        Config {
            genesis: crate::config::GenesisConfig {
                introspection_interval: 60,
            },
            cortex: crate::config::CortexConfig { data_dir },
            ai: crate::config::AIConfig {
                ollama_url: "http://localhost:11434".to_string(),
                model_name: "test-model".to_string(),
                system_prompt: "test".to_string(),
                timeout_secs: 30,
            },
            swarm: crate::config::SwarmConfig {
                max_agents: 4,
                default_timeout: 120,
            },
            vault: crate::config::VaultConfig {
                key_path: ".biotekengine/test_vault.key".to_string(),
                data_dir: ".biotekengine/test_vault".to_string(),
            },
        }
    }

    #[test]
    fn engagement_pack_includes_tier_metadata() {
        let generator = ReportGenerator::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let pack = generator.generate_engagement_pack(
            "tier_test",
            &[sample_finding("f-1", Severity::High)],
            &cortex,
        );
        assert_eq!(pack.tier, ServiceTier::T1);
        assert!(std::path::Path::new(&pack.tier_metadata_path).is_file());
        assert!(pack.assessment.contains("**Service Tier:** `T1"));
        let _ = std::fs::remove_dir_all(&pack.report_root);
    }

    #[test]
    fn pos_section_merged_into_t2_pack() {
        let generator = ReportGenerator::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let mut pos = PosAudit::new();
        pos.register_terminal(TerminalProfile {
            terminal_id: "POS-001".to_string(),
            merchant_id: "M1".to_string(),
            firmware_version: "2.1.0-debug".to_string(),
            last_transaction: Some(Utc::now()),
            emv_enabled: false,
            pci_dss_version: "3.2.1".to_string(),
        });
        let section = pos.run_full_audit(None);
        let pack = generator.generate_engagement_pack_with_options(
            "pos_merge",
            &[],
            &cortex,
            &EngagementPackOptions {
                tier: ServiceTier::T2,
                pos_section: Some(section),
                export_pdf: false,
                probability_summary: None,
            },
        );
        assert!(pack.assessment.contains("## POS / Retail Terminal Audit"));
        assert!(pack.pos_section_path.is_some());
        let _ = std::fs::remove_dir_all(&pack.report_root);
    }

    fn sample_probability_summary() -> ProbabilitySummary {
        ProbabilitySummary {
            engagement_id: Some("prob_test".into()),
            mined_at: Some(Utc::now().to_rfc3339()),
            top_veins: vec![
                ProbabilityVeinSummary {
                    id: "vein-1".into(),
                    vein_type: "TemporalGap".into(),
                    collapse_probability: 0.72,
                    estimated_value: 100.0,
                    evidence_count: 3,
                },
                ProbabilityVeinSummary {
                    id: "vein-2".into(),
                    vein_type: "EntropyGradient".into(),
                    collapse_probability: 0.55,
                    estimated_value: 42.0,
                    evidence_count: 1,
                },
            ],
            planted_seeds: vec![ProbabilitySeedSummary {
                id: "seed-1".into(),
                action: "RunProspectScan".into(),
                confidence: 0.68,
                target_time: "2026-06-27T00:00:00Z".into(),
                detonated: false,
            }],
            dominant_branch: Some(DominantBranchSummary {
                id: "branch-main".into(),
                path: vec!["prospect".into(), "qualify".into()],
                cumulative_probability: 0.64,
                final_state: "engaged_client".into(),
            }),
            prospect_timing_hint: Some("Contact within 48 hours".into()),
            tree_entropy: Some(0.38),
        }
    }

    #[test]
    fn engagement_pack_always_writes_probability_outlook() {
        let generator = ReportGenerator::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let pack = generator.generate_engagement_pack("outlook_empty", &[], &cortex);

        assert!(pack.probability_outlook_path.is_some());
        assert!(pack.assessment.contains("## Probability Outlook"));
        assert!(pack.probability_summary_path.is_none());

        let outlook_path = pack.probability_outlook_path.as_ref().unwrap();
        let outlook = std::fs::read_to_string(outlook_path).expect("read outlook");
        assert!(outlook.contains("# Probability Outlook"));
        assert!(outlook.contains("No probability mining snapshot"));

        let manifest = std::fs::read_to_string(&pack.pack_manifest_path).expect("read manifest");
        assert!(manifest.contains("probability_outlook"));

        let _ = std::fs::remove_dir_all(&pack.report_root);
    }

    #[test]
    fn engagement_pack_includes_probability_summary() {
        let generator = ReportGenerator::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let summary = sample_probability_summary();
        let pack = generator.generate_engagement_pack_with_options(
            "prob_test",
            &[sample_finding("f-1", Severity::Medium)],
            &cortex,
            &EngagementPackOptions {
                tier: ServiceTier::T2,
                pos_section: None,
                export_pdf: false,
                probability_summary: Some(summary),
            },
        );

        assert!(pack.assessment.contains("## Probability Outlook"));
        assert!(pack.assessment.contains("Contact within 48 hours"));
        assert!(pack.assessment.contains("TemporalGap"));
        assert!(pack.probability_summary_path.is_some());
        assert_eq!(
            pack.probability_summary
                .as_ref()
                .and_then(|s| s.prospect_timing_hint.as_deref()),
            Some("Contact within 48 hours")
        );

        let outlook = std::fs::read_to_string(pack.probability_outlook_path.as_ref().unwrap())
            .expect("read outlook");
        assert!(outlook.contains("## Top Veins"));
        assert!(outlook.contains("## Planted Seeds"));
        assert!(outlook.contains("## Dominant Branch"));
        assert!(outlook.contains("branch-main"));
        assert!(outlook.contains("Contact within 48 hours"));

        let summary_json = std::fs::read_to_string(pack.probability_summary_path.as_ref().unwrap())
            .expect("read summary json");
        assert!(summary_json.contains("\"vein-1\""));

        let _ = std::fs::remove_dir_all(&pack.report_root);
    }

    #[test]
    fn engagement_pack_resolves_probability_from_disk() {
        let generator = ReportGenerator::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let summary = sample_probability_summary();

        let prob_dir = PathBuf::from(".biotekengine/probability");
        std::fs::create_dir_all(&prob_dir).expect("create probability dir");
        let snapshot_path = ProbabilitySummary::engagement_snapshot_path("disk_prob");
        std::fs::write(
            &snapshot_path,
            serde_json::to_string_pretty(&summary).expect("serialize summary"),
        )
        .expect("write snapshot");

        let pack = generator.generate_engagement_pack_with_options(
            "disk_prob",
            &[],
            &cortex,
            &EngagementPackOptions {
                tier: ServiceTier::T1,
                pos_section: None,
                export_pdf: false,
                probability_summary: ProbabilitySummary::resolve_for_engagement("disk_prob", None),
            },
        );

        assert!(pack.probability_summary_path.is_some());
        let outlook = std::fs::read_to_string(pack.probability_outlook_path.as_ref().unwrap())
            .expect("read outlook");
        assert!(outlook.contains("EntropyGradient"));

        let _ = std::fs::remove_dir_all(&pack.report_root);
        let _ = std::fs::remove_file(&snapshot_path);
    }
}
