use crate::config::SwarmConfig;
use tokio::sync::broadcast;

pub mod scribe;

pub struct SwarmController;

impl SwarmController {
    pub async fn new(
        _config: &SwarmConfig,
        _bus: broadcast::Sender<String>,
    ) -> anyhow::Result<Self> {
        Ok(SwarmController)
    }
    pub fn active_count(&self) -> usize {
        0
    }
    pub fn pending_count(&self) -> usize {
        0
    }
}
