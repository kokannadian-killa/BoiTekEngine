// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use serde::{Deserialize, Serialize};

/// 3^n wave scaling for HoloSwarm deployment tiers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmScaler {
    pub base: u32,
    pub max_tier: u32,
    pub current_tier: u32,
}

impl SwarmScaler {
    pub fn new(max_tier: u32) -> Self {
        SwarmScaler {
            base: 3,
            max_tier,
            current_tier: 0,
        }
    }

    /// Peer count at tier n: 3^n.
    pub fn wave_size(tier: u32) -> u64 {
        3u64.pow(tier)
    }

    pub fn current_wave_size(&self) -> u64 {
        Self::wave_size(self.current_tier)
    }

    pub fn advance_tier(&mut self) -> u64 {
        if self.current_tier < self.max_tier {
            self.current_tier += 1;
        }
        self.current_wave_size()
    }

    pub fn retreat_tier(&mut self) -> u64 {
        self.current_tier = self.current_tier.saturating_sub(1);
        self.current_wave_size()
    }

    /// Build wave plan from tier 0 through max_tier.
    pub fn wave_plan(&self) -> Vec<(u32, u64)> {
        (0..=self.max_tier)
            .map(|t| (t, Self::wave_size(t)))
            .collect()
    }

    /// Total peers across all waves up to current tier (sum of 3^0..3^n).
    pub fn cumulative_peers(&self) -> u64 {
        (0..=self.current_tier).map(Self::wave_size).sum()
    }

    pub fn tier_for_peer_count(target: u64) -> u32 {
        let mut tier = 0u32;
        let mut total = 0u64;
        while total < target {
            tier += 1;
            total += Self::wave_size(tier);
            if tier > 32 {
                break;
            }
        }
        tier
    }
}
