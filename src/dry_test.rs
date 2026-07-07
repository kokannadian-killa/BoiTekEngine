use crate::actor_model::{SwarmTask, TaskResult, TaskType};
use crate::config::Config;
use crate::task_executor::TaskExecutor;

pub struct DryTest {
    config: Config,
}

impl DryTest {
    pub fn new(config: &Config) -> Self {
        DryTest {
            config: config.clone(),
        }
    }
    pub async fn run_all_tests(&self) -> Vec<TaskResult> {
        let mut results = Vec::new();
        for target in &["web_dummy", "api_dummy", "android_dummy", "zebra_dummy"] {
            let task = SwarmTask {
                id: format!("dry-all-{}", target),
                task_type: TaskType::DryTest,
                target: target.to_string(),
                payload: String::new(),
                metadata: serde_json::json!({}),
                dry_run: true,
                requires_approval: false,
                created_at: chrono::Utc::now().to_rfc3339(),
            };
            results.push(TaskExecutor::execute(task).await);
        }
        results
    }
}
