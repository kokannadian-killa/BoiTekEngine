// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::actor_model::{SwarmTask, TaskResult, TaskType};
use crate::hypergraph_cortex::{Finding, Severity};
use anyhow::Result;
use chrono::Utc;
use futures::future::join_all;
use log::{debug, error, info, warn};
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::time::timeout;
use uuid::Uuid;

/// The TaskExecutor is the muscle of BIOTEKENGINE.
/// It doesn't simulate. It executes. It bleeds real data.
/// Every executor is a domain specialist that knows how to speak its protocol.

pub struct TaskExecutor;

impl TaskExecutor {
    pub async fn execute(task: SwarmTask) -> TaskResult {
        let start = Instant::now();
        let task_id = task.id.clone();

        info!(
            "SWARM EXECUTING [{}] {:?} against {}",
            task_id, task.task_type, task.target
        );

        let result = match task.task_type {
            TaskType::HttpProbe => HttpExecutor::execute(&task).await,
            TaskType::PortScan => PortScanExecutor::execute(&task).await,
            TaskType::ServiceFingerprint => FingerprintExecutor::execute(&task).await,
            TaskType::SshCommand => SshExecutor::execute(&task).await,
            TaskType::AdbShell => AdbExecutor::execute(&task).await,
            TaskType::ZebraProbe => ZebraExecutor::execute(&task).await,
            TaskType::IosTest => IosExecutor::execute(&task).await,
            TaskType::Subprocess => SubprocessExecutor::execute(&task).await,
            TaskType::CustomScript => CustomScriptExecutor::execute(&task).await,
            TaskType::SelfTest => SelfTestExecutor::execute(&task).await,
            TaskType::DryTest => DryTestExecutor::execute(&task).await,
        };

        let elapsed = start.elapsed().as_millis() as u64;

        match result {
            Ok(mut task_result) => {
                task_result.execution_time_ms = elapsed;
                info!(
                    "SWARM SUCCESS [{}] in {}ms | {} findings",
                    task_id,
                    elapsed,
                    task_result.findings.len()
                );
                task_result
            }
            Err(e) => {
                error!("SWARM FAILURE [{}]: {}", task_id, e);
                TaskResult {
                    task_id,
                    success: false,
                    stdout: String::new(),
                    stderr: e.to_string(),
                    exit_code: -1,
                    findings: vec![],
                    execution_time_ms: elapsed,
                    timestamp: Utc::now().to_rfc3339(),
                }
            }
        }
    }

    /// Execute a batch of swarm tasks concurrently (Integrator call site for dry-all / swarm).
    pub async fn execute_batch(tasks: Vec<SwarmTask>) -> Vec<TaskResult> {
        if tasks.is_empty() {
            return Vec::new();
        }
        join_all(tasks.into_iter().map(Self::execute)).await
    }
}

// ============================================================
// HTTP EXECUTOR — Real HTTP/HTTPS Requests, Headers, Body Analysis
// ============================================================
struct HttpExecutor;

