// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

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
}

/// Dynamic lab builder with 8 seed templates.
pub struct LabForge {
    templates: HashMap<String, LabTemplate>,
    instances: HashMap<Uuid, LabInstance>,
    registry: Option<sled::Db>,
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
        LabForge {
            templates,
            instances,
            registry,
        }
    }

    fn registry_path() -> PathBuf {
        PathBuf::from(".biotekengine/lab/registry.sled")
    }

    fn open_registry() -> anyhow::Result<sled::Db> {
        let path = Self::registry_path();
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(sled::open(path)?)
    }

    fn load_instances(registry: &sled::Db) -> HashMap<Uuid, LabInstance> {
        let mut instances = HashMap::new();
        for item in registry.iter() {
            let Ok((_, value)) = item else {
                continue;
            };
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
        registry.insert(instance.id.as_bytes(), serde_json::to_vec(instance)?)?;
        registry.flush()?;
        Ok(())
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
                })
            })
            .collect::<Vec<_>>();

        serde_json::json!({
            "registry_path": Self::registry_path(),
            "template_count": self.templates.len(),
            "lab_count": self.instances.len(),
            "active_lab_count": self.active_labs().len(),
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
