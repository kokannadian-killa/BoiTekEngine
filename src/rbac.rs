// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use uuid::Uuid;

/// RBAC — Who can do what, when, and why.
/// Every action is logged with actor, role, and authorization chain.
/// No anonymous execution. No privilege escalation. No shadows.

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Role {
    Operator,      // Can run dry tests, view reports, query knowledge
    Analyst,       // Can run recon, generate reports, view findings
    Engineer,      // Can apply low-risk patches, run swarm on approved targets
    Lead,          // Can approve medium-risk actions, modify scope
    Administrator, // Can do everything including key rotation, user management
    Auditor,       // Read-only access to all logs and reports
    Bot,           // Internal system role for autonomous processes
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Role::Operator => "operator",
            Role::Analyst => "analyst",
            Role::Engineer => "engineer",
            Role::Lead => "lead",
            Role::Administrator => "administrator",
            Role::Auditor => "auditor",
            Role::Bot => "bot",
        };
        f.write_str(label)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Permission {
    RunDryTest,
    RunRecon,
    RunSwarm,
    ApplyPatchLow,
    ApplyPatchMedium,
    ApplyPatchHigh,
    ApplyPatchCritical,
    ApproveAction,
    DenyAction,
    ModifyScope,
    RotateKeys,
    ManageUsers,
    ViewReports,
    ViewFindings,
    ViewVault,
    ExportData,
    DeleteData,
    ForgeTool,
    RunAutonomous,
    ShutdownSystem,
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Permission::RunDryTest => "run_dry_test",
            Permission::RunRecon => "run_recon",
            Permission::RunSwarm => "run_swarm",
            Permission::ApplyPatchLow => "apply_patch_low",
            Permission::ApplyPatchMedium => "apply_patch_medium",
            Permission::ApplyPatchHigh => "apply_patch_high",
            Permission::ApplyPatchCritical => "apply_patch_critical",
            Permission::ApproveAction => "approve_action",
            Permission::DenyAction => "deny_action",
            Permission::ModifyScope => "modify_scope",
            Permission::RotateKeys => "rotate_keys",
            Permission::ManageUsers => "manage_users",
            Permission::ViewReports => "view_reports",
            Permission::ViewFindings => "view_findings",
            Permission::ViewVault => "view_vault",
            Permission::ExportData => "export_data",
            Permission::DeleteData => "delete_data",
            Permission::ForgeTool => "forge_tool",
            Permission::RunAutonomous => "run_autonomous",
            Permission::ShutdownSystem => "shutdown_system",
        };
        f.write_str(label)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub active: bool,
    pub mfa_enabled: bool,
    pub api_key_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionLog {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub user_id: String,
    pub username: String,
    pub role: Role,
    pub action: String,
    pub target: String,
    pub authorized: bool,
    pub reason: String,
}

pub struct RBAC {
    users: HashMap<String, User>,
    action_logs: Vec<ActionLog>,
    permission_matrix: HashMap<Role, Vec<Permission>>,
    current_user: Option<String>,
}

impl RBAC {
    pub fn new() -> Self {
        let mut matrix = HashMap::new();

        matrix.insert(
            Role::Operator,
            vec![
                Permission::RunDryTest,
                Permission::ViewReports,
                Permission::ViewFindings,
            ],
        );

        matrix.insert(
            Role::Analyst,
            vec![
                Permission::RunDryTest,
                Permission::RunRecon,
                Permission::ViewReports,
                Permission::ViewFindings,
                Permission::ExportData,
            ],
        );

        matrix.insert(
            Role::Engineer,
            vec![
                Permission::RunDryTest,
                Permission::RunRecon,
                Permission::RunSwarm,
                Permission::ApplyPatchLow,
                Permission::ApplyPatchMedium,
                Permission::ViewReports,
                Permission::ViewFindings,
                Permission::ExportData,
                Permission::ForgeTool,
            ],
        );

        matrix.insert(
            Role::Lead,
            vec![
                Permission::RunDryTest,
                Permission::RunRecon,
                Permission::RunSwarm,
                Permission::ApplyPatchLow,
                Permission::ApplyPatchMedium,
                Permission::ApplyPatchHigh,
                Permission::ApproveAction,
                Permission::DenyAction,
                Permission::ModifyScope,
                Permission::ViewReports,
                Permission::ViewFindings,
                Permission::ViewVault,
                Permission::ExportData,
                Permission::ForgeTool,
                Permission::RunAutonomous,
            ],
        );

        matrix.insert(
            Role::Administrator,
            vec![
                Permission::RunDryTest,
                Permission::RunRecon,
                Permission::RunSwarm,
                Permission::ApplyPatchLow,
                Permission::ApplyPatchMedium,
                Permission::ApplyPatchHigh,
                Permission::ApplyPatchCritical,
                Permission::ApproveAction,
                Permission::DenyAction,
                Permission::ModifyScope,
                Permission::RotateKeys,
                Permission::ManageUsers,
                Permission::ViewReports,
                Permission::ViewFindings,
                Permission::ViewVault,
                Permission::ExportData,
                Permission::DeleteData,
                Permission::ForgeTool,
                Permission::RunAutonomous,
                Permission::ShutdownSystem,
            ],
        );

        matrix.insert(
            Role::Auditor,
            vec![
                Permission::ViewReports,
                Permission::ViewFindings,
                Permission::ViewVault,
                Permission::ExportData,
            ],
        );

        matrix.insert(
            Role::Bot,
            vec![
                Permission::RunDryTest,
                Permission::RunRecon,
                Permission::ViewFindings,
                Permission::ForgeTool,
            ],
        );

        let mut rbac = RBAC {
            users: HashMap::new(),
            action_logs: Vec::new(),
            permission_matrix: matrix,
            current_user: None,
        };

        // Create default admin
        rbac.create_user("admin", Role::Administrator, "changeme");

        rbac
    }

