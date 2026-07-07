// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use rand::Rng;
use sha2::{Digest, Sha256};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Probabilistic membership filter with configurable false-positive rate.
pub struct QuantumBloom {
    bits: Vec<bool>,
    hash_count: usize,
    item_count: usize,
    capacity: usize,
}

impl QuantumBloom {
    pub fn new(expected_items: usize, false_positive_rate: f64) -> Self {
        let m = Self::optimal_bits(expected_items, false_positive_rate);
        let k = Self::optimal_hashes(m, expected_items);
        QuantumBloom {
            bits: vec![false; m],
            hash_count: k,
            item_count: 0,
            capacity: expected_items,
        }
    }

    fn optimal_bits(n: usize, p: f64) -> usize {
        let n = n.max(1) as f64;
        let p = p.clamp(0.0001, 0.5);
        (-(n * p.ln()) / (2.0_f64.ln().powi(2))).ceil() as usize
    }

    fn optimal_hashes(m: usize, n: usize) -> usize {
        let m = m.max(1) as f64;
        let n = n.max(1) as f64;
        ((m / n) * 2.0_f64.ln()).ceil() as usize
    }

    fn hash_indices(&self, item: &[u8]) -> Vec<usize> {
        let mut indices = Vec::with_capacity(self.hash_count);
        for i in 0..self.hash_count {
            let mut hasher = Sha256::new();
            hasher.update(item);
            hasher.update([i as u8]);
            let digest = hasher.finalize();
            let idx =
                u64::from_le_bytes(digest[0..8].try_into().unwrap()) as usize % self.bits.len();
            indices.push(idx);
        }
        indices
    }

    pub fn insert(&mut self, item: &[u8]) {
        for idx in self.hash_indices(item) {
            self.bits[idx] = true;
        }
        self.item_count += 1;
    }

    pub fn contains(&self, item: &[u8]) -> bool {
        self.hash_indices(item).iter().all(|&idx| self.bits[idx])
    }

    pub fn fill_rate(&self) -> f64 {
        let set = self.bits.iter().filter(|&&b| b).count();
        set as f64 / self.bits.len().max(1) as f64
    }

    pub fn estimated_false_positive_rate(&self) -> f64 {
        let p = self.fill_rate();
        p.powi(self.hash_count as i32)
    }

    pub fn stats(&self) -> serde_json::Value {
        serde_json::json!({
            "bits": self.bits.len(),
            "hash_count": self.hash_count,
            "item_count": self.item_count,
            "capacity": self.capacity,
            "fill_rate": self.fill_rate(),
            "estimated_fpr": self.estimated_false_positive_rate(),
        })
    }
}

/// Quick non-crypto hash for dedup keys alongside bloom checks.
pub fn fingerprint(item: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    item.hash(&mut hasher);
    hasher.finish()
}

pub fn random_salt() -> [u8; 16] {
    let mut rng = rand::thread_rng();
    let mut salt = [0u8; 16];
    rng.fill(&mut salt);
    salt
}
