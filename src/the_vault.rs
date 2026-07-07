use anyhow::Result;
use chrono::Utc;
use sled::Db;

pub struct TheVault {
    db: Db,
}

impl TheVault {
    pub fn new(_key_path: &str, data_dir: &str) -> Result<Self> {
        let path = std::path::Path::new(data_dir).join("vault");
        std::fs::create_dir_all(&path)?;
        let db = sled::open(path)?;
        Ok(TheVault { db })
    }
    pub async fn audit(&self, actor: &str, action: &str, details: &str) -> Result<()> {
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
    pub async fn entry_count(&self) -> Result<usize> {
        Ok(self.db.iter().count())
    }
}
