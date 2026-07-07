use crate::config::Config;
use crate::hypergraph_cortex::{Finding, HypergraphCortex};
use crate::pos_audit::{PosAudit, PosAuditSection};
use crate::report_generator::{
    EngagementPackOptions, EngagementPackResult, ProbabilitySummary, ReportGenerator, ServiceTier,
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
            "probability_outlook",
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
                probability_summary: None,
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
            probability_summary: None,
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
    let mut payload = serde_json::json!({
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
        "probability_outlook_path": pack.probability_outlook_path,
        "probability_summary_path": pack.probability_summary_path,
        "pdf_path": pack.pdf_path,
    });

    if let Some(summary) = &pack.probability_summary {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert(
                "probability_summary".to_string(),
                serde_json::to_value(summary).unwrap_or(serde_json::Value::Null),
            );
        }
    }

    payload
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::hypergraph_cortex::HypergraphCortex;
    use crate::report_generator::{
        DominantBranchSummary, ProbabilitySeedSummary, ProbabilityVeinSummary,
    };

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
            "scribe.rs:test_config",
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

    fn sample_probability_summary() -> ProbabilitySummary {
        ProbabilitySummary {
            engagement_id: Some("scribe_prob".into()),
            mined_at: Some(chrono::Utc::now().to_rfc3339()),
            top_veins: vec![ProbabilityVeinSummary {
                id: "vein-1".into(),
                vein_type: "TemporalGap".into(),
                collapse_probability: 0.72,
                estimated_value: 88.0,
                evidence_count: 2,
            }],
            planted_seeds: vec![ProbabilitySeedSummary {
                id: "seed-1".into(),
                action: "RunProspectScan".into(),
                confidence: 0.65,
                target_time: "2026-06-27T00:00:00Z".into(),
                detonated: false,
            }],
            dominant_branch: Some(DominantBranchSummary {
                id: "branch-a".into(),
                path: vec!["scan".into(), "validate".into()],
                cumulative_probability: 0.61,
                final_state: "qualified_lead".into(),
            }),
            prospect_timing_hint: Some("Engage within 48 hours".into()),
            tree_entropy: Some(0.42),
        }
    }

    #[test]
    fn engagement_pack_ws_payload_includes_probability_paths() {
        let summary = sample_probability_summary();
        let payload = engagement_pack_ws_payload(&EngagementPackResult {
            engagement_id: "e1".into(),
            report_root: "/tmp/reports/e1".into(),
            tier: ServiceTier::T2,
            tier_metadata_path: "/tmp/reports/e1/tier_metadata.json".into(),
            assessment: String::new(),
            assessment_path: "/tmp/reports/e1/assessment.md".into(),
            hardening_guide_path: "/tmp/reports/e1/hardening_guide.md".into(),
            graph_json_path: "/tmp/reports/e1/graph_export.json".into(),
            graph_dot_path: "/tmp/reports/e1/graph_export.dot".into(),
            pos_section_path: None,
            probability_outlook_path: Some("/tmp/reports/e1/probability_outlook.md".into()),
            probability_summary_path: Some("/tmp/reports/e1/probability_summary.json".into()),
            probability_summary: Some(summary),
            pdf_path: None,
            pack_manifest_path: "/tmp/reports/e1/pack_manifest.json".into(),
        });

        assert_eq!(
            payload["probability_outlook_path"],
            "/tmp/reports/e1/probability_outlook.md"
        );
        assert_eq!(
            payload["probability_summary_path"],
            "/tmp/reports/e1/probability_summary.json"
        );
        assert_eq!(
            payload["probability_summary"]["top_veins"][0]["id"],
            "vein-1"
        );
        assert_eq!(
            payload["probability_summary"]["prospect_timing_hint"],
            "Engage within 48 hours"
        );
    }

    #[test]
    fn engagement_pack_ws_payload_omits_inline_summary_when_absent() {
        let payload = engagement_pack_ws_payload(&EngagementPackResult {
            engagement_id: "e2".into(),
            report_root: "/tmp/reports/e2".into(),
            tier: ServiceTier::T1,
            tier_metadata_path: "/tmp/reports/e2/tier_metadata.json".into(),
            assessment: String::new(),
            assessment_path: "/tmp/reports/e2/assessment.md".into(),
            hardening_guide_path: "/tmp/reports/e2/hardening_guide.md".into(),
            graph_json_path: "/tmp/reports/e2/graph_export.json".into(),
            graph_dot_path: "/tmp/reports/e2/graph_export.dot".into(),
            pos_section_path: None,
            probability_outlook_path: Some("/tmp/reports/e2/probability_outlook.md".into()),
            probability_summary_path: None,
            probability_summary: None,
            pdf_path: None,
            pack_manifest_path: "/tmp/reports/e2/pack_manifest.json".into(),
        });

        assert!(payload.get("probability_summary").is_none());
        assert_eq!(
            payload["probability_outlook_path"],
            "/tmp/reports/e2/probability_outlook.md"
        );
    }

    #[test]
    fn scribe_handle_audit_complete_resolves_probability_summary() {
        let scribe = ScribeBot::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let summary = sample_probability_summary();
        let pack = scribe.handle_audit_complete_with_options(
            AuditCompleteEvent::basic("scribe_prob".into(), &[], &cortex),
            EngagementPackOptions {
                tier: ServiceTier::T2,
                pos_section: None,
                export_pdf: false,
                probability_summary: Some(summary),
            },
        );

        assert!(pack.assessment.contains("## Probability Outlook"));
        assert!(pack.probability_summary_path.is_some());
        assert!(pack.probability_summary.is_some());
        let ws = engagement_pack_ws_payload(&pack);
        assert!(ws.get("probability_summary").is_some());
        assert_eq!(
            ws["probability_summary"]["top_veins"][0]["vein_type"],
            "TemporalGap"
        );
        let outlook = std::fs::read_to_string(pack.probability_outlook_path.as_ref().unwrap())
            .expect("read outlook");
        assert!(outlook.contains("TemporalGap"));
        assert!(outlook.contains("Engage within 48 hours"));
        let _ = std::fs::remove_dir_all(&pack.report_root);
    }

    #[test]
    fn scribe_handle_audit_complete_loads_probability_from_disk() {
        let scribe = ScribeBot::new(&test_config());
        let cortex = HypergraphCortex::new(&test_config()).expect("cortex init");
        let summary = sample_probability_summary();

        let prob_dir = std::path::PathBuf::from(".biotekengine/probability");
        std::fs::create_dir_all(&prob_dir).expect("create probability dir");
        let snapshot_path = ProbabilitySummary::engagement_snapshot_path("disk_scribe");
        std::fs::write(
            &snapshot_path,
            serde_json::to_string_pretty(&summary).expect("serialize summary"),
        )
        .expect("write snapshot");

        let pack = scribe.handle_audit_complete(AuditCompleteEvent::basic(
            "disk_scribe".into(),
            &[],
            &cortex,
        ));

        assert!(pack.probability_summary_path.is_some());
        let outlook = std::fs::read_to_string(pack.probability_outlook_path.as_ref().unwrap())
            .expect("read outlook");
        assert!(outlook.contains("TemporalGap"));

        let _ = std::fs::remove_dir_all(&pack.report_root);
        let _ = std::fs::remove_file(&snapshot_path);
    }
}
