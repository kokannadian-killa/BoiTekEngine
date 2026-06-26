// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const KB_BASELINE_KEY: &[u8] = b"meta:kb_baseline";
const KB_LATEST_KEY: &[u8] = b"meta:kb_latest";
const NIGHTLY_LAST_KEY: &[u8] = b"meta:nightly_last";
const NIGHTLY_ACTIVE_KEY: &[u8] = b"meta:nightly_active";

/// Seed template for dynamic lab construction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub services: Vec<&'static str>,
    pub vuln_vectors: Vec<&'static str>,
}

/// A built lab instance from a seed template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabInstance {
    pub id: Uuid,
    pub template_id: String,
    pub name: String,
    pub nodes: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub active: bool,
    #[serde(default)]
    pub dry_run_count: u64,
    #[serde(default)]
    pub knowledge_nodes_gained: usize,
    #[serde(default)]
    pub last_findings: usize,
    #[serde(default)]
    pub last_dry_at: Option<DateTime<Utc>>,
}

/// Swarm dry-all target derived from an active lab (Integrator → TaskExecutor).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryAllTarget {
    pub lab_id: Uuid,
    pub name: String,
    pub template_id: String,
    pub target: String,
    pub payload: String,
    pub metadata: serde_json::Value,
}

/// Noosphere ingest hook emitted after lab dry runs (Integrator → NoosphericCortex).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoosphereIngestHook {
    pub lab_id: Uuid,
    pub domain: String,
    pub source: String,
    pub payload: String,
    pub intensity: f64,
}

/// Phase of the nightly dry-all → learn → noosphere loop (CP-52).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NightlyLoopPhase {
    DryAll,
    Learn,
    NoosphereIngest,
}

impl NightlyLoopPhase {
    pub fn as_str(&self) -> &'static str {
        match self {
            NightlyLoopPhase::DryAll => "dry_all",
            NightlyLoopPhase::Learn => "learn",
            NightlyLoopPhase::NoosphereIngest => "noosphere_ingest",
        }
    }
}

/// Persisted record for one nightly loop phase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NightlyLoopRecord {
    pub cycle_id: String,
    pub phase: NightlyLoopPhase,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub success: bool,
    pub message: String,
    pub labs_exercised: usize,
    pub findings_total: usize,
}

/// KB growth point-in-time snapshot for CP-52 overnight verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbGrowthSnapshot {
    pub recorded_at: DateTime<Utc>,
    pub cortex_nodes: usize,
    pub taxonomy_entries: usize,
    pub active_labs: usize,
    pub total_knowledge_from_labs: usize,
    pub cycle_id: Option<String>,
}

/// Delta between baseline and current KB snapshots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbGrowthDelta {
    pub baseline: KbGrowthSnapshot,
    pub current: KbGrowthSnapshot,
    pub cortex_nodes_delta: isize,
    pub taxonomy_entries_delta: isize,
    pub labs_knowledge_delta: isize,
    pub grew_overnight: bool,
}

/// Dynamic lab builder with 8 seed templates.
pub struct LabForge {
    templates: HashMap<String, LabTemplate>,
    instances: HashMap<Uuid, LabInstance>,
    registry: Option<sled::Db>,
    kb_baseline: Option<KbGrowthSnapshot>,
    kb_latest: Option<KbGrowthSnapshot>,
    nightly_last: Option<NightlyLoopRecord>,
    nightly_active_cycle: Option<String>,
}

impl LabForge {
    pub fn new() -> Self {
        let seeds = Self::seed_templates();
        let templates = seeds.into_iter().map(|t| (t.id.to_string(), t)).collect();
        let registry = Self::open_registry().ok();
        let instances = registry
            .as_ref()
            .map(Self::load_instances)
            .unwrap_or_default();
        let kb_baseline = registry
            .as_ref()
            .and_then(|db| Self::load_meta(db, KB_BASELINE_KEY));
        let kb_latest = registry
            .as_ref()
            .and_then(|db| Self::load_meta(db, KB_LATEST_KEY));
        let nightly_last = registry
            .as_ref()
            .and_then(|db| Self::load_meta(db, NIGHTLY_LAST_KEY));
        let nightly_active_cycle = registry
            .as_ref()
            .and_then(|db| Self::load_meta(db, NIGHTLY_ACTIVE_KEY));
        LabForge {
            templates,
            instances,
            registry,
            kb_baseline,
            kb_latest,
            nightly_last,
            nightly_active_cycle,
        }
    }

