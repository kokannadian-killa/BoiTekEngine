use crate::config::Config;

pub struct GenesisKernel {
    healthy: bool,
}

impl GenesisKernel {
    pub fn new(_config: &Config) -> Self {
        GenesisKernel { healthy: true }
    }
    pub fn initialize_scope(&mut self, _scope: &str) {}
    pub fn is_healthy(&self) -> bool {
        self.healthy
    }
}
