// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// Sled persistence for probability veins, seeds, and trees.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use sled::Db;
use std::fs;
use std::path::{Path, PathBuf};

use super::{ProbabilitySeed, ProbabilityTree, ProbabilityVein};

const VEIN_PREFIX: &[u8] = b"vein:";
const SEED_PREFIX: &[u8] = b"seed:";
const TREE_PREFIX: &[u8] = b"tree:";

/// Default on-disk location: `.biotekengine/probability/registry.sled`
pub fn default_registry_path() -> PathBuf {
    PathBuf::from(".biotekengine/probability/registry.sled")
}

/// Persists veins, seeds, and probability trees in sled.
pub struct ProbabilityStore {
    db: Db,
}

impl ProbabilityStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(Self {
            db: sled::open(path)?,
        })
    }

    pub fn open_default() -> Result<Self> {
        Self::open(default_registry_path())
    }

    pub fn save_vein(&self, vein: &ProbabilityVein) -> Result<()> {
        let key = format!("vein:{}", vein.id);
        self.db.insert(key.as_bytes(), serde_json::to_vec(vein)?)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn get_vein(&self, id: &str) -> Result<Option<ProbabilityVein>> {
        let key = format!("vein:{}", id);
        match self.db.get(key.as_bytes())? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn list_veins(&self) -> Result<Vec<ProbabilityVein>> {
        let mut veins: Vec<ProbabilityVein> = Vec::new();
        for item in self.db.scan_prefix(VEIN_PREFIX) {
            let (_, value) = item?;
            veins.push(serde_json::from_slice(&value)?);
        }
        veins.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(veins)
    }

    pub fn vein_count(&self) -> Result<usize> {
        Ok(self.db.scan_prefix(VEIN_PREFIX).count())
    }

    pub fn save_seed(&self, seed: &ProbabilitySeed) -> Result<()> {
        let key = format!("seed:{}", seed.id);
        self.db.insert(key.as_bytes(), serde_json::to_vec(seed)?)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn get_seed(&self, id: &str) -> Result<Option<ProbabilitySeed>> {
        let key = format!("seed:{}", id);
        match self.db.get(key.as_bytes())? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn list_seeds(&self) -> Result<Vec<ProbabilitySeed>> {
        let mut seeds: Vec<ProbabilitySeed> = Vec::new();
        for item in self.db.scan_prefix(SEED_PREFIX) {
            let (_, value) = item?;
            seeds.push(serde_json::from_slice(&value)?);
        }
        seeds.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(seeds)
    }

    pub fn seed_count(&self) -> Result<usize> {
        Ok(self.db.scan_prefix(SEED_PREFIX).count())
    }

    pub fn save_tree(&self, tree: &ProbabilityTree) -> Result<()> {
        let key = format!("tree:{}", tree.root_state);
        self.db.insert(key.as_bytes(), serde_json::to_vec(tree)?)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn get_tree(&self, root_state: &str) -> Result<Option<ProbabilityTree>> {
        let key = format!("tree:{}", root_state);
        match self.db.get(key.as_bytes())? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn tree_count(&self) -> Result<usize> {
        Ok(self.db.scan_prefix(TREE_PREFIX).count())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoreCounts {
    pub veins: usize,
    pub seeds: usize,
    pub trees: usize,
}

impl ProbabilityStore {
    pub fn counts(&self) -> Result<StoreCounts> {
        Ok(StoreCounts {
            veins: self.vein_count()?,
            seeds: self.seed_count()?,
            trees: self.tree_count()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probability_mining::{VeinStatus, VeinType};

    fn temp_store() -> (PathBuf, ProbabilityStore) {
        let path = std::env::temp_dir().join(format!(
            "biotek-probability-{}.sled",
            uuid::Uuid::new_v4()
        ));
        let store = ProbabilityStore::open(&path).expect("open store");
        (path, store)
    }

    #[test]
    fn round_trip_vein_seed_tree() {
        let (_path, store) = temp_store();

        let vein = ProbabilityVein {
            id: "vein-test-1".into(),
            domain: "vulnerability".into(),
            vein_type: VeinType::TemporalGap,
            coordinates: vec![0.1, 0.2, 0.3],
            uncertainty_depth: 0.55,
            estimated_value: 42.0,
            collapse_probability: 0.4,
            evidence_ids: vec!["finding-1".into()],
            planted_seeds: Vec::new(),
            discovered_at: "2026-01-01T00:00:00Z".into(),
            status: VeinStatus::Prospecting,
        };
        store.save_vein(&vein).unwrap();
        assert_eq!(store.vein_count().unwrap(), 1);
        assert_eq!(
            store.get_vein("vein-test-1").unwrap().unwrap().domain,
            "vulnerability"
        );

        let seed = ProbabilitySeed {
            id: "seed-test-1".into(),
            action: "scan".into(),
            target_time: "2026-01-02T00:00:00Z".into(),
            trigger_condition: "gap>72h".into(),
            confidence: 0.6,
            planted_at: "2026-01-01T00:00:00Z".into(),
            detonated: false,
            outcome: None,
        };
        store.save_seed(&seed).unwrap();
        assert_eq!(store.seed_count().unwrap(), 1);

        let tree = ProbabilityTree {
            root_state: "root-a".into(),
            branches: Vec::new(),
            total_entropy: 0.0,
            dominant_branch: None,
        };
        store.save_tree(&tree).unwrap();
        assert_eq!(store.tree_count().unwrap(), 1);
    }
}