    pub fn registry_path() -> PathBuf {
        PathBuf::from(".biotekengine/lab/registry.sled")
    }

    pub fn persistence_enabled(&self) -> bool {
        self.registry.is_some()
    }

    fn open_registry() -> anyhow::Result<sled::Db> {
        let path = Self::registry_path();
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(sled::open(path)?)
    }

    fn load_meta<T: for<'de> Deserialize<'de>>(registry: &sled::Db, key: &[u8]) -> Option<T> {
        registry
            .get(key)
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    }

    fn persist_meta<T: Serialize>(&self, key: &[u8], value: &T) -> anyhow::Result<()> {
        let Some(registry) = &self.registry else {
            return Ok(());
        };
        registry.insert(key, serde_json::to_vec(value)?)?;
        registry.flush()?;
        Ok(())
    }

    fn load_instances(registry: &sled::Db) -> HashMap<Uuid, LabInstance> {
        let mut instances = HashMap::new();
        for item in registry.iter() {
            let Ok((key, value)) = item else {
                continue;
            };
            if key.starts_with(b"meta:") {
                continue;
            }
            let Ok(instance) = serde_json::from_slice::<LabInstance>(&value) else {
                continue;
            };
            instances.insert(instance.id, instance);
        }
        instances
    }

    fn persist_instance(&self, instance: &LabInstance) -> anyhow::Result<()> {
        let Some(registry) = &self.registry else {
            return Ok(());
        };
        let payload = serde_json::to_vec(instance)?;
        registry.insert(instance.id.as_bytes(), payload)?;
        registry.flush()?;
        Ok(())
    }

    fn total_lab_knowledge(&self) -> usize {
        self.instances
            .values()
            .map(|lab| lab.knowledge_nodes_gained)
            .sum()
    }

    fn make_kb_snapshot(
        &self,
        cortex_nodes: usize,
        taxonomy_entries: usize,
        cycle_id: Option<String>,
    ) -> KbGrowthSnapshot {
        KbGrowthSnapshot {
            recorded_at: Utc::now(),
            cortex_nodes,
            taxonomy_entries,
            active_labs: self.active_labs().len(),
            total_knowledge_from_labs: self.total_lab_knowledge(),
            cycle_id,
        }
    }

    fn compute_kb_delta(baseline: &KbGrowthSnapshot, current: &KbGrowthSnapshot) -> KbGrowthDelta {
        let cortex_nodes_delta = current.cortex_nodes as isize - baseline.cortex_nodes as isize;
        let taxonomy_entries_delta =
            current.taxonomy_entries as isize - baseline.taxonomy_entries as isize;
        let labs_knowledge_delta = current.total_knowledge_from_labs as isize
            - baseline.total_knowledge_from_labs as isize;
        let grew_overnight =
            cortex_nodes_delta > 0 || taxonomy_entries_delta > 0 || labs_knowledge_delta > 0;
        KbGrowthDelta {
            baseline: baseline.clone(),
            current: current.clone(),
            cortex_nodes_delta,
            taxonomy_entries_delta,
            labs_knowledge_delta,
            grew_overnight,
        }
    }

