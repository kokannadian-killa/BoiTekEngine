// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use log::{debug, warn};
use regex::Regex;

/// The Sanitize module is the organism's immune system against injection.
/// Every input that touches the swarm, the vault, or the filesystem passes through here.
/// No path traversal. No shell injection. No SQL injection. No XSS.

pub struct Sanitizer;

lazy_static::lazy_static! {
    static ref SAFE_PATH_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-\./]+$").unwrap();
    static ref SAFE_HOST_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-\.:\[\]]+$").unwrap();
    static ref SAFE_COMMAND_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-\s\./:=]+$").unwrap();
    static ref SAFE_ID_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-]+$").unwrap();
    static ref NO_SHELL_METACHAR: Regex = Regex::new(r"[;&|`$(){}\[\]\\<>\n\r]").unwrap();
    static ref IP_RE: Regex = Regex::new(r"^(\d{1,3}\.){3}\d{1,3}$|^([0-9a-fA-F:]+)$").unwrap();
}

impl Sanitizer {
    /// Validate a target hostname or IP address
    pub fn target(input: &str) -> Result<String> {
        if input.is_empty() {
            return Err(anyhow::anyhow!("Target cannot be empty"));
        }
        if input.len() > 253 {
            return Err(anyhow::anyhow!("Target exceeds maximum length (253 chars)"));
        }
        if !SAFE_HOST_RE.is_match(input) {
            warn!(
                "SANITIZE: Rejected target with invalid characters: {}",
                input
            );
            return Err(anyhow::anyhow!(
                "Target contains invalid characters: {}",
                input
            ));
        }
        // Prevent localhost/loopback unless explicitly allowed
        let lower = input.to_lowercase();
        if lower.contains("localhost") || lower.contains("127.0.0.1") || lower.contains("::1") {
            warn!("SANITIZE: Loopback target blocked: {}", input);
            return Err(anyhow::anyhow!(
                "Loopback targets require explicit authorization"
            ));
        }
        debug!("SANITIZE: Target '{}' validated", input);
        Ok(input.to_string())
    }

    /// Validate a file path — prevent path traversal
    pub fn path(input: &str) -> Result<String> {
        if input.is_empty() {
            return Err(anyhow::anyhow!("Path cannot be empty"));
        }
        if !SAFE_PATH_RE.is_match(input) {
            warn!("SANITIZE: Rejected path with invalid characters: {}", input);
            return Err(anyhow::anyhow!("Path contains invalid characters"));
        }
        if input.contains("..") {
            warn!("SANITIZE: Path traversal attempt blocked: {}", input);
            return Err(anyhow::anyhow!("Path traversal not allowed"));
        }
        // Canonicalize and verify it's within project directory.
        let canonical = match std::fs::canonicalize(input) {
            Ok(path) => Some(path),
            Err(_) => std::env::current_dir().ok().map(|cwd| cwd.join(input)),
        };
        if let Some(c) = canonical {
            let cwd = std::env::current_dir().unwrap_or_default();
            if !c.starts_with(&cwd) {
                warn!(
                    "SANITIZE: Path escapes working directory: {} -> {:?}",
                    input, c
                );
                return Err(anyhow::anyhow!("Path escapes working directory"));
            }
        }
        debug!("SANITIZE: Path '{}' validated", input);
        Ok(input.to_string())
    }

    /// Sanitize a command payload — prevent shell injection
    pub fn command(input: &str) -> Result<String> {
        if input.is_empty() {
            return Ok(String::new());
        }
        if NO_SHELL_METACHAR.is_match(input) {
            warn!(
                "SANITIZE: Shell metacharacters detected in command: {}",
                input
            );
            return Err(anyhow::anyhow!("Command contains shell metacharacters"));
        }
        if !SAFE_COMMAND_RE.is_match(input) {
            warn!(
                "SANITIZE: Rejected command with invalid characters: {}",
                input
            );
            return Err(anyhow::anyhow!("Command contains invalid characters"));
        }
        debug!("SANITIZE: Command '{}' validated", input);
        Ok(input.to_string())
    }

    /// Validate an ID string (finding IDs, patch IDs, etc.)
    pub fn id(input: &str) -> Result<String> {
        if input.is_empty() {
            return Err(anyhow::anyhow!("ID cannot be empty"));
        }
        if !SAFE_ID_RE.is_match(input) {
            warn!("SANITIZE: Invalid ID format: {}", input);
            return Err(anyhow::anyhow!("ID contains invalid characters"));
        }
        Ok(input.to_string())
    }

    /// Sanitize HTML/JSON for safe display in GUI
    pub fn html(input: &str) -> String {
        input
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;")
    }

    /// Validate a port number
    pub fn port(input: u16) -> Result<u16> {
        if input == 0 {
            return Err(anyhow::anyhow!("Port 0 is not valid"));
        }
        Ok(input)
    }

    /// Validate an IP address
    pub fn ip(input: &str) -> Result<String> {
        if !IP_RE.is_match(input) {
            return Err(anyhow::anyhow!("Invalid IP address format: {}", input));
        }
        // Validate octets for IPv4
        if input.contains('.') {
            for octet in input.split('.') {
                match octet.parse::<u16>() {
                    Ok(n) if n <= 255 => {}
                    _ => return Err(anyhow::anyhow!("Invalid IP octet: {}", octet)),
                }
            }
        }
        Ok(input.to_string())
    }

    /// Check if input is a valid scope entry (one per line, no wildcards unless authorized)
    pub fn scope_entry(input: &str) -> Result<String> {
        let trimmed = input.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return Ok(String::new()); // Skip comments and empty lines
        }
        if trimmed.contains('*') && !trimmed.starts_with("ALLOW_WILDCARD:") {
            warn!(
                "SANITIZE: Wildcard in scope requires explicit authorization: {}",
                trimmed
            );
            return Err(anyhow::anyhow!("Wildcards require ALLOW_WILDCARD: prefix"));
        }
        let cleaned = trimmed.trim_start_matches("ALLOW_WILDCARD:").trim();
        Self::target(cleaned)?;
        Ok(cleaned.to_string())
    }
}
