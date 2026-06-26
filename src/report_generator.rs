use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex};

pub struct ReportGenerator {
    config: Config,
}

impl ReportGenerator {
    pub fn new(config: &Config) -> Self { ReportGenerator { config: config.clone() } }
    pub fn generate(&self, findings: &[Finding], _cortex: &HypergraphCortex) -> String {
        format!("BIOTEKENGINE SECURITY REPORT\n{} findings documented.\n", findings.len())
    }
}
