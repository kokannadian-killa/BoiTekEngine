// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use walkdir::WalkDir;

const MODELS_SUBDIR: &str = ".biotekengine/models";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GgufModel {
    pub id: Uuid,
    pub name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub sha256: String,
    pub registered_at: DateTime<Utc>,
}

/// Registry for GGUF models under ~/.biotekengine/models/ (or custom root).
pub struct ModelRegistry {
    root: PathBuf,
    models: Vec<GgufModel>,
}

impl ModelRegistry {
    pub fn new(home: Option<&Path>) -> Result<Self> {
        let root = home
            .map(Path::to_path_buf)
            .unwrap_or_else(|| dirs_fallback())
            .join(MODELS_SUBDIR);
        std::fs::create_dir_all(&root)?;
        let mut reg = ModelRegistry {
            root,
            models: Vec::new(),
        };
        reg.scan()?;
        Ok(reg)
    }

    pub fn scan(&mut self) -> Result<usize> {
        self.models.clear();
        if !self.root.exists() {
            return Ok(0);
        }
        for entry in WalkDir::new(&self.root).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("gguf") {
                let meta = std::fs::metadata(path)?;
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                let sha256 = Self::hash_file(path)?;
                self.models.push(GgufModel {
                    id: Uuid::new_v4(),
                    name,
                    path: path.to_path_buf(),
                    size_bytes: meta.len(),
                    sha256,
                    registered_at: Utc::now(),
                });
            }
        }
        Ok(self.models.len())
    }

    pub fn register(&mut self, src: &Path) -> Result<GgufModel> {
        if src.extension().and_then(|e| e.to_str()) != Some("gguf") {
            anyhow::bail!("not a GGUF file: {}", src.display());
        }
        let name = src
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("model.gguf");
        let dest = self.root.join(name);
        std::fs::copy(src, &dest)?;
        let meta = std::fs::metadata(&dest)?;
        let sha256 = Self::hash_file(&dest)?;
        let model = GgufModel {
            id: Uuid::new_v4(),
            name: dest
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("model")
                .to_string(),
            path: dest,
            size_bytes: meta.len(),
            sha256,
            registered_at: Utc::now(),
        };
        self.models.push(model.clone());
        Ok(model)
    }

    pub fn list(&self) -> &[GgufModel] {
        &self.models
    }

    pub fn find_by_name(&self, name: &str) -> Option<&GgufModel> {
        self.models.iter().find(|m| m.name == name)
    }

    pub fn root_path(&self) -> &Path {
        &self.root
    }

    fn hash_file(path: &Path) -> Result<String> {
        let data = std::fs::read(path)?;
        let hash = Sha256::digest(&data);
        Ok(format!("{:x}", hash))
    }
}

fn dirs_fallback() -> PathBuf {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}