    pub fn seed_templates() -> Vec<LabTemplate> {
        vec![
            LabTemplate {
                id: "web_sqli",
                name: "Web SQLi Range",
                description: "PHP/MySQL app with injectable endpoints",
                services: vec!["nginx", "php-fpm", "mysql"],
                vuln_vectors: vec!["sqli", "xss"],
            },
            LabTemplate {
                id: "api_broken_auth",
                name: "Broken Auth API",
                description: "REST API with JWT misconfiguration",
                services: vec!["node", "redis", "postgres"],
                vuln_vectors: vec!["broken_auth", "idor"],
            },
            LabTemplate {
                id: "ad_domain",
                name: "AD Domain Lab",
                description: "Windows domain with misconfigured ACLs",
                services: vec!["dc", "workstation", "fileserver"],
                vuln_vectors: vec!["kerberoast", "asreproast"],
            },
            LabTemplate {
                id: "iot_firmware",
                name: "IoT Firmware Bench",
                description: "Embedded device with UART and OTA",
                services: vec!["qemu-mips", "tftp", "mqtt"],
                vuln_vectors: vec!["hardcoded_creds", "ota_unsigned"],
            },
            LabTemplate {
                id: "pos_retail",
                name: "POS Retail Stack",
                description: "Point-of-sale terminal and back-office",
                services: vec!["pos-terminal", "payment-gateway", "inventory-db"],
                vuln_vectors: vec!["card_skim", "priv_esc"],
            },
            LabTemplate {
                id: "cloud_misconfig",
                name: "Cloud Misconfig",
                description: "S3 buckets and IAM over-permission",
                services: vec!["minio", "lambda-mock", "iam-sim"],
                vuln_vectors: vec!["public_bucket", "role_chain"],
            },
            LabTemplate {
                id: "mobile_android",
                name: "Android Pentest",
                description: "APK with insecure storage and SSL bypass",
                services: vec!["emulator", "frida-server", "burp-proxy"],
                vuln_vectors: vec!["ssl_pin_bypass", "root_detect"],
            },
            LabTemplate {
                id: "scada_ics",
                name: "ICS/SCADA Sim",
                description: "Modbus PLC with historian",
                services: vec!["modbus-sim", "hmi", "historian"],
                vuln_vectors: vec!["modbus_write", "hmi_default_creds"],
            },
        ]
    }

    pub fn templates(&self) -> Vec<&LabTemplate> {
        self.templates.values().collect()
    }

    pub fn build(&mut self, template_id: &str, name: impl Into<String>) -> anyhow::Result<Uuid> {
        let template = self
            .templates
            .get(template_id)
            .ok_or_else(|| anyhow::anyhow!("unknown template: {}", template_id))?
            .clone();
        let id = Uuid::new_v4();
        let nodes: Vec<String> = template
            .services
            .iter()
            .map(|s| format!("{}-{}", s, &id.to_string()[..8]))
            .collect();
        let instance = LabInstance {
            id,
            template_id: template.id.to_string(),
            name: name.into(),
            nodes,
            created_at: Utc::now(),
            active: true,
            dry_run_count: 0,
            knowledge_nodes_gained: 0,
            last_findings: 0,
            last_dry_at: None,
        };
        self.persist_instance(&instance)?;
        self.instances.insert(id, instance);
        Ok(id)
    }

    pub fn teardown(&mut self, id: Uuid) -> bool {
        if let Some(inst) = self.instances.get_mut(&id) {
            inst.active = false;
            let snapshot = inst.clone();
            if let Err(err) = self.persist_instance(&snapshot) {
                eprintln!("failed to persist lab teardown: {}", err);
            }
            true
        } else {
            false
        }
    }

    pub fn instance(&self, id: Uuid) -> Option<&LabInstance> {
        self.instances.get(&id)
    }

    pub fn active_labs(&self) -> Vec<&LabInstance> {
        self.instances.values().filter(|i| i.active).collect()
    }

    /// Targets for nightly / manual dry-all — one entry per active lab.
    pub fn dry_all_targets(&self) -> Vec<DryAllTarget> {
        self.active_labs()
            .into_iter()
            .map(|lab| DryAllTarget {
                lab_id: lab.id,
                name: lab.name.clone(),
                template_id: lab.template_id.clone(),
                target: lab.name.clone(),
                payload: lab.template_id.clone(),
                metadata: serde_json::json!({
                    "lab_id": lab.id.to_string(),
                    "template_id": lab.template_id,
                    "nodes": lab.nodes,
                    "dry_run_count": lab.dry_run_count,
                }),
            })
            .collect()
    }

