use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use crate::report_generator::ServiceTier;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prospect {
    pub name: String,
    pub industry: String,
    pub match_reason: String,
    pub recommended_tier: ServiceTier,
}

pub struct ClientProspector {
    taxonomy: KnowledgeTaxonomy,
}

impl ClientProspector {
    pub fn new(taxonomy: KnowledgeTaxonomy) -> Self {
        ClientProspector { taxonomy }
    }

    pub async fn find_by_pattern(&self, pattern: &str) -> Vec<Prospect> {
        let pattern_lower = pattern.to_lowercase();
        let mut prospects = Vec::new();
        if pattern_lower.contains("retail") || pattern_lower.contains("pos") {
            prospects.push(Prospect {
                name: "Retail POS vertical".to_string(),
                industry: "Retail / Hospitality".to_string(),
                match_reason: "PCI-DSS and terminal compliance scope".to_string(),
                recommended_tier: ServiceTier::T2,
            });
        }
        if pattern_lower.contains("enterprise") {
            prospects.push(Prospect {
                name: "Enterprise security program".to_string(),
                industry: "Enterprise".to_string(),
                match_reason: "Full red-team and hardware assessment fit".to_string(),
                recommended_tier: ServiceTier::T3,
            });
        }
        if prospects.is_empty() {
            let _ = &self.taxonomy;
        }
        prospects
    }

    pub fn tier_for_industry(industry: &str) -> ServiceTier {
        match industry.to_lowercase().as_str() {
            "retail" | "hospitality" | "healthcare" => ServiceTier::T2,
            "enterprise" | "finance" => ServiceTier::T3,
            "managed" | "retainer" => ServiceTier::T4,
            _ => ServiceTier::T1,
        }
    }
}
