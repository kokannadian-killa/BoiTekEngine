use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex};
use crate::pos_audit::{PosAudit, PosAuditSection};
use crate::report_generator::{
    EngagementPackOptions, EngagementPackResult, ReportGenerator, ServiceTier,
};

pub struct AuditCompleteEvent<'a> {
    pub engagement_id: String,
    pub findings: &'a [Finding],
    pub cortex: &'a HypergraphCortex,
}

impl<'a> AuditCompleteEvent<'a> {
    pub fn basic(
        engagement_id: String,
        findings: &'a [Finding],
        cortex: &'a HypergraphCortex,
    ) -> Self {
        Self {
            engagement_id,
            findings,
            cortex,
        }
    }
}

pub struct PosAuditCompleteEvent<'a> {
    pub engagement_id: String,
    pub findings: &'a [Finding],
    pub cortex: &'a HypergraphCortex,
    pub tier: ServiceTier,
    pub export_pdf: bool,
}

pub struct ScribeBot {
    report_generator: ReportGenerator,
}

impl ScribeBot {
    pub fn new(config: &Config) -> Self {
        Self {
            report_generator: ReportGenerator::new(config),
        }
    }

    pub fn role() -> &'static str {
        "SCRIBE"
    }

    pub fn capabilities() -> Vec<&'static str> {
        vec![
            "immutable_log",
            "finding_digest",
            "report_generation",
            "chain_of_custody",
            "tier_templates",
            "pos_section_merge",
        ]
    }

    /// Handles audit-complete events: writes the engagement pack and returns artifact metadata
    /// for the `audit_report_ready` websocket flow.
    pub fn handle_audit_complete(&self, event: AuditCompleteEvent<'_>) -> EngagementPackResult {
        self.handle_audit_complete_with_options(event, EngagementPackOptions::default())
    }

    pub fn handle_audit_complete_with_options(
        &self,
        event: AuditCompleteEvent<'_>,
        options: EngagementPackOptions,
    ) -> EngagementPackResult {
        self.report_generator.generate_engagement_pack_with_options(
            &event.engagement_id,
            event.findings,
            event.cortex,
            &options,
        )
    }

    /// Full POS audit → engagement pack with merged POS section (CP-54).
    pub fn handle_pos_audit_complete(
        &self,
        pos_audit: &mut PosAudit,
        event: PosAuditCompleteEvent<'_>,
    ) -> EngagementPackResult {
        let pos_section = pos_audit.run_full_audit(None);
        let tier = if event.tier.includes_pos_section() {
            event.tier
        } else {
            ServiceTier::T2
        };
        self.handle_audit_complete_with_options(
            AuditCompleteEvent {
                engagement_id: event.engagement_id,
                findings: event.findings,
                cortex: event.cortex,
            },
            EngagementPackOptions {
                tier,
                pos_section: Some(pos_section),
                export_pdf: event.export_pdf,
            },
        )
    }

    pub fn generate_engagement_pack(
        &self,
        findings: &[Finding],
        cortex: &HypergraphCortex,
    ) -> EngagementPackResult {
        let engagement_id = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
        self.report_generator
            .generate_engagement_pack(&engagement_id, findings, cortex)
    }

    pub fn generate_tiered_pack(
        &self,
        engagement_id: &str,
        findings: &[Finding],
        cortex: &HypergraphCortex,
        tier: ServiceTier,
        pos_section: Option<PosAuditSection>,
    ) -> EngagementPackResult {
        let options = EngagementPackOptions {
            tier,
            pos_section,
            export_pdf: false,
        };
        self.report_generator.generate_engagement_pack_with_options(
            engagement_id,
            findings,
            cortex,
            &options,
        )
    }

    pub fn assessment_text<'a>(&self, pack: &'a EngagementPackResult) -> &'a str {
        &pack.assessment
    }
}

/// Websocket payload for `audit_report_ready` — Integrator imports from scribe.
pub fn engagement_pack_ws_payload(pack: &EngagementPackResult) -> serde_json::Value {
    serde_json::json!({
        "engagement_id": pack.engagement_id,
        "report_root": pack.report_root,
        "tier": pack.tier.label(),
        "tier_display_name": pack.tier.display_name(),
        "assessment_path": pack.assessment_path,
        "hardening_guide_path": pack.hardening_guide_path,
        "graph_json_path": pack.graph_json_path,
        "graph_dot_path": pack.graph_dot_path,
        "tier_metadata_path": pack.tier_metadata_path,
        "pack_manifest_path": pack.pack_manifest_path,
        "pos_section_path": pack.pos_section_path,
        "pdf_path": pack.pdf_path,
    })
}
