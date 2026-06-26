use crate::config::Config;
use tokio::sync::broadcast;

pub struct AetherCore {
    bus: broadcast::Sender<String>,
}

impl AetherCore {
    pub fn new(_config: &Config) -> Self {
        let (tx, _rx) = broadcast::channel(1024);
        AetherCore { bus: tx }
    }
    pub fn broadcast(&self, msg: &str) {
        let _ = self.bus.send(msg.to_string());
    }
    pub fn get_bus(&self) -> broadcast::Sender<String> {
        self.bus.clone()
    }
}