    pub fn create_user(&mut self, username: &str, role: Role, password: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        hasher.update(b"BIOTEKENGINE_SALT_2026");
        let api_key_hash = format!("{:x}", hasher.finalize());

        let user = User {
            id: format!("user-{}", Uuid::new_v4()),
            username: username.to_string(),
            role,
            created_at: Utc::now(),
            last_login: None,
            active: true,
            mfa_enabled: false,
            api_key_hash,
        };

        let id = user.id.clone();
        self.users.insert(username.to_string(), user);
        info!("RBAC: Created user '{}' with role {:?}", username, role);
        id
    }

    pub fn authenticate(&mut self, username: &str, api_key: &str) -> bool {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(api_key.as_bytes());
        hasher.update(b"BIOTEKENGINE_SALT_2026");
        let hash = format!("{:x}", hasher.finalize());

        if let Some(user) = self.users.get_mut(username) {
            if user.active && user.api_key_hash == hash {
                user.last_login = Some(Utc::now());
                self.current_user = Some(username.to_string());
                debug!("RBAC: Authenticated '{}' ({})", username, user.role);
                return true;
            }
        }
        warn!("RBAC: Failed authentication attempt for '{}'", username);
        false
    }

    pub fn check_permission(&self, permission: Permission) -> bool {
        let username = match &self.current_user {
            Some(u) => u,
            None => {
                warn!("RBAC: No authenticated user — action denied");
                return false;
            }
        };

        let user = match self.users.get(username) {
            Some(u) => u,
            None => return false,
        };

        let allowed = self
            .permission_matrix
            .get(&user.role)
            .map(|perms| perms.contains(&permission))
            .unwrap_or(false);

        if !allowed {
            warn!(
                "RBAC: User '{}' (role {:?}) denied permission {:?}",
                username, user.role, permission
            );
        }

        allowed
    }

    pub fn log_action(&mut self, action: &str, target: &str, authorized: bool, reason: &str) {
        let username = self
            .current_user
            .clone()
            .unwrap_or_else(|| "anonymous".to_string());
        let role = self
            .users
            .get(&username)
            .map(|u| u.role)
            .unwrap_or(Role::Bot);

        let log = ActionLog {
            id: format!("action-{}", Uuid::new_v4()),
            timestamp: Utc::now(),
            user_id: self
                .users
                .get(&username)
                .map(|u| u.id.clone())
                .unwrap_or_default(),
            username,
            role,
            action: action.to_string(),
            target: target.to_string(),
            authorized,
            reason: reason.to_string(),
        };

        debug!(
            "RBAC: {} | {} | {} | authorized={}",
            log.timestamp, log.username, log.action, authorized
        );
        self.action_logs.push(log);
    }

    pub fn get_user(&self, username: &str) -> Option<&User> {
        self.users.get(username)
    }

    pub fn list_users(&self) -> Vec<&User> {
        self.users.values().collect()
    }

    pub fn get_logs(&self) -> &[ActionLog] {
        &self.action_logs
    }

    pub fn current_user_role(&self) -> Option<Role> {
        self.current_user
            .as_ref()
            .and_then(|u| self.users.get(u))
            .map(|u| u.role)
    }

    pub fn require_permission(&self, permission: Permission) -> Result<()> {
        if self.check_permission(permission) {
            Ok(())
        } else {
            Err(anyhow::anyhow!("Permission denied: {:?}", permission))
        }
    }
}