impl HttpExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .danger_accept_invalid_certs(true) // For testing self-signed certs
            .build()?;

        let url = if task.target.starts_with("http") {
            task.target.clone()
        } else {
            format!("http://{}", task.target)
        };

        let method = task
            .metadata
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("GET");

        let start = Instant::now();
        let mut request = client.request(reqwest::Method::from_bytes(method.as_bytes())?, &url);

        // Add custom headers from payload
        if let Some(headers) = task.metadata.get("headers") {
            if let Some(obj) = headers.as_object() {
                for (k, v) in obj {
                    if let Some(val) = v.as_str() {
                        request = request.header(k, val);
                    }
                }
            }
        }

        // Add body if present
        if !task.payload.is_empty() && method != "GET" {
            request = request.body(task.payload.clone());
        }

        let response = request.send().await;
        let elapsed = start.elapsed().as_millis() as u64;

        let mut findings = Vec::new();
        let mut stdout = String::new();
        let mut stderr = String::new();
        let mut success = false;
        let mut exit_code = 0;

        match response {
            Ok(resp) => {
                success = true;
                let status = resp.status();
                let headers = resp.headers().clone();
                let body = resp.text().await.unwrap_or_default();

                stdout.push_str(&format!("HTTP/1.1 {}\n", status));
                for (k, v) in headers.iter() {
                    stdout.push_str(&format!("{}: {}\n", k, v.to_str().unwrap_or("")));
                }
                stdout.push_str(&format!("\nBody length: {} bytes\n", body.len()));

                // Security findings from HTTP response
                if let Some(server) = headers.get("server") {
                    let server_str = server.to_str().unwrap_or("");
                    findings.push(Finding {
                        id: format!("http-server-{}", Uuid::new_v4()),
                        target: task.target.clone(),
                        severity: Severity::Info,
                        title: format!("Server header disclosed: {}", server_str),
                        description: format!(
                            "The server header reveals the underlying technology: {}",
                            server_str
                        ),
                        proof_of_concept: format!("Server: {}", server_str),
                        discovered_at: Utc::now(),
                        confidence: 1.0,
                    });
                }

                if !headers.contains_key("x-frame-options") {
                    findings.push(Finding {
                        id: format!("http-xfo-{}", Uuid::new_v4()),
                        target: task.target.clone(),
                        severity: Severity::Medium,
                        title: "Missing X-Frame-Options header".to_string(),
                        description: "Clickjacking protection is absent. The page can be embedded in iframes.".to_string(),
                        proof_of_concept: "Header not present in response".to_string(),
                        discovered_at: Utc::now(),
                        confidence: 1.0,
                    });
                }

                if !headers.contains_key("content-security-policy") {
                    findings.push(Finding {
                        id: format!("http-csp-{}", Uuid::new_v4()),
                        target: task.target.clone(),
                        severity: Severity::Medium,
                        title: "Missing Content-Security-Policy header".to_string(),
                        description:
                            "No CSP defined. XSS and injection attacks have fewer mitigations."
                                .to_string(),
                        proof_of_concept: "Header not present in response".to_string(),
                        discovered_at: Utc::now(),
                        confidence: 1.0,
                    });
                }

                if body.len() < 1000 {
                    stdout.push_str("\n--- BODY PREVIEW ---\n");
                    stdout.push_str(&body.chars().take(500).collect::<String>());
                }

                exit_code = status.as_u16() as i32;
            }
            Err(e) => {
                stderr = format!("Connection failed: {}", e);
                exit_code = match e.status() {
                    Some(s) => s.as_u16() as i32,
                    None => -1,
                };
            }
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success,
            stdout,
            stderr,
            exit_code,
            findings,
            execution_time_ms: elapsed,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// PORT SCAN EXECUTOR — Real TCP Connection Probing
// ============================================================
struct PortScanExecutor;

impl PortScanExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let target = task.target.clone();
        let ports = task
            .metadata
            .get("ports")
            .and_then(|v| v.as_str())
            .unwrap_or("top100");

        let port_list = match ports {
            "top100" => vec![
                21, 22, 23, 25, 53, 80, 110, 135, 139, 143, 443, 445, 993, 995, 1723, 3306, 3389,
                5432, 5900, 8080, 8443,
            ],
            "top1000" => (1..1001).collect(),
            custom => custom.split(',').filter_map(|p| p.parse().ok()).collect(),
        };

        let mut findings = Vec::new();
        let mut stdout = String::new();
        let mut open_ports = Vec::new();

        for port in port_list {
            let addr = format!("{}:{}", target, port);
            match timeout(Duration::from_secs(2), TcpStream::connect(&addr)).await {
                Ok(Ok(_)) => {
                    open_ports.push(port);
                    let service = Self::guess_service(port);
                    stdout.push_str(&format!("[OPEN] {}:{} ({})", target, port, service));

                    findings.push(Finding {
                        id: format!("port-{}-{}", port, Uuid::new_v4()),
                        target: target.clone(),
                        severity: Severity::Info,
                        title: format!("Open port: {} ({})", port, service),
                        description: format!(
                            "TCP port {} is accepting connections on {}",
                            port, target
                        ),
                        proof_of_concept: format!("nmap -p{} {}", port, target),
                        discovered_at: Utc::now(),
                        confidence: 1.0,
                    });
                }
                _ => {}
            }
        }

        if !open_ports.is_empty() {
            findings.push(Finding {
                id: format!("portscan-summary-{}", Uuid::new_v4()),
                target: target.clone(),
                severity: Severity::Low,
                title: format!("Port scan complete: {} open ports", open_ports.len()),
                description: format!(
                    "Discovered {} open TCP ports on target {}",
                    open_ports.len(),
                    target
                ),
                proof_of_concept: open_ports
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                discovered_at: Utc::now(),
                confidence: 0.95,
            });
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    fn guess_service(port: u16) -> &'static str {
        match port {
            21 => "FTP",
            22 => "SSH",
            23 => "Telnet",
            25 => "SMTP",
            53 => "DNS",
            80 => "HTTP",
            110 => "POP3",
            135 => "MSRPC",
            139 => "NetBIOS",
            143 => "IMAP",
            443 => "HTTPS",
            445 => "SMB",
            993 => "IMAPS",
            995 => "POP3S",
            1723 => "PPTP",
            3306 => "MySQL",
            3389 => "RDP",
            5432 => "PostgreSQL",
            5900 => "VNC",
            8080 => "HTTP-Alt",
            8443 => "HTTPS-Alt",
            _ => "Unknown",
        }
    }
}

