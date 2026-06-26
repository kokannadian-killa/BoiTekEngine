use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex};
use crate::report_generator::ReportGenerator;

pub struct AuditCompleteEvent<'a> {
    pub engagement_id: String,
    pub findings: &'a [Finding],
    pub cortex: &'a HypergraphCortex,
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

    pub fn handle_audit_complete(&self, event: AuditCompleteEvent<'_>) -> String {
        self.report_generator
            .generate_engagement_pack(&event.engagement_id, event.findings, event.cortex)
    }

    pub fn generate_engagement_pack(&self, findings: &[Finding], cortex: &HypergraphCortex) -> String {
        self.report_generator.generate(findings, cortex)
    }
}
