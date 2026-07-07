// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use sled::Db;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuiTab {
    pub id: Uuid,
    pub label: String,
    pub panel: String,
    pub icon: String,
    pub order: u32,
    pub visible: bool,
}

/// Dynamic GUI tab layout registry persisted in sled.
pub struct GuiLayoutRegistry {
    db: Db,
}

impl GuiLayoutRegistry {
    pub fn open(data_dir: &str) -> Result<Self> {
        let path = std::path::Path::new(data_dir).join("gui_layout");
        std::fs::create_dir_all(&path)?;
        Ok(GuiLayoutRegistry {
            db: sled::open(path)?,
        })
    }

    pub fn add_tab(
        &self,
        label: impl Into<String>,
        panel: impl Into<String>,
        icon: impl Into<String>,
        order: u32,
    ) -> Result<GuiTab> {
        let tab = GuiTab {
            id: Uuid::new_v4(),
            label: label.into(),
            panel: panel.into(),
            icon: icon.into(),
            order,
            visible: true,
        };
        self.save_tab(&tab)?;
        Ok(tab)
    }

    pub fn save_tab(&self, tab: &GuiTab) -> Result<()> {
        let key = format!("tab:{}", tab.id);
        self.db.insert(key.as_bytes(), serde_json::to_vec(tab)?)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn remove_tab(&self, id: Uuid) -> Result<bool> {
        let key = format!("tab:{}", id);
        let removed = self.db.remove(key.as_bytes())?.is_some();
        self.db.flush()?;
        Ok(removed)
    }

    pub fn set_visible(&self, id: Uuid, visible: bool) -> Result<bool> {
        let key = format!("tab:{}", id);
        if let Some(bytes) = self.db.get(key.as_bytes())? {
            let mut tab: GuiTab = serde_json::from_slice(&bytes)?;
            tab.visible = visible;
            self.save_tab(&tab)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn list_tabs(&self) -> Result<Vec<GuiTab>> {
        let mut tabs: Vec<GuiTab> = Vec::new();
        for item in self.db.scan_prefix(b"tab:") {
            let (_, value) = item?;
            tabs.push(serde_json::from_slice(&value)?);
        }
        tabs.sort_by_key(|t| t.order);
        Ok(tabs)
    }

    pub fn default_layout(&self) -> Result<Vec<GuiTab>> {
        let existing = self.list_tabs()?;
        if !existing.is_empty() {
            return Ok(existing);
        }
        let defaults = [
            ("SWARM", "swarm_panel", "hex", 0u32),
            ("CORTEX", "cortex_panel", "brain", 1),
            ("VAULT", "vault_panel", "lock", 2),
            ("METRICS", "metrics_panel", "pulse", 3),
            ("DREAM", "dream_panel", "moon", 4),
        ];
        let mut tabs = Vec::new();
        for (label, panel, icon, order) in defaults {
            tabs.push(self.add_tab(label, panel, icon, order)?);
        }
        Ok(tabs)
    }

    pub fn snapshot(&self) -> Result<serde_json::Value> {
        let tabs = self.list_tabs()?;
        Ok(serde_json::json!({
            "tab_count": tabs.len(),
            "tabs": tabs,
        }))
    }
}