// ============================================================
// SERVICE FINGERPRINT EXECUTOR — Banner Grabbing & Version Detection
// ============================================================
struct FingerprintExecutor;

impl FingerprintExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let target = task.target.clone();
        let port = task
            .metadata
            .get("port")
            .and_then(|v| v.as_u64())
            .unwrap_or(80) as u16;

        let addr = format!("{}:{}", target, port);
        let mut stdout = String::new();
        let mut findings = Vec::new();

        match timeout(Duration::from_secs(5), TcpStream::connect(&addr)).await {
            Ok(Ok(mut stream)) => {
                use tokio::io::AsyncReadExt;
                use tokio::io::AsyncWriteExt;

                // Send HTTP HEAD request for banner
                let probe = format!("HEAD / HTTP/1.0\r\nHost: {}\r\n\r\n", target);
                let _ = stream.write_all(probe.as_bytes()).await;

                let mut buf = vec![0u8; 4096];
                match timeout(Duration::from_secs(3), stream.read(&mut buf)).await {
                    Ok(Ok(n)) if n > 0 => {
                        let banner = String::from_utf8_lossy(&buf[..n]);
                        stdout.push_str(&format!("Banner captured ({} bytes):\n{}", n, banner));

                        // Extract version info
                        if banner.contains("Apache") {
                            let version = Self::extract_version(&banner, "Apache/");
                            findings.push(Finding {
                                id: format!("fp-apache-{}", Uuid::new_v4()),
                                target: target.clone(),
                                severity: Severity::Info,
                                title: format!("Apache HTTP Server detected: {}", version),
                                description: "Apache web server identified via banner grab."
                                    .to_string(),
                                proof_of_concept: banner.to_string(),
                                discovered_at: Utc::now(),
                                confidence: 0.95,
                            });
                        }

                        if banner.contains("nginx") {
                            let version = Self::extract_version(&banner, "nginx/");
                            findings.push(Finding {
                                id: format!("fp-nginx-{}", Uuid::new_v4()),
                                target: target.clone(),
                                severity: Severity::Info,
                                title: format!("nginx detected: {}", version),
                                description: "nginx web server identified via banner grab."
                                    .to_string(),
                                proof_of_concept: banner.to_string(),
                                discovered_at: Utc::now(),
                                confidence: 0.95,
                            });
                        }

                        if banner.contains("Microsoft-IIS") {
                            findings.push(Finding {
                                id: format!("fp-iis-{}", Uuid::new_v4()),
                                target: target.clone(),
                                severity: Severity::Info,
                                title: "Microsoft IIS detected".to_string(),
                                description: "Windows-based web server identified.".to_string(),
                                proof_of_concept: banner.to_string(),
                                discovered_at: Utc::now(),
                                confidence: 0.95,
                            });
                        }
                    }
                    _ => {
                        stdout.push_str("Connected but no banner received.");
                    }
                }
            }
            _ => {
                stdout.push_str(&format!(
                    "Could not connect to {} for fingerprinting.",
                    addr
                ));
            }
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    fn extract_version(banner: &str, prefix: &str) -> String {
        if let Some(start) = banner.find(prefix) {
            let rest = &banner[start + prefix.len()..];
            if let Some(end) = rest.find(|c: char| !c.is_ascii_digit() && c != '.') {
                return rest[..end].to_string();
            }
        }
        "unknown".to_string()
    }
}

