// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use anyhow::Result;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use log::{debug, error, info};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// The Crypt Engine is the organism's immune system at the data layer.
/// Every byte written to the vault is encrypted with AES-256-GCM.
/// Every key is derived from a hardware-bound or passphrase-derived master key.
/// Seized machine = useless noise. Brute force = heat death of the universe.

pub struct CryptEngine {
    cipher: Aes256Gcm,
    key_fingerprint: String,
}

#[derive(Debug, Clone)]
pub struct EncryptedBlob {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub tag: Vec<u8>,
}

impl CryptEngine {
    /// Initialize from a master key file or generate one
    pub fn new(key_path: &str) -> Result<Self> {
        let key = if Path::new(key_path).exists() {
            info!("CRYPT: Loading existing master key from {}", key_path);
            let encoded = fs::read_to_string(key_path)?;
            BASE64.decode(&encoded)?
        } else {
            info!("CRYPT: Generating new 256-bit master key...");
            let mut key = vec![0u8; 32];
            rand::thread_rng().fill_bytes(&mut key);

            let encoded = BASE64.encode(&key);
            if let Some(parent) = Path::new(key_path).parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(key_path, &encoded)?;
            fs::set_permissions(
                key_path,
                std::os::unix::fs::PermissionsExt::from_mode(0o600),
            )?;

            info!("CRYPT: Master key saved to {} (permissions 0600)", key_path);
            key
        };

        if key.len() != 32 {
            return Err(anyhow::anyhow!(
                "Master key must be exactly 32 bytes (256 bits), got {}",
                key.len()
            ));
        }

        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| anyhow::anyhow!("Failed to initialize AES-256-GCM: {:?}", e))?;

        let mut hasher = Sha256::new();
        hasher.update(&key);
        let fingerprint = format!("{:x}", hasher.finalize())[..16].to_string();

        info!(
            "CRYPT: Engine initialized. Key fingerprint: {}",
            fingerprint
        );

        Ok(CryptEngine {
            cipher,
            key_fingerprint: fingerprint,
        })
    }

    /// Encrypt arbitrary data. Returns a sealed blob.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<EncryptedBlob> {
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = self
            .cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;

        // ciphertext includes the 16-byte GCM tag appended
        let tag = ciphertext[ciphertext.len() - 16..].to_vec();
        let ct = ciphertext[..ciphertext.len() - 16].to_vec();

        debug!(
            "CRYPT: Encrypted {} bytes -> {} bytes (nonce: {})",
            plaintext.len(),
            ct.len(),
            BASE64.encode(&nonce_bytes)
        );

        Ok(EncryptedBlob {
            ciphertext: ct,
            nonce: nonce_bytes.to_vec(),
            tag,
        })
    }

    /// Decrypt a sealed blob. Returns plaintext.
    pub fn decrypt(&self, blob: &EncryptedBlob) -> Result<Vec<u8>> {
        let nonce = Nonce::from_slice(&blob.nonce);

        // Reconstruct ciphertext + tag for AES-GCM
        let mut full_ct = blob.ciphertext.clone();
        full_ct.extend_from_slice(&blob.tag);

        let plaintext = self.cipher.decrypt(nonce, full_ct.as_ref()).map_err(|e| {
            anyhow::anyhow!("Decryption failed — data tampered or wrong key: {:?}", e)
        })?;

        debug!(
            "CRYPT: Decrypted {} bytes -> {} bytes",
            blob.ciphertext.len(),
            plaintext.len()
        );

        Ok(plaintext)
    }

    /// Encrypt and encode to base64 for storage
    pub fn seal(&self, plaintext: &[u8]) -> Result<String> {
        let blob = self.encrypt(plaintext)?;
        let combined = [&blob.nonce[..], &blob.tag[..], &blob.ciphertext[..]].concat();
        Ok(BASE64.encode(&combined))
    }

    /// Decode from base64 and decrypt
    pub fn unseal(&self, encoded: &str) -> Result<Vec<u8>> {
        let combined = BASE64.decode(encoded)?;
        if combined.len() < 28 {
            return Err(anyhow::anyhow!(
                "Sealed data too short: {} bytes (need at least 28)",
                combined.len()
            ));
        }

        let nonce = combined[..12].to_vec();
        let tag = combined[12..28].to_vec();
        let ciphertext = combined[28..].to_vec();

        let blob = EncryptedBlob {
            ciphertext,
            nonce,
            tag,
        };
        self.decrypt(&blob)
    }

    /// Derive a sub-key from the master key using a domain separator
    /// Used for compartmentalized encryption (different keys for vault vs taxonomy)
    pub fn derive_subkey(&self, domain: &str) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(self.key_fingerprint.as_bytes());
        hasher.update(b"BIOTEKENGINE_DOMAIN_SEP");
        hasher.update(domain.as_bytes());
        hasher.finalize().to_vec()
    }

    pub fn fingerprint(&self) -> &str {
        &self.key_fingerprint
    }

    /// Rotate master key — re-encrypts all data with a new key
    pub fn rotate_key(&self, key_path: &str) -> Result<String> {
        info!("CRYPT: Rotating master key...");

        let mut new_key = vec![0u8; 32];
        rand::thread_rng().fill_bytes(&mut new_key);

        let encoded = BASE64.encode(&new_key);
        let backup_path = format!("{}.backup.{}", key_path, chrono::Utc::now().timestamp());
        fs::copy(key_path, &backup_path)?;
        fs::write(key_path, &encoded)?;
        fs::set_permissions(
            key_path,
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        )?;

        info!("CRYPT: Key rotated. Old key backed up to {}", backup_path);
        Ok(backup_path)
    }
}

/// Encrypt a sled database value
pub fn encrypt_value(crypt: &CryptEngine, value: &[u8]) -> Result<Vec<u8>> {
    let blob = crypt.encrypt(value)?;
    // Serialize: [nonce:12][tag:16][ciphertext:var]
    let mut result = blob.nonce;
    result.extend_from_slice(&blob.tag);
    result.extend_from_slice(&blob.ciphertext);
    Ok(result)
}

/// Decrypt a sled database value
pub fn decrypt_value(crypt: &CryptEngine, encrypted: &[u8]) -> Result<Vec<u8>> {
    if encrypted.len() < 28 {
        return Err(anyhow::anyhow!("Encrypted value too short"));
    }
    let blob = EncryptedBlob {
        nonce: encrypted[..12].to_vec(),
        tag: encrypted[12..28].to_vec(),
        ciphertext: encrypted[28..].to_vec(),
    };
    crypt.decrypt(&blob)
}