    /// Noosphere ingest hooks derived from active lab vuln vectors and recent findings.
    pub fn noosphere_ingest_hooks(&self) -> Vec<NoosphereIngestHook> {
        let mut hooks = Vec::new();
        for lab in self.active_labs() {
            let template = self.templates.get(&lab.template_id);
            let vectors = template
                .map(|t| t.vuln_vectors.clone())
                .unwrap_or_default();
            let intensity = ((lab.last_findings as f64 * 0.15) + (lab.dry_run_count as f64 * 0.05))
                .min(1.0)
                .max(0.1);
            let payload = if vectors.is_empty() {
                format!(
                    "lab_signal:{} findings={} dry_runs={}",
                    lab.template_id, lab.last_findings, lab.dry_run_count
                )
            } else {
                format!(
                    "lab_signal:{} vectors=[{}] findings={}",
                    lab.template_id,
                    vectors.join(","),
                    lab.last_findings
                )
            };
            hooks.push(NoosphereIngestHook {
                lab_id: lab.id,
                domain: "cyber".to_string(),
                source: format!("lab_forge:{}", lab.template_id),
                payload,
                intensity,
            });
        }
        hooks
    }

    /// Record dry-run outcome for KB growth tracking per environment.
    pub fn record_dry_run(
        &mut self,
        lab_id: Uuid,
        findings: usize,
        nodes_gained: usize,
    ) -> anyhow::Result<()> {
        let Some(inst) = self.instances.get_mut(&lab_id) else {
            anyhow::bail!("lab not found: {}", lab_id);
        };
        inst.dry_run_count = inst.dry_run_count.saturating_add(1);
        inst.last_findings = findings;
        inst.knowledge_nodes_gained = inst.knowledge_nodes_gained.saturating_add(nodes_gained);
        inst.last_dry_at = Some(Utc::now());
        let snapshot = inst.clone();
        self.persist_instance(&snapshot)?;
        Ok(())
    }

    /// Start a nightly cycle; Integrator calls before dry-all → learn → noosphere chain.
    pub fn begin_nightly_cycle(&mut self) -> anyhow::Result<String> {
        let cycle_id = format!("nightly-{}", Utc::now().format("%Y%m%d-%H%M%S"));
        self.nightly_active_cycle = Some(cycle_id.clone());
        self.persist_meta(NIGHTLY_ACTIVE_KEY, &cycle_id)?;
        Ok(cycle_id)
    }

    /// Persist completion of one nightly loop phase.
    pub fn record_nightly_phase(
        &mut self,
        cycle_id: &str,
        phase: NightlyLoopPhase,
        success: bool,
        message: impl Into<String>,
        labs_exercised: usize,
        findings_total: usize,
    ) -> anyhow::Result<NightlyLoopRecord> {
        let record = NightlyLoopRecord {
            cycle_id: cycle_id.to_string(),
            phase,
            started_at: Utc::now(),
            finished_at: Some(Utc::now()),
            success,
            message: message.into(),
            labs_exercised,
            findings_total,
        };
        self.nightly_last = Some(record.clone());
        self.persist_meta(NIGHTLY_LAST_KEY, &record)?;
        if let Some(registry) = &self.registry {
            let key = format!(
                "meta:nightly:{}:{}",
                cycle_id,
                record.phase.as_str()
            );
            registry.insert(key.as_bytes(), serde_json::to_vec(&record)?)?;
            registry.flush()?;
        }
        Ok(record)
    }

    pub fn nightly_active_cycle(&self) -> Option<&str> {
        self.nightly_active_cycle.as_deref()
    }

    pub fn nightly_last_record(&self) -> Option<&NightlyLoopRecord> {
        self.nightly_last.as_ref()
    }

    /// Capture KB baseline at cycle start (before dry-all).
    pub fn capture_kb_baseline(
        &mut self,
        cortex_nodes: usize,
        taxonomy_entries: usize,
    ) -> anyhow::Result<KbGrowthSnapshot> {
        let snapshot = self.make_kb_snapshot(
            cortex_nodes,
            taxonomy_entries,
            self.nightly_active_cycle.clone(),
        );
        self.kb_baseline = Some(snapshot.clone());
        self.persist_meta(KB_BASELINE_KEY, &snapshot)?;
        Ok(snapshot)
    }