// ============================================================
// SSH EXECUTOR — Remote Command Execution & Patch Deployment
// ============================================================
struct SshExecutor;

impl SshExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let target = task.target.clone();
        let command = task.payload.clone();

        info!("SSH EXECUTION: {} on {}", command, target);

        // Use sshpass or key-based auth via ssh command
        let ssh_cmd = format!(
            "ssh -o StrictHostKeyChecking=no -o ConnectTimeout=10 {} '{}'",
            target, command
        );

        let output = Command::new("sh").arg("-c").arg(&ssh_cmd).output().await?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let success = output.status.success();
        let exit_code = output.status.code().unwrap_or(-1);

        let mut findings = Vec::new();

        if success {
            findings.push(Finding {
                id: format!("ssh-ok-{}", Uuid::new_v4()),
                target: target.clone(),
                severity: Severity::Info,
                title: "SSH command executed successfully".to_string(),
                description: format!(
                    "Remote command completed on {}. Output length: {} bytes",
                    target,
                    stdout.len()
                ),
                proof_of_concept: command.clone(),
                discovered_at: Utc::now(),
                confidence: 1.0,
            });
        } else {
            findings.push(Finding {
                id: format!("ssh-fail-{}", Uuid::new_v4()),
                target: target.clone(),
                severity: Severity::Medium,
                title: "SSH command failed".to_string(),
                description: format!("Remote command failed on {}: {}", target, stderr),
                proof_of_concept: command.clone(),
                discovered_at: Utc::now(),
                confidence: 1.0,
            });
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success,
            stdout,
            stderr,
            exit_code,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// ADB EXECUTOR — Android Debug Bridge for Mobile Testing
// ============================================================
struct AdbExecutor;

impl AdbExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let command = task.payload.clone();
        let mut stdout = String::new();
        let mut findings = Vec::new();

        // Check if adb is available
        let check = Command::new("adb").arg("version").output().await;

        if check.is_err() {
            stdout.push_str("ADB not found in PATH. Install Android SDK platform-tools.");
            return Ok(TaskResult {
                task_id: task.id.clone(),
                success: false,
                stdout,
                stderr: "adb command not found".to_string(),
                exit_code: 127,
                findings: vec![],
                execution_time_ms: 0,
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        // Execute ADB command
        let args: Vec<&str> = command.split_whitespace().collect();
        let output = if args.is_empty() {
            Command::new("adb").arg("devices").output().await?
        } else {
            let mut cmd = Command::new("adb");
            for arg in args {
                cmd.arg(arg);
            }
            cmd.output().await?
        };

        stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let success = output.status.success();

        if stdout.contains("device") && stdout.contains("\\t") {
            findings.push(Finding {
                id: format!("adb-device-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::Info,
                title: "Android device connected via ADB".to_string(),
                description: "An Android device is accessible via ADB.".to_string(),
                proof_of_concept: stdout.clone(),
                discovered_at: Utc::now(),
                confidence: 1.0,
            });
        }

        if stdout.contains("root") || stdout.contains("su") {
            findings.push(Finding {
                id: format!("adb-root-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::High,
                title: "ADB root access detected".to_string(),
                description: "The Android device appears to have root access enabled via ADB."
                    .to_string(),
                proof_of_concept: stdout.clone(),
                discovered_at: Utc::now(),
                confidence: 0.85,
            });
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success,
            stdout,
            stderr,
            exit_code: output.status.code().unwrap_or(-1),
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// ZEBRA EXECUTOR — Zebra TC53/TC72 Enterprise Device Testing
// ============================================================
struct ZebraExecutor;

impl ZebraExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let mut stdout = String::new();
        let mut findings = Vec::new();

        stdout.push_str("=== ZEBRA TC53/TC72 ENTERPRISE SCAN ===\n");

        // Check ADB connectivity first
        let adb_check = Command::new("adb")
            .args(&["shell", "getprop", "ro.product.manufacturer"])
            .output()
            .await;

        match adb_check {
            Ok(output) => {
                let manufacturer = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if manufacturer.to_lowercase().contains("zebra")
                    || manufacturer.to_lowercase().contains("symbol")
                {
                    stdout.push_str(&format!("Zebra device detected: {}\n", manufacturer));

                    // Check MDM policies
                    let mdm = Command::new("adb")
                        .args(&["shell", "dpm", "list-owners"])
                        .output()
                        .await;
                    if let Ok(m) = mdm {
                        let mdm_out = String::from_utf8_lossy(&m.stdout);
                        stdout.push_str(&format!("MDM Owners: {}\n", mdm_out));

                        if mdm_out.contains("null") || mdm_out.is_empty() {
                            findings.push(Finding {
                                id: format!("zebra-mdm-{}", Uuid::new_v4()),
                                target: task.target.clone(),
                                severity: Severity::High,
                                title: "No MDM policy owner detected on Zebra device".to_string(),
                                description: "The Zebra TC53/TC72 has no active MDM enrollment. This is a critical enterprise security gap.".to_string(),
                                proof_of_concept: "adb shell dpm list-owners returned empty".to_string(),
                                discovered_at: Utc::now(),
                                confidence: 0.9,
                            });
                        }
                    }

                    // Check firmware version
                    let fw = Command::new("adb")
                        .args(&["shell", "getprop", "ro.build.version.release"])
                        .output()
                        .await;
                    if let Ok(f) = fw {
                        let version = String::from_utf8_lossy(&f.stdout).trim().to_string();
                        stdout.push_str(&format!("Android OS Version: {}\n", version));

                        if version.starts_with("10")
                            || version.starts_with("9")
                            || version.starts_with("8")
                        {
                            findings.push(Finding {
                                id: format!("zebra-fw-{}", Uuid::new_v4()),
                                target: task.target.clone(),
                                severity: Severity::High,
                                title: format!("Outdated Android version on Zebra device: {}", version),
                                description: "The Zebra device is running an outdated Android version that may lack critical security patches.".to_string(),
                                proof_of_concept: format!("Android version: {}", version),
                                discovered_at: Utc::now(),
                                confidence: 0.95,
                            });
                        }
                    }

                    // Check for debug mode
                    let debug = Command::new("adb")
                        .args(&["shell", "getprop", "ro.debuggable"])
                        .output()
                        .await;
                    if let Ok(d) = debug {
                        if String::from_utf8_lossy(&d.stdout).trim() == "1" {
                            findings.push(Finding {
                                id: format!("zebra-debug-{}", Uuid::new_v4()),
                                target: task.target.clone(),
                                severity: Severity::Critical,
                                title: "Zebra device in debug mode".to_string(),
                                description: "ro.debuggable=1. The device accepts unsigned code and ADB root shells.".to_string(),
                                proof_of_concept: "ro.debuggable=1".to_string(),
                                discovered_at: Utc::now(),
                                confidence: 1.0,
                            });
                        }
                    }

                    findings.push(Finding {
                        id: format!("zebra-ok-{}", Uuid::new_v4()),
                        target: task.target.clone(),
                        severity: Severity::Info,
                        title: format!("Zebra device enumerated: {}", manufacturer),
                        description:
                            "Successfully connected to and enumerated Zebra enterprise device."
                                .to_string(),
                        proof_of_concept: stdout.clone(),
                        discovered_at: Utc::now(),
                        confidence: 1.0,
                    });
                } else {
                    stdout.push_str("No Zebra device detected via ADB.\n");
                }
            }
            Err(e) => {
                stdout.push_str(&format!("ADB connection failed: {}. Ensure Zebra device is connected via USB with ADB enabled.\n", e));
            }
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// iOS EXECUTOR — iOS Testing via libimobiledevice or simctl
// ============================================================
struct IosExecutor;

impl IosExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let mut stdout = String::new();
        let mut findings = Vec::new();

        stdout.push_str("=== iOS DEVICE / SIMULATOR SCAN ===\n");

        // Try simctl first (Simulator)
        let sim = Command::new("xcrun")
            .args(&["simctl", "list", "devices", "available"])
            .output()
            .await;
        if let Ok(s) = sim {
            let sim_out = String::from_utf8_lossy(&s.stdout);
            stdout.push_str(&format!("iOS Simulators found:\n{}\n", sim_out));

            if sim_out.contains("iPhone") || sim_out.contains("iPad") {
                findings.push(Finding {
                    id: format!("ios-sim-{}", Uuid::new_v4()),
                    target: task.target.clone(),
                    severity: Severity::Info,
                    title: "iOS Simulator available for testing".to_string(),
                    description: "Xcode iOS simulators detected. Can run security tests in isolated environment.".to_string(),
                    proof_of_concept: sim_out.to_string(),
                    discovered_at: Utc::now(),
                    confidence: 1.0,
                });
            }
        }

        // Try ideviceinfo for physical devices
        let idev = Command::new("ideviceinfo").output().await;
        if let Ok(i) = idev {
            let info = String::from_utf8_lossy(&i.stdout);
            stdout.push_str(&format!("Physical iOS device connected:\n{}\n", info));

            if info.contains("ProductVersion") {
                let version = Self::extract_value(&info, "ProductVersion");
                stdout.push_str(&format!("iOS Version: {}\n", version));

                findings.push(Finding {
                    id: format!("ios-device-{}", Uuid::new_v4()),
                    target: task.target.clone(),
                    severity: Severity::Info,
                    title: format!("Physical iOS device connected: iOS {}", version),
                    description:
                        "A physical iOS device is connected via USB and accessible for testing."
                            .to_string(),
                    proof_of_concept: info.to_string(),
                    discovered_at: Utc::now(),
                    confidence: 1.0,
                });
            }
        } else {
            stdout.push_str("No physical iOS device detected (ideviceinfo not available or no device connected).\n");
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }

    fn extract_value(text: &str, key: &str) -> String {
        for line in text.lines() {
            if line.starts_with(key) {
                if let Some(pos) = line.find(':') {
                    return line[pos + 1..].trim().to_string();
                }
            }
        }
        "unknown".to_string()
    }
}

// ============================================================
// SUBPROCESS EXECUTOR — General External Tool Invocation
// ============================================================
struct SubprocessExecutor;

impl SubprocessExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let command = task.payload.clone();
        let timeout_secs = task
            .metadata
            .get("timeout")
            .and_then(|v| v.as_u64())
            .unwrap_or(30);

        info!("SUBPROCESS: {} (timeout: {}s)", command, timeout_secs);

        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(TaskResult {
                task_id: task.id.clone(),
                success: false,
                stdout: String::new(),
                stderr: "Empty command".to_string(),
                exit_code: -1,
                findings: vec![],
                execution_time_ms: 0,
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        let mut cmd = Command::new(parts[0]);
        for arg in &parts[1..] {
            cmd.arg(arg);
        }

        let output = timeout(Duration::from_secs(timeout_secs), cmd.output()).await??;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let success = output.status.success();

        let mut findings = Vec::new();

        if success {
            findings.push(Finding {
                id: format!("subproc-ok-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::Info,
                title: format!("Subprocess completed: {}", parts[0]),
                description: format!(
                    "External tool {} executed successfully. Output: {} bytes",
                    parts[0],
                    stdout.len()
                ),
                proof_of_concept: command.clone(),
                discovered_at: Utc::now(),
                confidence: 1.0,
            });
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success,
            stdout,
            stderr,
            exit_code: output.status.code().unwrap_or(-1),
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// CUSTOM SCRIPT EXECUTOR — Generated Tool Execution
// ============================================================
struct CustomScriptExecutor;

impl CustomScriptExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let script = task.payload.clone();
        let lang = task
            .metadata
            .get("language")
            .and_then(|v| v.as_str())
            .unwrap_or("bash");

        let mut findings = Vec::new();
        let (stdout, stderr, success, exit_code) = match lang {
            "python" => {
                let output = Command::new("python3")
                    .arg("-c")
                    .arg(&script)
                    .output()
                    .await?;
                (
                    String::from_utf8_lossy(&output.stdout).to_string(),
                    String::from_utf8_lossy(&output.stderr).to_string(),
                    output.status.success(),
                    output.status.code().unwrap_or(-1),
                )
            }
            "rust" => {
                // For Rust, we write to a temp file and compile with rustc
                let tmp = format!("/tmp/biotek_script_{}.rs", Uuid::new_v4());
                tokio::fs::write(&tmp, &script).await?;
                let output = Command::new("rustc")
                    .arg(&tmp)
                    .arg("-o")
                    .arg(&format!("{}.bin", tmp))
                    .output()
                    .await?;

                if output.status.success() {
                    let run = Command::new(format!("{}.bin", tmp)).output().await?;
                    tokio::fs::remove_file(&tmp).await.ok();
                    tokio::fs::remove_file(format!("{}.bin", tmp)).await.ok();
                    (
                        String::from_utf8_lossy(&run.stdout).to_string(),
                        String::from_utf8_lossy(&run.stderr).to_string(),
                        run.status.success(),
                        run.status.code().unwrap_or(-1),
                    )
                } else {
                    (
                        String::new(),
                        String::from_utf8_lossy(&output.stderr).to_string(),
                        false,
                        output.status.code().unwrap_or(-1),
                    )
                }
            }
            _ => {
                let output = Command::new("bash").arg("-c").arg(&script).output().await?;
                (
                    String::from_utf8_lossy(&output.stdout).to_string(),
                    String::from_utf8_lossy(&output.stderr).to_string(),
                    output.status.success(),
                    output.status.code().unwrap_or(-1),
                )
            }
        };

        if success {
            findings.push(Finding {
                id: format!("custom-ok-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::Info,
                title: format!("Custom {} script executed", lang),
                description: format!(
                    "Generated tool executed successfully. Output: {} bytes",
                    stdout.len()
                ),
                proof_of_concept: script.chars().take(200).collect(),
                discovered_at: Utc::now(),
                confidence: 1.0,
            });
        }

        Ok(TaskResult {
            task_id: task.id.clone(),
            success,
            stdout,
            stderr,
            exit_code,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// SELF TEST EXECUTOR — Internal Health & Sanity Checks
// ============================================================
struct SelfTestExecutor;

impl SelfTestExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let mut stdout = String::new();
        let mut findings = Vec::new();

        stdout.push_str("=== BIOTEKENGINE SELF-DIAGNOSTIC ===\n");

        // Check memory
        let mem = sysinfo::System::new_all();
        let total_mem = mem.total_memory() / 1024;
        let used_mem = mem.used_memory() / 1024;
        stdout.push_str(&format!("Memory: {}MB / {}MB used\n", used_mem, total_mem));

        // Check CPU
        let cpu_count = mem.cpus().len();
        stdout.push_str(&format!("CPU Cores: {}\n", cpu_count));

        // Check disk space
        let disk = std::fs::metadata(".").ok();
        stdout.push_str(&format!(
            "Working directory accessible: {}\n",
            disk.is_some()
        ));

        // Check network
        let net_check = TcpStream::connect("8.8.8.8:53").await;
        stdout.push_str(&format!("Internet connectivity: {}\n", net_check.is_ok()));

        findings.push(Finding {
            id: format!("selftest-{}", Uuid::new_v4()),
            target: "biotekengine_self".to_string(),
            severity: Severity::Info,
            title: "Self-diagnostic completed".to_string(),
            description: format!(
                "Organism health check: {} cores, {}MB RAM, network={}",
                cpu_count,
                total_mem,
                net_check.is_ok()
            ),
            proof_of_concept: stdout.clone(),
            discovered_at: Utc::now(),
            confidence: 1.0,
        });

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}

// ============================================================
// DRY TEST EXECUTOR — Safe Sandbox Execution (No Real Impact)
// ============================================================
struct DryTestExecutor;

impl DryTestExecutor {
    async fn execute(task: &SwarmTask) -> Result<TaskResult> {
        let mut stdout = String::new();
        let mut findings = Vec::new();

        stdout.push_str("=== DRY TEST (SANDBOX) ===\n");
        stdout.push_str(&format!("Target: {}\n", task.target));
        stdout.push_str("Mode: SIMULATED — No packets sent to real targets\n");
        stdout.push_str("All findings are synthetic for learning purposes only.\n\n");

        // Simulate findings based on target type
        let target_lower = task.target.to_lowercase();

        if target_lower.contains("web") || target_lower.contains("http") {
            findings.push(Finding {
                id: format!("dry-web-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::Medium,
                title: "[DRY] Simulated XSS vulnerability".to_string(),
                description: "Synthetic finding for training: Reflected XSS in search parameter."
                    .to_string(),
                proof_of_concept: "<script>alert('dry_test')</script>".to_string(),
                discovered_at: Utc::now(),
                confidence: 0.0, // Zero confidence = synthetic
            });
        }

        if target_lower.contains("api") {
            findings.push(Finding {
                id: format!("dry-api-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::High,
                title: "[DRY] Simulated IDOR vulnerability".to_string(),
                description: "Synthetic finding for training: Insecure Direct Object Reference in /api/user/{id}.".to_string(),
                proof_of_concept: "GET /api/user/1 vs /api/user/2 returns different data".to_string(),
                discovered_at: Utc::now(),
                confidence: 0.0,
            });
        }

        if target_lower.contains("android") || target_lower.contains("zebra") {
            findings.push(Finding {
                id: format!("dry-android-{}", Uuid::new_v4()),
                target: task.target.clone(),
                severity: Severity::High,
                title: "[DRY] Simulated debug mode enabled".to_string(),
                description: "Synthetic finding: Android device has ro.debuggable=1.".to_string(),
                proof_of_concept: "ro.debuggable=1".to_string(),
                discovered_at: Utc::now(),
                confidence: 0.0,
            });
        }

        findings.push(Finding {
            id: format!("dry-complete-{}", Uuid::new_v4()),
            target: task.target.clone(),
            severity: Severity::Info,
            title: "[DRY] Test completed successfully".to_string(),
            description: format!("Dry test against {} completed with {} synthetic findings for knowledge base training.", task.target, findings.len()),
            proof_of_concept: "SANDBOX_MODE".to_string(),
            discovered_at: Utc::now(),
            confidence: 0.0,
        });

        stdout.push_str(&format!(
            "Generated {} synthetic findings for training.\n",
            findings.len()
        ));

        Ok(TaskResult {
            task_id: task.id.clone(),
            success: true,
            stdout,
            stderr: String::new(),
            exit_code: 0,
            findings,
            execution_time_ms: 0,
            timestamp: Utc::now().to_rfc3339(),
        })
    }
}
