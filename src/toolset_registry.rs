// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sled::Db;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgedTool {
    pub id: Uuid,
    pub name: String,
    pub target: String,
    pub vector: String,
    pub format: String,
    pub source_code: String,
    pub forged_at: DateTime<Utc>,
}

/// Persists swarm-forged tools in sled.
pub struct ToolsetRegistry {
    db: Db,
}

impl ToolsetRegistry {
    pub fn open(data_dir: &str) -> Result<Self> {
        let path = std::path::Path::new(data_dir).join("toolset");
        std::fs::create_dir_all(&path)?;
        Ok(ToolsetRegistry {
            db: sled::open(path)?,
        })
    }

    pub fn register(&self, tool: &ForgedTool) -> Result<()> {
        let key = format!("tool:{}", tool.id);
        let value = serde_json::to_vec(tool)?;
        self.db.insert(key.as_bytes(), value)?;
        self.db
            .insert(format!("name:{}", tool.name).as_bytes(), tool.id.as_bytes())?;
        self.db.flush()?;
        Ok(())
    }

    pub fn forge(
        &self,
        name: impl Into<String>,
        target: &str,
        vector: &str,
        format: &str,
        source_code: impl Into<String>,
    ) -> Result<ForgedTool> {
        let tool = ForgedTool {
            id: Uuid::new_v4(),
            name: name.into(),
            target: target.to_string(),
            vector: vector.to_string(),
            format: format.to_string(),
            source_code: source_code.into(),
            forged_at: Utc::now(),
        };
        self.register(&tool)?;
        Ok(tool)
    }

    pub fn get(&self, id: Uuid) -> Result<Option<ForgedTool>> {
        let key = format!("tool:{}", id);
        match self.db.get(key.as_bytes())? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn find_by_name(&self, name: &str) -> Result<Option<ForgedTool>> {
        let name_key = format!("name:{}", name);
        match self.db.get(name_key.as_bytes())? {
            Some(id_bytes) => {
                let id = Uuid::from_slice(&id_bytes)?;
                self.get(id)
            }
            None => Ok(None),
        }
    }

    pub fn list(&self) -> Result<Vec<ForgedTool>> {
        let mut tools = Vec::new();
        for item in self.db.scan_prefix(b"tool:") {
            let (_, value) = item?;
            tools.push(serde_json::from_slice(&value)?);
        }
        Ok(tools)
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.db.scan_prefix(b"tool:").count())
    }
}
