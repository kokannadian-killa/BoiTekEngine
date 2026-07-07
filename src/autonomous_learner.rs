use crate::config::Config;
use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use crate::local_ai::LocalAI;

pub struct AutonomousLearner {
    config: Config,
    taxonomy: KnowledgeTaxonomy,
    ai: LocalAI,
}

impl AutonomousLearner {
    pub fn new(config: &Config, taxonomy: KnowledgeTaxonomy, ai: LocalAI) -> Self {
        AutonomousLearner {
            config: config.clone(),
            taxonomy,
            ai,
        }
    }
    pub async fn run_cycle(&self) -> String {
        "Autonomous learning cycle completed".to_string()
    }
    pub async fn predict_next_vulnerability(&self, stack: &str) -> String {
        format!(
            "Prediction for {}: No data yet. Run learning cycles to populate.",
            stack
        )
    }
}
