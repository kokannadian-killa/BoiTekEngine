use crate::config::Config;
use crate::hypergraph_cortex::{HypergraphCortex, Prediction};
use chrono::Utc;

pub struct DreamingEngine {
    config: Config,
}

impl DreamingEngine {
    pub fn new(config: &Config) -> Self {
        DreamingEngine {
            config: config.clone(),
        }
    }
    pub async fn generate_hypotheses(
        &self,
        _cortex: &HypergraphCortex,
    ) -> anyhow::Result<Vec<Prediction>> {
        Ok(vec![])
    }
    pub fn last_dream_time(&self) -> String {
        Utc::now().to_rfc3339()
    }
}
