use crate::knowledge_taxonomy::KnowledgeTaxonomy;
use crate::probability_mining::{MineProspectResult, RankedProspect, VeinType};
use crate::report_generator::ServiceTier;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prospect {
    pub name: String,
    pub industry: String,
    pub match_reason: String,
    pub recommended_tier: ServiceTier,
    /// Vein-derived engagement timing score (0.0–1.0); absent for pattern-only stubs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timing_score: Option<f64>,
    /// Probability vein IDs backing this prospect's timing recommendation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vein_ids: Vec<String>,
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
                timing_score: None,
                vein_ids: Vec::new(),
            });
        }
        if pattern_lower.contains("enterprise") {
            prospects.push(Prospect {
                name: "Enterprise security program".to_string(),
                industry: "Enterprise".to_string(),
                match_reason: "Full red-team and hardware assessment fit".to_string(),
                recommended_tier: ServiceTier::T3,
                timing_score: None,
                vein_ids: Vec::new(),
            });
        }
        if prospects.is_empty() {
            let _ = &self.taxonomy;
        }
        prospects
    }

    /// CP-PM-3: pattern stubs enriched with Integrator-fed vein rankings, sorted by timing score.
    pub async fn find_by_pattern_vein_backed(
        &self,
        pattern: &str,
        mine_result: &MineProspectResult,
    ) -> Vec<Prospect> {
        let mut prospects = self.find_by_pattern(pattern).await;
        prospects = Self::enrich_with_vein_timing(prospects, &mine_result.prospects);
        if prospects.iter().all(|p| p.timing_score.is_none()) {
            prospects = Self::from_vein_rankings(&mine_result.prospects);
        }
        prospects.sort_by(|a, b| {
            b.timing_score
                .unwrap_or(0.0)
                .partial_cmp(&a.timing_score.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        prospects
    }

    /// Merge vein-backed scores/timing from Integrator into existing prospects.
    pub fn enrich_with_vein_timing(
        mut prospects: Vec<Prospect>,
        ranked: &[RankedProspect],
    ) -> Vec<Prospect> {
        if ranked.is_empty() {
            return prospects;
        }

        for prospect in &mut prospects {
            let matches: Vec<&RankedProspect> = ranked
                .iter()
                .filter(|r| prospect_matches_ranked(prospect, r))
                .collect();

            if matches.is_empty() {
                continue;
            }

            let best_score = matches
                .iter()
                .map(|r| r.score)
                .fold(f64::NEG_INFINITY, f64::max);

            prospect.timing_score = Some(best_score);
            prospect.vein_ids = matches
                .iter()
                .map(|r| r.vein_id.clone())
                .collect::<Vec<_>>();
            prospect.vein_ids.sort();
            prospect.vein_ids.dedup();

            let best = matches
                .iter()
                .max_by(|a, b| {
                    a.score
                        .partial_cmp(&b.score)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .expect("matches non-empty");

            prospect.match_reason = format!(
                "{} | vein timing: {} (score {:.2})",
                prospect.match_reason, best.timing_hint, best_score
            );
            prospect.recommended_tier = tier_from_score(best_score);
        }

        prospects
    }

    /// Build prospects purely from Integrator `mine_prospect` vein rankings.
    pub fn from_vein_rankings(ranked: &[RankedProspect]) -> Vec<Prospect> {
        ranked.iter().map(ranked_to_prospect).collect()
    }

    /// Convenience wrapper for a full `MineProspectResult` payload from Integrator.
    pub fn from_mine_prospect(result: &MineProspectResult) -> Vec<Prospect> {
        Self::from_vein_rankings(&result.prospects)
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

fn ranked_to_prospect(ranked: &RankedProspect) -> Prospect {
    Prospect {
        name: format!(
            "{} ({})",
            ranked.pattern,
            vein_type_label(&ranked.vein_type)
        ),
        industry: industry_from_pattern(&ranked.pattern),
        match_reason: format!(
            "{} — evidence: {}",
            ranked.timing_hint,
            ranked.evidence_ids.join(", ")
        ),
        recommended_tier: tier_from_score(ranked.score),
        timing_score: Some(ranked.score),
        vein_ids: vec![ranked.vein_id.clone()],
    }
}

fn prospect_matches_ranked(prospect: &Prospect, ranked: &RankedProspect) -> bool {
    let pattern = ranked.pattern.to_lowercase();
    if pattern.is_empty() {
        return false;
    }

    let haystack = format!(
        "{} {} {}",
        prospect.name.to_lowercase(),
        prospect.industry.to_lowercase(),
        prospect.match_reason.to_lowercase()
    );

    pattern
        .split_whitespace()
        .any(|token| token.len() > 2 && haystack.contains(token))
        || haystack.contains(&pattern)
        || pattern.contains("all")
}

fn industry_from_pattern(pattern: &str) -> String {
    let p = pattern.to_lowercase();
    if p.contains("retail") || p.contains("pos") || p.contains("hospitality") {
        "Retail / Hospitality".to_string()
    } else if p.contains("enterprise") || p.contains("finance") {
        "Enterprise".to_string()
    } else if p.contains("healthcare") {
        "Healthcare".to_string()
    } else {
        "General".to_string()
    }
}

fn tier_from_score(score: f64) -> ServiceTier {
    if score >= 0.75 {
        ServiceTier::T3
    } else if score >= 0.5 {
        ServiceTier::T2
    } else {
        ServiceTier::T1
    }
}

fn vein_type_label(vt: &VeinType) -> &'static str {
    match vt {
        VeinType::TemporalGap => "temporal gap",
        VeinType::InformationAsym => "information asymmetry",
        VeinType::BehavioralChaos => "behavioral chaos",
        VeinType::NetworkPhase => "network phase",
        VeinType::CryptoWeakness => "crypto weakness",
        VeinType::EntropyGradient => "entropy gradient",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probability_mining::VeinType;

    fn sample_ranked(pattern: &str, score: f64, vein_id: &str) -> RankedProspect {
        RankedProspect {
            pattern: pattern.to_string(),
            vein_id: vein_id.to_string(),
            vein_type: VeinType::TemporalGap,
            score,
            evidence_ids: vec!["finding:f1".to_string()],
            timing_hint: "engage within 72h".to_string(),
        }
    }

    #[test]
    fn from_vein_rankings_sets_timing_and_vein_ids() {
        let ranked = vec![sample_ranked("retail pos", 0.82, "vein-abc")];
        let prospects = ClientProspector::from_vein_rankings(&ranked);

        assert_eq!(prospects.len(), 1);
        assert_eq!(prospects[0].timing_score, Some(0.82));
        assert_eq!(prospects[0].vein_ids, vec!["vein-abc"]);
        assert_eq!(prospects[0].recommended_tier, ServiceTier::T3);
    }

    #[test]
    fn enrich_with_vein_timing_merges_matching_pattern() {
        let base = vec![Prospect {
            name: "Retail POS vertical".to_string(),
            industry: "Retail / Hospitality".to_string(),
            match_reason: "PCI-DSS scope".to_string(),
            recommended_tier: ServiceTier::T2,
            timing_score: None,
            vein_ids: Vec::new(),
        }];
        let ranked = vec![sample_ranked("retail", 0.61, "vein-retail")];

        let enriched = ClientProspector::enrich_with_vein_timing(base, &ranked);

        assert_eq!(enriched[0].timing_score, Some(0.61));
        assert_eq!(enriched[0].vein_ids, vec!["vein-retail"]);
        assert!(enriched[0].match_reason.contains("engage within 72h"));
    }
}
