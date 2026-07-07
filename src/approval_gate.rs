use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingApproval {
    pub id: String,
    pub action: String,
    pub risk_level: String,
    pub approved: bool,
}

pub struct ApprovalGate;

impl ApprovalGate {
    pub fn new() -> Self {
        ApprovalGate
    }
    pub async fn request_approval(
        &self,
        action_id: &str,
        action: &str,
        risk: &str,
    ) -> PendingApproval {
        PendingApproval {
            id: format!("approval-{}", action_id),
            action: action.to_string(),
            risk_level: risk.to_string(),
            approved: false,
        }
    }
    pub async fn approve(&self, _id: &str) {}
    pub async fn deny(&self, _id: &str) {}
    pub async fn pending_count(&self) -> usize {
        0
    }
}
