// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sled::Db;

/// Memory tier classification for vault storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryTier {
    Hot,
    Warm,
    Cold,
}

impl MemoryTier {
    fn prefix(self) -> &'static str {
        match self {
            MemoryTier::Hot => "hot:",
            MemoryTier::Warm => "warm:",
            MemoryTier::Cold => "cold:",
        }
    }
}

/// Tiered vault memory backed by sled.
pub struct VaultMemory {
    db: Db,
}

impl VaultMemory {
    pub fn open(data_dir: &str) -> Result<Self> {
        let path = std::path::Path::new(data_dir).join("vault_memory");
        std::fs::create_dir_all(&path)?;
        let db = sled::open(path)?;
        Ok(VaultMemory { db })
    }

    pub fn store(&self, tier: MemoryTier, key: &str, value: &[u8]) -> Result<()> {
        let full_key = format!("{}{}", tier.prefix(), key);
        self.db.insert(full_key.as_bytes(), value)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn fetch(&self, tier: MemoryTier, key: &str) -> Result<Option<Vec<u8>>> {
        let full_key = format!("{}{}", tier.prefix(), key);
        Ok(self.db.get(full_key.as_bytes())?.map(|v| v.to_vec()))
    }

    pub fn promote(&self, key: &str, from: MemoryTier, to: MemoryTier) -> Result<bool> {
        if let Some(data) = self.fetch(from, key)? {
            self.store(to, key, &data)?;
            let old_key = format!("{}{}", from.prefix(), key);
            self.db.remove(old_key.as_bytes())?;
            self.db.flush()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn demote_stale(&self, key: &str) -> Result<()> {
        if self.promote(key, MemoryTier::Hot, MemoryTier::Warm)? {
            return Ok(());
        }
        let _ = self.promote(key, MemoryTier::Warm, MemoryTier::Cold)?;
        Ok(())
    }

    pub fn audit(&self, actor: &str, action: &str, details: &str) -> Result<()> {
        let entry = format!(
            "{}|{}|{}|{}",
            Utc::now().to_rfc3339(),
            actor,
            action,
            details
        );
        self.db.insert(
            format!("audit:{}", Utc::now().timestamp_millis()),
            entry.as_bytes(),
        )?;
        self.db.flush()?;
        Ok(())
    }

    pub fn tier_counts(&self) -> Result<(usize, usize, usize)> {
        let mut hot = 0usize;
        let mut warm = 0usize;
        let mut cold = 0usize;
        for item in self.db.iter() {
            let (k, _) = item?;
            let key = String::from_utf8_lossy(&k);
            if key.starts_with("hot:") {
                hot += 1;
            } else if key.starts_with("warm:") {
                warm += 1;
            } else if key.starts_with("cold:") {
                cold += 1;
            }
        }
        Ok((hot, warm, cold))
    }
}
