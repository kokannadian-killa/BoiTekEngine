use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prospect {
    pub name: String,
    pub industry: String,
    pub match_reason: String,
}

pub struct ClientProspector {
    taxonomy: KnowledgeTaxonomy,
}

impl ClientProspector {
    pub fn new(taxonomy: KnowledgeTaxonomy) -> Self { ClientProspector { taxonomy } }
    pub async fn find_by_pattern(&self, _pattern: &str) -> Vec<Prospect> {
        vec![]
    }
}
