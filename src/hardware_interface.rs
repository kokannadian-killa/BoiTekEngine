//! Unified hardware stub API for lab device testing (CP-47).
//!
//! Platforms: Zebra (ADB), Android (ADB), iOS (simctl/ideviceinfo).
//! Set `BIOTEKENGINE_HARDWARE_EMULATOR=1` for dry-run simulated devices.

use crate::config::Config;
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum HardwarePlatform {
    Zebra,
    Android,
    Ios,
}

impl HardwarePlatform {
    pub fn as_task_type(&self) -> &'static str {
        match self {
            Self::Zebra => "zebra",
            Self::Android => "adb",
            Self::Ios => "ios",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Zebra => "Zebra TC53/TC72",
            Self::Android => "Android (ADB)",
            Self::Ios => "iOS (simctl/idevice)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProbeRequest {
    pub platform: HardwarePlatform,
    pub target: String,
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProbeResult {
    pub platform: HardwarePlatform,
    pub success: bool,
    pub emulator: bool,
    pub stdout: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformStatus {
    pub platform: HardwarePlatform,
    pub tool_available: bool,
    pub device_detected: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareStatus {
    pub emulator_mode: bool,
    pub platforms: Vec<PlatformStatus>,
}

pub struct HardwareInterface {
    data_dir: String,
    emulator_mode: bool,
}

impl HardwareInterface {
    pub fn new(config: &Config) -> Self {
        let emulator_mode = std::env::var("BIOTEKENGINE_HARDWARE_EMULATOR")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        Self::with_emulator_mode(config, emulator_mode)
    }

    #[cfg(test)]
    pub fn new_with_emulator(config: &Config, emulator_mode: bool) -> Self {
        Self::with_emulator_mode(config, emulator_mode)
    }

    fn with_emulator_mode(config: &Config, emulator_mode: bool) -> Self {
        HardwareInterface {
            data_dir: config.cortex.data_dir.clone(),
            emulator_mode,
        }
    }

    pub fn emulator_mode(&self) -> bool {
        self.emulator_mode
    }

    pub fn capabilities(&self) -> Vec<HardwarePlatform> {
        vec![
            HardwarePlatform::Zebra,
            HardwarePlatform::Android,
            HardwarePlatform::Ios,
        ]
    }

    pub fn build_probe(
        &self,
        platform: HardwarePlatform,
        target: &str,
        payload: &str,
    ) -> HardwareProbeRequest {
        HardwareProbeRequest {
            platform,
            target: target.to_string(),
            payload: if payload.is_empty() {
                default_payload(platform)
            } else {
                payload.to_string()
            },
        }
    }

    pub async fn status(&self) -> HardwareStatus {
        let mut platforms = Vec::new();
        for platform in self.capabilities() {
            platforms.push(self.platform_status(platform).await);
        }
        HardwareStatus {
            emulator_mode: self.emulator_mode,
            platforms,
        }
    }

    pub async fn probe_zebra(&self, target: &str) -> HardwareProbeResult {
        self.run_probe(HardwarePlatform::Zebra, target, "scan")
            .await
    }

    pub async fn probe_android(&self, target: &str, payload: &str) -> HardwareProbeResult {
        self.run_probe(
            HardwarePlatform::Android,
            target,
            if payload.is_empty() {
                "devices"
            } else {
                payload
            },
        )
        .await
    }

    pub async fn probe_ios(&self, target: &str) -> HardwareProbeResult {
        self.run_probe(HardwarePlatform::Ios, target, "list").await
    }

    pub async fn format_status_cli(&self) -> String {
        let status = self.status().await;
        let mut lines = vec![format!(
            "[HARDWARE] emulator={} data_dir={}",
            status.emulator_mode, self.data_dir
        )];
        for p in &status.platforms {
            lines.push(format!(
                "  {} | tool={} device={} | {}",
                p.platform.label(),
                if p.tool_available { "OK" } else { "MISSING" },
                if p.device_detected { "YES" } else { "NO" },
                p.detail
            ));
        }
        lines.join("\n")
    }

    async fn run_probe(
        &self,
        platform: HardwarePlatform,
        target: &str,
        payload: &str,
    ) -> HardwareProbeResult {
        if self.emulator_mode {
            return HardwareProbeResult {
                platform,
                success: true,
                emulator: true,
                stdout: emulator_stdout(platform, target),
                detail: "Emulator hook active (BIOTEKENGINE_HARDWARE_EMULATOR)".to_string(),
            };
        }

        match platform {
            HardwarePlatform::Zebra => self.probe_zebra_live(target).await,
            HardwarePlatform::Android => self.probe_android_live(target, payload).await,
            HardwarePlatform::Ios => self.probe_ios_live(target).await,
        }
    }

    async fn platform_status(&self, platform: HardwarePlatform) -> PlatformStatus {
        if self.emulator_mode {
            return PlatformStatus {
                platform,
                tool_available: true,
                device_detected: true,
                detail: "Emulator stub — simulated device present".to_string(),
            };
        }

        match platform {
            HardwarePlatform::Zebra | HardwarePlatform::Android => {
                let tool_ok = command_exists("adb").await;
                let device = if tool_ok {
                    adb_has_device().await
                } else {
                    false
                };
                PlatformStatus {
                    platform,
                    tool_available: tool_ok,
                    device_detected: device,
                    detail: if tool_ok {
                        if device {
                            "adb reachable with at least one device".to_string()
                        } else {
                            "adb installed — no authorized device".to_string()
                        }
                    } else {
                        "Install Android SDK platform-tools (adb)".to_string()
                    },
                }
            }
            HardwarePlatform::Ios => {
                let sim_ok = command_exists("xcrun").await;
                let idev_ok = command_exists("ideviceinfo").await;
                let sim_device = if sim_ok {
                    sim_has_device().await
                } else {
                    false
                };
                let phys_device = idev_ok && idevice_connected().await;
                PlatformStatus {
                    platform,
                    tool_available: sim_ok || idev_ok,
                    device_detected: sim_device || phys_device,
                    detail: format!(
                        "simctl={} ideviceinfo={} simulators={} physical={}",
                        sim_ok, idev_ok, sim_device, phys_device
                    ),
                }
            }
        }
    }

    async fn probe_zebra_live(&self, target: &str) -> HardwareProbeResult {
        let status = self.platform_status(HardwarePlatform::Zebra).await;
        if !status.tool_available {
            return HardwareProbeResult {
                platform: HardwarePlatform::Zebra,
                success: false,
                emulator: false,
                stdout: String::new(),
                detail: status.detail,
            };
        }

        let output = Command::new("adb")
            .args(["shell", "getprop", "ro.product.manufacturer"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await;

        match output {
            Ok(out) => {
                let manufacturer = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let is_zebra = manufacturer.to_lowercase().contains("zebra")
                    || manufacturer.to_lowercase().contains("symbol");
                HardwareProbeResult {
                    platform: HardwarePlatform::Zebra,
                    success: out.status.success(),
                    emulator: false,
                    stdout: format!("manufacturer={}\ntarget={}", manufacturer, target),
                    detail: if is_zebra {
                        format!("Zebra device detected: {}", manufacturer)
                    } else {
                        "ADB connected but no Zebra/Symbol manufacturer detected".to_string()
                    },
                }
            }
            Err(e) => HardwareProbeResult {
                platform: HardwarePlatform::Zebra,
                success: false,
                emulator: false,
                stdout: String::new(),
                detail: format!("ADB probe failed: {}", e),
            },
        }
    }

    async fn probe_android_live(&self, target: &str, payload: &str) -> HardwareProbeResult {
        let status = self.platform_status(HardwarePlatform::Android).await;
        if !status.tool_available {
            return HardwareProbeResult {
                platform: HardwarePlatform::Android,
                success: false,
                emulator: false,
                stdout: String::new(),
                detail: status.detail,
            };
        }

        let mut cmd = Command::new("adb");
        for arg in payload.split_whitespace() {
            cmd.arg(arg);
        }
        let output = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await;

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                HardwareProbeResult {
                    platform: HardwarePlatform::Android,
                    success: out.status.success(),
                    emulator: false,
                    stdout: format!("target={}\n{}", target, stdout),
                    detail: status.detail,
                }
            }
            Err(e) => HardwareProbeResult {
                platform: HardwarePlatform::Android,
                success: false,
                emulator: false,
                stdout: String::new(),
                detail: format!("ADB command failed: {}", e),
            },
        }
    }

    async fn probe_ios_live(&self, target: &str) -> HardwareProbeResult {
        let status = self.platform_status(HardwarePlatform::Ios).await;
        if !status.tool_available {
            return HardwareProbeResult {
                platform: HardwarePlatform::Ios,
                success: false,
                emulator: false,
                stdout: String::new(),
                detail: "Install Xcode (simctl) and/or libimobiledevice (ideviceinfo)".to_string(),
            };
        }

        let mut stdout = String::new();
        if command_exists("xcrun").await {
            if let Ok(out) = Command::new("xcrun")
                .args(["simctl", "list", "devices", "available"])
                .output()
                .await
            {
                stdout.push_str(&String::from_utf8_lossy(&out.stdout));
            }
        }
        if command_exists("ideviceinfo").await {
            if let Ok(out) = Command::new("ideviceinfo").output().await {
                stdout.push_str(&String::from_utf8_lossy(&out.stdout));
            }
        }

        HardwareProbeResult {
            platform: HardwarePlatform::Ios,
            success: status.device_detected,
            emulator: false,
            stdout: format!("target={}\n{}", target, stdout),
            detail: status.detail,
        }
    }
}

fn default_payload(platform: HardwarePlatform) -> String {
    match platform {
        HardwarePlatform::Zebra => "scan".to_string(),
        HardwarePlatform::Android => "devices".to_string(),
        HardwarePlatform::Ios => "list".to_string(),
    }
}

fn emulator_stdout(platform: HardwarePlatform, target: &str) -> String {
    match platform {
        HardwarePlatform::Zebra => format!(
            "=== ZEBRA EMULATOR ===\ntarget={}\nmanufacturer=Zebra Technologies\n",
            target
        ),
        HardwarePlatform::Android => format!(
            "=== ANDROID EMULATOR ===\ntarget={}\nemulator-5554\tdevice\n",
            target
        ),
        HardwarePlatform::Ios => format!(
            "=== iOS EMULATOR ===\ntarget={}\niPhone 15 Pro (simulated)\n",
            target
        ),
    }
}

async fn command_exists(bin: &str) -> bool {
    Command::new(bin)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .map(|s| s.success())
        .unwrap_or(false)
}

async fn adb_has_device() -> bool {
    Command::new("adb")
        .arg("devices")
        .output()
        .await
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .any(|l| l.contains('\t') && l.contains("device"))
        })
        .unwrap_or(false)
}

async fn sim_has_device() -> bool {
    Command::new("xcrun")
        .args(["simctl", "list", "devices", "available"])
        .output()
        .await
        .map(|out| {
            let text = String::from_utf8_lossy(&out.stdout);
            text.contains("iPhone") || text.contains("iPad")
        })
        .unwrap_or(false)
}

async fn idevice_connected() -> bool {
    Command::new("ideviceinfo")
        .output()
        .await
        .map(|out| out.status.success() && !out.stdout.is_empty())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AIConfig, Config, CortexConfig, GenesisConfig, SwarmConfig, VaultConfig};

    fn test_config() -> Config {
        Config {
            genesis: GenesisConfig {
                introspection_interval: 60,
            },
            cortex: CortexConfig {
                data_dir: "/tmp/biotekengine_hw_test".to_string(),
            },
            ai: AIConfig {
                ollama_url: "http://127.0.0.1:11434".to_string(),
                model_name: "test".to_string(),
                system_prompt: String::new(),
                timeout_secs: 30,
            },
            swarm: SwarmConfig {
                max_agents: 4,
                default_timeout: 60,
            },
            vault: VaultConfig {
                key_path: "/tmp/key".to_string(),
                data_dir: "/tmp/vault".to_string(),
            },
        }
    }

    static ENV_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn agent_debug_log(hypothesis_id: &str, location: &str, message: &str, data: &str) {
        // #region agent log
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/home/ko-terminal/Projects/BIOTEKENGINEversion1.2/biotekengine_unified/.cursor/debug-600ddd.log")
        {
            use std::io::Write;
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let _ = writeln!(
                f,
                r#"{{"sessionId":"600ddd","hypothesisId":"{hypothesis_id}","location":"{location}","message":"{message}","data":{data},"timestamp":{ts},"runId":"pre-fix"}}"#
            );
        }
        // #endregion
    }

    struct EnvGuard {
        key: &'static str,
        prev: Option<String>,
    }

    impl EnvGuard {
        fn set(key: &'static str, val: &str) -> Self {
            let _lock = ENV_TEST_LOCK.lock().expect("env test lock");
            let prev = std::env::var(key).ok();
            std::env::set_var(key, val);
            agent_debug_log(
                "B",
                "hardware_interface.rs:EnvGuard::set",
                "env var set under lock",
                &format!(
                    r#"{{"key":"{key}","val":"{val}","thread_id":"{:?}"}}"#,
                    std::thread::current().id()
                ),
            );
            drop(_lock);
            Self { key, prev }
        }

        fn clear(key: &'static str) -> Self {
            let _lock = ENV_TEST_LOCK.lock().expect("env test lock");
            let prev = std::env::var(key).ok();
            std::env::remove_var(key);
            agent_debug_log(
                "B",
                "hardware_interface.rs:EnvGuard::clear",
                "env var cleared under lock",
                &format!(
                    r#"{{"key":"{key}","thread_id":"{:?}"}}"#,
                    std::thread::current().id()
                ),
            );
            drop(_lock);
            Self { key, prev }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            let _lock = ENV_TEST_LOCK.lock().expect("env test lock");
            match &self.prev {
                Some(v) => std::env::set_var(self.key, v),
                None => std::env::remove_var(self.key),
            }
        }
    }

    #[test]
    fn platform_task_types_and_labels() {
        assert_eq!(HardwarePlatform::Zebra.as_task_type(), "zebra");
        assert_eq!(HardwarePlatform::Android.as_task_type(), "adb");
        assert_eq!(HardwarePlatform::Ios.as_task_type(), "ios");
        assert!(HardwarePlatform::Zebra.label().contains("Zebra"));
        assert!(HardwarePlatform::Android.label().contains("ADB"));
        assert!(HardwarePlatform::Ios.label().contains("iOS"));
    }

    #[test]
    fn emulator_mode_off_without_env() {
        let _guard = EnvGuard::clear("BIOTEKENGINE_HARDWARE_EMULATOR");
        let hw = HardwareInterface::new(&test_config());
        assert!(!hw.emulator_mode());
    }

    #[test]
    fn emulator_mode_on_for_one_and_true() {
        let _g1 = EnvGuard::set("BIOTEKENGINE_HARDWARE_EMULATOR", "1");
        assert!(HardwareInterface::new(&test_config()).emulator_mode());

        let _g2 = EnvGuard::set("BIOTEKENGINE_HARDWARE_EMULATOR", "TRUE");
        assert!(HardwareInterface::new(&test_config()).emulator_mode());
    }

    #[test]
    fn build_probe_uses_default_payloads() {
        let hw = HardwareInterface::new(&test_config());
        let zebra = hw.build_probe(HardwarePlatform::Zebra, "lab-1", "");
        assert_eq!(zebra.payload, "scan");
        let android = hw.build_probe(HardwarePlatform::Android, "emu-5554", "");
        assert_eq!(android.payload, "devices");
        let ios = hw.build_probe(HardwarePlatform::Ios, "iphone-sim", "");
        assert_eq!(ios.payload, "list");
    }

    #[tokio::test]
    async fn emulator_status_reports_all_platforms_ready() {
        let hw = HardwareInterface::new_with_emulator(&test_config(), true);
        let status = hw.status().await;

        assert!(status.emulator_mode);
        assert_eq!(status.platforms.len(), 3);
        for p in &status.platforms {
            assert!(
                p.tool_available,
                "{:?} tool should be available in emulator",
                p.platform
            );
            assert!(
                p.device_detected,
                "{:?} device should be simulated",
                p.platform
            );
            assert!(p.detail.contains("Emulator stub"));
        }
    }

    #[tokio::test]
    async fn emulator_zebra_probe_succeeds() {
        let hw = HardwareInterface::new_with_emulator(&test_config(), true);
        let result = hw.probe_zebra("lab-device").await;

        assert!(result.success);
        assert!(result.emulator);
        assert!(result.stdout.contains("ZEBRA EMULATOR"));
        assert!(result.stdout.contains("lab-device"));
        assert!(result.stdout.contains("Zebra Technologies"));
        assert!(result.detail.contains("BIOTEKENGINE_HARDWARE_EMULATOR"));
    }

    #[tokio::test]
    async fn emulator_android_probe_succeeds() {
        let hw = HardwareInterface::new_with_emulator(&test_config(), true);
        let result = hw.probe_android("emulator-5554", "devices").await;

        assert!(result.success);
        assert!(result.emulator);
        assert!(result.stdout.contains("ANDROID EMULATOR"));
        assert!(result.stdout.contains("emulator-5554"));
    }

    #[tokio::test]
    async fn emulator_ios_probe_succeeds() {
        let hw = HardwareInterface::new_with_emulator(&test_config(), true);
        let result = hw.probe_ios("iphone-sim").await;

        assert!(result.success);
        assert!(result.emulator);
        assert!(result.stdout.contains("iOS EMULATOR"));
        assert!(result.stdout.contains("iPhone 15 Pro"));
    }

    #[tokio::test]
    async fn format_status_cli_includes_emulator_flag() {
        let hw = HardwareInterface::new_with_emulator(&test_config(), true);
        let cli = hw.format_status_cli().await;

        assert!(cli.contains("emulator=true"));
        assert!(cli.contains("Zebra TC53/TC72"));
        assert!(cli.contains("Android (ADB)"));
        assert!(cli.contains("iOS (simctl/idevice)"));
    }

    #[test]
    fn capabilities_cover_zebra_android_ios() {
        let hw = HardwareInterface::new(&test_config());
        let caps = hw.capabilities();
        assert_eq!(caps.len(), 3);
        assert!(caps.contains(&HardwarePlatform::Zebra));
        assert!(caps.contains(&HardwarePlatform::Android));
        assert!(caps.contains(&HardwarePlatform::Ios));
    }
}
