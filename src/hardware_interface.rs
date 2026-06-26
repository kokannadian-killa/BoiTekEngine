use crate::config::Config;

pub struct HardwareInterface {
    config: Config,
}

impl HardwareInterface {
    pub fn new(config: &Config) -> Self { HardwareInterface { config: config.clone() } }
}
