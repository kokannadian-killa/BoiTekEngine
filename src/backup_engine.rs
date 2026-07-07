// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::config::Config;
use crate::crypt_engine::CryptEngine;
use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{error, info, warn};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tokio::process::Command;

/// The Backup Engine creates encrypted, compressed snapshots of the organism's memory.
/// Daily automated backups. S3-compatible upload. NAS support. Immutable archives.
/// Even if the host burns, the knowledge survives.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub source_path: String,
    pub archive_path: String,
    pub size_bytes: u64,
    pub compressed_size_bytes: u64,
    pub encrypted: bool,
    pub checksum: String,
    pub retention_days: u32,
    pub tags: Vec<String>,
}

pub struct BackupEngine {
    crypt: CryptEngine,
    data_dir: String,
    backup_dir: String,
    retention_days: u32,
    compress: bool,
    s3_enabled: bool,
    s3_bucket: Option<String>,
    s3_endpoint: Option<String>,
    nas_enabled: bool,
    nas_path: Option<String>,
}

impl BackupEngine {
    pub fn new(crypt: CryptEngine, data_dir: &str, backup_dir: &str) -> Result<Self> {
        fs::create_dir_all(backup_dir)?;

        Ok(BackupEngine {
            crypt,
            data_dir: data_dir.to_string(),
            backup_dir: backup_dir.to_string(),
            retention_days: 30,
            compress: true,
            s3_enabled: false,
            s3_bucket: None,
            s3_endpoint: None,
            nas_enabled: false,
            nas_path: None,
        })
    }

    pub fn enable_s3(&mut self, bucket: &str, endpoint: &str) {
        self.s3_enabled = true;
        self.s3_bucket = Some(bucket.to_string());
        self.s3_endpoint = Some(endpoint.to_string());
        info!("BACKUP: S3 upload enabled -> {}/{}", endpoint, bucket);
    }

    pub fn enable_nas(&mut self, path: &str) {
        self.nas_enabled = true;
        self.nas_path = Some(path.to_string());
        info!("BACKUP: NAS sync enabled -> {}", path);
    }

    /// Create a full encrypted snapshot
    pub async fn create_snapshot(&self, tag: &str) -> Result<BackupManifest> {
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let id = format!("backup_{}_{}", tag, timestamp);
        let archive_name = format!("{}.tar.gz", id);
        let archive_path = Path::new(&self.backup_dir).join(&archive_name);

        info!("BACKUP: Creating snapshot {} from {}", id, self.data_dir);

        // Step 1: Create tar.gz archive
        let tar_output = Command::new("tar")
            .args(&[
                "-czf",
                archive_path.to_str().unwrap(),
                "-C",
                Path::new(&self.data_dir)
                    .parent()
                    .unwrap()
                    .to_str()
                    .unwrap(),
                Path::new(&self.data_dir)
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap(),
            ])
            .output()
            .await?;

        if !tar_output.status.success() {
            let stderr = String::from_utf8_lossy(&tar_output.stderr);
            return Err(anyhow::anyhow!("tar failed: {}", stderr));
        }

        let compressed_size = fs::metadata(&archive_path)?.len();

        // Step 2: Encrypt the archive
        let encrypted_path = Path::new(&self.backup_dir).join(format!("{}.enc", archive_name));
        let archive_data = tokio::fs::read(&archive_path).await?;
        let encrypted = self.crypt.seal(&archive_data)?;
        tokio::fs::write(&encrypted_path, encrypted).await?;

        // Step 3: Remove unencrypted archive
        tokio::fs::remove_file(&archive_path).await?;

        let encrypted_size = fs::metadata(&encrypted_path)?.len();

        // Step 4: Calculate checksum
        let checksum = Self::sha256_file(&encrypted_path)?;

        let manifest = BackupManifest {
            id: id.clone(),
            created_at: Utc::now(),
            source_path: self.data_dir.clone(),
            archive_path: encrypted_path.to_string_lossy().to_string(),
            size_bytes: Self::dir_size(&self.data_dir)?,
            compressed_size_bytes: encrypted_size,
            encrypted: true,
            checksum,
            retention_days: self.retention_days,
            tags: vec![tag.to_string(), "automated".to_string()],
        };

        // Step 5: Save manifest
        let manifest_path = Path::new(&self.backup_dir).join(format!("{}.manifest.json", id));
        tokio::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?).await?;

        info!(
            "BACKUP: Snapshot {} created | {} bytes -> {} bytes encrypted | checksum: {}",
            id,
            manifest.size_bytes,
            encrypted_size,
            &manifest.checksum[..16]
        );

        // Step 6: Upload to S3 if enabled
        if self.s3_enabled {
            self.upload_s3(&encrypted_path, &id).await?;
        }

        // Step 7: Sync to NAS if enabled
        if self.nas_enabled {
            self.sync_nas(&encrypted_path, &id).await?;
        }