    /// Capture KB state after learn/noosphere and compute delta vs baseline.
    pub fn capture_kb_growth(
        &mut self,
        cortex_nodes: usize,
        taxonomy_entries: usize,
    ) -> anyhow::Result<KbGrowthDelta> {
        let current = self.make_kb_snapshot(
            cortex_nodes,
            taxonomy_entries,
            self.nightly_active_cycle.clone(),
        );
        self.kb_latest = Some(current.clone());
        self.persist_meta(KB_LATEST_KEY, &current)?;
        let baseline = self
            .kb_baseline
            .clone()
            .unwrap_or_else(|| current.clone());
        Ok(Self::compute_kb_delta(&baseline, &current))
    }

    pub fn latest_kb_growth(&self) -> Option<KbGrowthDelta> {
        match (&self.kb_baseline, &self.kb_latest) {
            (Some(baseline), Some(current)) => Some(Self::compute_kb_delta(baseline, current)),
            _ => None,
        }
    }

    pub fn kb_growth_snapshot_json(
        &self,
        cortex_nodes: usize,
        taxonomy_entries: usize,
    ) -> serde_json::Value {
        let current = self.make_kb_snapshot(cortex_nodes, taxonomy_entries, self.nightly_active_cycle.clone());
        let delta = self
            .latest_kb_growth()
            .or_else(|| {
                self.kb_baseline
                    .as_ref()
                    .map(|baseline| Self::compute_kb_delta(baseline, &current))
            });
        serde_json::json!({
            "current": current,
            "baseline": self.kb_baseline,
            "latest_persisted": self.kb_latest,
            "delta": delta,
            "grew_overnight": delta.as_ref().map(|d| d.grew_overnight).unwrap_or(false),
        })
    }

    pub fn nightly_hooks_snapshot_json(&self) -> serde_json::Value {
        serde_json::json!({
            "active_cycle": self.nightly_active_cycle,
            "last_record": self.nightly_last,
            "dry_all_target_count": self.dry_all_targets().len(),
            "noosphere_hook_count": self.noosphere_ingest_hooks().len(),
            "phases": [
                NightlyLoopPhase::DryAll.as_str(),
                NightlyLoopPhase::Learn.as_str(),
                NightlyLoopPhase::NoosphereIngest.as_str(),
            ],
        })
    }

    pub fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "template_count": self.templates.len(),
            "active_labs": self.active_labs().len(),
            "templates": self.templates().iter().map(|t| serde_json::json!({
                "id": t.id,
                "name": t.name,
                "services": t.services,
            })).collect::<Vec<_>>(),
        })
    }

    pub fn lab_status_snapshot_json(&self) -> serde_json::Value {
        let active_count = self.active_labs().len();
        let lab_count = self.instances.len();
        let labs = self
            .instances
            .values()
            .map(|lab| {
                serde_json::json!({
                    "id": lab.id,
                    "template_id": lab.template_id,
                    "name": lab.name,
                    "nodes": lab.nodes,
                    "created_at": lab.created_at,
                    "active": lab.active,
                    "dry_run_count": lab.dry_run_count,
                    "knowledge_nodes_gained": lab.knowledge_nodes_gained,
                    "last_findings": lab.last_findings,
                    "last_dry_at": lab.last_dry_at,
                })
            })
            .collect::<Vec<_>>();

        serde_json::json!({
            "registry_path": Self::registry_path().display().to_string(),
            "persistence_enabled": self.persistence_enabled(),
            "template_count": self.templates.len(),
            "lab_count": lab_count,
            "active_lab_count": active_count,
            "inactive_lab_count": lab_count.saturating_sub(active_count),
            "total_knowledge_from_labs": self.total_lab_knowledge(),
            "dry_all_targets": self.dry_all_targets(),
            "noosphere_hooks": self.noosphere_ingest_hooks(),
            "nightly": self.nightly_hooks_snapshot_json(),
            "kb_growth": {
                "baseline": self.kb_baseline,
                "latest": self.kb_latest,
                "delta": self.latest_kb_growth(),
            },
            "labs": labs,
            "templates": self.templates().iter().map(|t| serde_json::json!({
                "id": t.id,
                "name": t.name,
                "description": t.description,
                "services": t.services,
                "vuln_vectors": t.vuln_vectors,
            })).collect::<Vec<_>>(),
        })
    }
}

impl Default for LabForge {
    fn default() -> Self {
        Self::new()
    }
}
