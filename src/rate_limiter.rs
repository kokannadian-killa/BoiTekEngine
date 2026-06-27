//! Per-peer token-bucket rate limiter for WebSocket and CLI ingress (CP-D4).

use serde_json::json;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub struct RateLimiterConfig {
    pub per_sec: u32,
    pub burst: u32,
}

impl Default for RateLimiterConfig {
    fn default() -> Self {
        Self {
            per_sec: env_u32("BIOTEKENGINE_WS_RATE_LIMIT_PER_SEC", 10),
            burst: env_u32("BIOTEKENGINE_WS_RATE_BURST", 20),
        }
    }
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[derive(Debug, Clone)]
pub struct RateLimitExceeded {
    pub retry_after_ms: u64,
}

impl RateLimitExceeded {
    pub fn ws_json(&self) -> String {
        json!({
            "status": "error",
            "message": "rate limited",
            "retry_after_ms": self.retry_after_ms,
        })
        .to_string()
    }
}

#[derive(Debug)]
struct Bucket {
    tokens: f64,
    last_refill: Instant,
}

pub struct RateLimiter {
    config: RateLimiterConfig,
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl RateLimiter {
    pub fn new(config: RateLimiterConfig) -> Self {
        Self {
            config,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(RateLimiterConfig::default())
    }

    /// Consume one token for `peer_key`. Returns retry hint when over limit.
    pub async fn check(&self, peer_key: &str) -> Result<(), RateLimitExceeded> {
        let mut buckets = self.buckets.lock().await;
        let now = Instant::now();
        let per_sec = self.config.per_sec.max(1) as f64;
        let burst = self.config.burst.max(1) as f64;

        let bucket = buckets
            .entry(peer_key.to_string())
            .or_insert_with(|| Bucket {
                tokens: burst,
                last_refill: now,
            });

        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        if elapsed > 0.0 {
            bucket.tokens = (bucket.tokens + elapsed * per_sec).min(burst);
            bucket.last_refill = now;
        }

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            let deficit = 1.0 - bucket.tokens;
            let retry_after_ms = ((deficit / per_sec) * 1000.0).ceil() as u64;
            Err(RateLimitExceeded {
                retry_after_ms: retry_after_ms.max(1),
            })
        }
    }

    pub fn config(&self) -> &RateLimiterConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn allows_burst_then_limits() {
        let limiter = RateLimiter::new(RateLimiterConfig {
            per_sec: 10,
            burst: 3,
        });

        for _ in 0..3 {
            assert!(limiter.check("peer-a").await.is_ok());
        }
        let err = limiter.check("peer-a").await.unwrap_err();
        assert!(err.retry_after_ms >= 1);
        assert!(err.ws_json().contains("rate limited"));
    }

    #[tokio::test]
    async fn peers_are_isolated() {
        let limiter = RateLimiter::new(RateLimiterConfig {
            per_sec: 1,
            burst: 1,
        });

        assert!(limiter.check("peer-a").await.is_ok());
        assert!(limiter.check("peer-b").await.is_ok());
        assert!(limiter.check("peer-a").await.is_err());
        assert!(limiter.check("peer-b").await.is_err());
    }

    #[tokio::test]
    async fn refills_after_delay() {
        let limiter = RateLimiter::new(RateLimiterConfig {
            per_sec: 100,
            burst: 1,
        });

        assert!(limiter.check("peer").await.is_ok());
        assert!(limiter.check("peer").await.is_err());
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(limiter.check("peer").await.is_ok());
    }
}