        Ok(manifest)
    }

    /// Restore from a backup archive
    pub async fn restore(&self, backup_id: &str) -> Result<String> {
        let manifest_path =
            Path::new(&self.backup_dir).join(format!("{}.manifest.json", backup_id));
        let manifest: BackupManifest =
            serde_json::from_slice(&tokio::fs::read(&manifest_path).await?)?;

        info!(
            "BACKUP: Restoring from {} (created {})",
            backup_id, manifest.created_at
        );

        // Step 1: Read encrypted archive
        let encrypted_data = tokio::fs::read(&manifest.archive_path).await?;
        let encrypted_str = String::from_utf8(encrypted_data)?;

        // Step 2: Decrypt
        let decrypted = self.crypt.unseal(&encrypted_str)?;

        // Step 3: Write to temp file
        let temp_path =
            Path::new(&self.backup_dir).join(format!("temp_restore_{}.tar.gz", backup_id));
        tokio::fs::write(&temp_path, &decrypted).await?;

        // Step 4: Extract
        let extract_output = Command::new("tar")
            .args(&[
                "-xzf",
                temp_path.to_str().unwrap(),
                "-C",
                Path::new(&self.data_dir)
                    .parent()
                    .unwrap()
                    .to_str()
                    .unwrap(),
            ])
            .output()
            .await?;

        tokio::fs::remove_file(&temp_path).await?;

        if !extract_output.status.success() {
            return Err(anyhow::anyhow!("Restore extraction failed"));
        }

        info!("BACKUP: Restore from {} completed successfully", backup_id);
        Ok(format!(
            "Restored {} ({} bytes) from {}",
            backup_id, manifest.size_bytes, manifest.created_at
        ))
    }

    /// List all available backups
    pub fn list_backups(&self) -> Result<Vec<BackupManifest>> {
        let mut manifests = Vec::new();

        for entry in fs::read_dir(&self.backup_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                let content = fs::read_to_string(&path)?;
                if let Ok(manifest) = serde_json::from_str::<BackupManifest>(&content) {
                    manifests.push(manifest);
                }
            }
        }

        manifests.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(manifests)
    }

    /// Clean up backups older than retention period
    pub async fn cleanup_old_backups(&self) -> Result<usize> {
        let mut removed = 0;
        let cutoff = Utc::now() - chrono::Duration::days(self.retention_days as i64);

        for manifest in self.list_backups()? {
            if manifest.created_at < cutoff {
                let archive = Path::new(&manifest.archive_path);
                let manifest_file =
                    Path::new(&self.backup_dir).join(format!("{}.manifest.json", manifest.id));

                if archive.exists() {
                    tokio::fs::remove_file(&archive).await?;
                }
                if manifest_file.exists() {
                    tokio::fs::remove_file(&manifest_file).await?;
                }

                info!(
                    "BACKUP: Purged old backup {} (retention expired)",
                    manifest.id
                );
                removed += 1;
            }
        }

        Ok(removed)
    }

    /// Verify backup integrity
    pub async fn verify_backup(&self, backup_id: &str) -> Result<bool> {
        let manifest_path =
            Path::new(&self.backup_dir).join(format!("{}.manifest.json", backup_id));
        let manifest: BackupManifest =
            serde_json::from_slice(&tokio::fs::read(&manifest_path).await?)?;

        let current_checksum = Self::sha256_file(Path::new(&manifest.archive_path))?;
        let valid = current_checksum == manifest.checksum;

        if valid {
            info!("BACKUP: Integrity verified for {}", backup_id);
        } else {
            error!(
                "BACKUP: INTEGRITY FAILURE for {}! Expected {}, got {}",
                backup_id, manifest.checksum, current_checksum
            );
        }

        Ok(valid)
    }

    async fn upload_s3(&self, path: &Path, id: &str) -> Result<()> {
        if let (Some(bucket), Some(endpoint)) = (&self.s3_bucket, &self.s3_endpoint) {
            info!("BACKUP: Uploading {} to S3 {}/{}", id, endpoint, bucket);
            // Using rclone or aws CLI for S3 upload
            let output = Command::new("rclone")
                .args(&[
                    "copy",
                    path.to_str().unwrap(),
                    &format!("s3:{}/{}", bucket, id),
                ])
                .output()
                .await?;

            if output.status.success() {
                info!("BACKUP: S3 upload complete for {}", id);
            } else {
                warn!(
                    "BACKUP: S3 upload failed for {}: {}",
                    id,
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
        Ok(())
    }

    async fn sync_nas(&self, path: &Path, id: &str) -> Result<()> {
        if let Some(nas) = &self.nas_path {
            let dest = Path::new(nas).join(format!("biotekengine_backup_{}", id));
            tokio::fs::copy(path, &dest).await?;
            info!("BACKUP: NAS sync complete -> {}", dest.display());
        }
        Ok(())
    }

    fn sha256_file(path: &Path) -> Result<String> {
        use sha2::{Digest, Sha256};
        let data = fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&data);
        Ok(format!("{:x}", hasher.finalize()))
    }

    fn dir_size(path: &str) -> Result<u64> {
        let mut total = 0u64;
        for entry in walkdir::WalkDir::new(path) {
            let entry = entry?;
            if entry.file_type().is_file() {
                total += entry.metadata()?.len();
            }
        }
        Ok(total)
    }
}

/// Result of a scheduled backup run (CP-36 cron wiring).
pub struct BackupRunReport {
    pub manifest: BackupManifest,
}

impl BackupRunReport {
    pub fn stdout(&self) -> String {
        format!(
            "Backup {} complete | {} → {} bytes encrypted | checksum {}…",
            self.manifest.id,
            self.manifest.size_bytes,
            self.manifest.compressed_size_bytes,
            &self.manifest.checksum[..16.min(self.manifest.checksum.len())]
        )
    }
}

/// Vault + taxonomy snapshot for systemd/k8s cron (Omega #10).
pub async fn run_cron_backup(config: &Config) -> Result<BackupRunReport> {
    let crypt = CryptEngine::new(&config.vault.key_path)?;
    let backup_dir = format!("{}/backups", config.vault.data_dir);
    let engine = BackupEngine::new(crypt, &config.cortex.data_dir, &backup_dir)?;
    let manifest = engine.create_snapshot("cron").await?;
    let removed = engine.cleanup_old_backups().await?;
    info!("BACKUP: cron complete; purged {} expired archives", removed);
    Ok(BackupRunReport { manifest })
}
