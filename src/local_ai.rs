// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use crate::config::Config;
use anyhow::Result;
use futures::StreamExt;
use log::{debug, error, info, warn};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{Duration, Instant};

/// The Local AI bridge connects to Ollama or llama.cpp server.
/// It has robust health checking, retry logic, and model validation.
/// No data ever leaves the local machine.

#[derive(Clone)]
pub struct LocalAI {
    client: Client,
    base_url: String,
    model_name: String,
    system_prompt: String,
    timeout_secs: u64,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
    done: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
}

impl LocalAI {
    pub async fn new(config: &Config) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()?;

        let ai = LocalAI {
            client,
            base_url: config.ai.ollama_url.clone(),
            model_name: config.ai.model_name.clone(),
            system_prompt: config.ai.system_prompt.clone(),
            timeout_secs: config.ai.timeout_secs,
        };

        // Validate connection on startup
        match ai.health_check_with_retry(3).await {
            true => info!("LOCAL AI CONNECTED: {} at {}", ai.model_name, ai.base_url),
            false => warn!(
                "LOCAL AI OFFLINE: {} at {} — will retry on query",
                ai.model_name, ai.base_url
            ),
        }

        Ok(ai)
    }

    /// Query the local model with context from the hypergraph
    pub async fn query(&self, prompt: &str, context: &str) -> Result<String> {
        let full_prompt = format!(
            "{system}\n\nHYPERGRAPH CONTEXT:\n{context}\n\nUSER QUERY:\n{prompt}",
            system = self.system_prompt,
            context = context,
            prompt = prompt
        );

        debug!(
            "AI QUERY: {} chars context, {} chars prompt",
            context.len(),
            prompt.len()
        );

        let body = json!({
            "model": self.model_name,
            "prompt": full_prompt,
            "stream": false,
            "options": {
                "temperature": 0.7,
                "num_ctx": 4096
            }
        });

        let url = format!("{}/api/generate", self.base_url);
        let start = Instant::now();

        let response = self.client.post(&url).json(&body).send().await?;

        let elapsed = start.elapsed().as_millis();

        if response.status().is_success() {
            let ollama_resp: OllamaResponse = response.json().await?;
            info!(
                "AI RESPONSE: {} chars in {}ms",
                ollama_resp.response.len(),
                elapsed
            );
            Ok(ollama_resp.response)
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            error!("AI ERROR: HTTP {} — {}", status, text);
            Err(anyhow::anyhow!("Ollama returned HTTP {}: {}", status, text))
        }
    }

    /// Health check with exponential backoff retry
    pub async fn health_check_with_retry(&self, max_retries: u32) -> bool {
        for attempt in 0..max_retries {
            if self.health_check().await {
                return true;
            }
            let delay = Duration::from_secs(2u64.pow(attempt));
            warn!(
                "AI health check failed (attempt {}/{}). Retrying in {}s...",
                attempt + 1,
                max_retries,
                delay.as_secs()
            );
            tokio::time::sleep(delay).await;
        }
        false
    }

    /// Single health check — verifies Ollama is running and model is loaded
    pub async fn health_check(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);

        match self
            .client
            .get(&url)
            .timeout(Duration::from_secs(5))
            .send()
            .await
        {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<OllamaTagsResponse>().await {
                        Ok(tags) => {
                            let available = tags.models.iter().any(|m| {
                                m.name == self.model_name || m.name.starts_with(&self.model_name)
                            });
                            if available {
                                debug!("AI health: OK — model {} available", self.model_name);
                                true
                            } else {
                                warn!("AI health: Ollama running but model {} not found. Available: {:?}", self.model_name, 
                                    tags.models.iter().map(|m| &m.name).collect::<Vec<_>>());
                                false
                            }
                        }
                        Err(e) => {
                            warn!("AI health: Failed to parse tags: {}", e);
                            false
                        }
                    }
                } else {
                    warn!("AI health: Ollama returned HTTP {}", response.status());
                    false
                }
            }
            Err(e) => {
                debug!("AI health: Connection failed: {}", e);
                false
            }
        }
    }

    /// Pull model if not available (requires Ollama to download)
    pub async fn pull_model(&self) -> Result<String> {
        let url = format!("{}/api/pull", self.base_url);
        let body = json!({"name": self.model_name});

        info!("Pulling model {} from Ollama...", self.model_name);
        let response = self.client.post(&url).json(&body).send().await?;

        if response.status().is_success() {
            Ok(format!("Model {} pulled successfully", self.model_name))
        } else {
            Err(anyhow::anyhow!(
                "Failed to pull model: HTTP {}",
                response.status()
            ))
        }
    }

    pub fn model_name(&self) -> String {
        self.model_name.clone()
    }

    /// Streaming query for real-time AI thinking display
    pub async fn query_streaming(
        &self,
        prompt: &str,
        context: &str,
    ) -> Result<impl futures::Stream<Item = Result<String>>> {
        let full_prompt = format!(
            "{system}\n\nHYPERGRAPH CONTEXT:\n{context}\n\nUSER QUERY:\n{prompt}",
            system = self.system_prompt,
            context = context,
            prompt = prompt
        );

        let body = json!({
            "model": self.model_name,
            "prompt": full_prompt,
            "stream": true,
            "options": {
                "temperature": 0.7,
                "num_ctx": 4096
            }
        });

        let url = format!("{}/api/generate", self.base_url);

        let response = self.client.post(&url).json(&body).send().await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!(
                "Ollama streaming error: HTTP {}",
                response.status()
            ));
        }

        let stream = response.bytes_stream().map(|chunk| {
            match chunk {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes);
                    // Parse NDJSON lines
                    let mut response_text = String::new();
                    for line in text.lines() {
                        if let Ok(obj) = serde_json::from_str::<serde_json::Value>(line) {
                            if let Some(resp) = obj.get("response").and_then(|v| v.as_str()) {
                                response_text.push_str(resp);
                            }
                        }
                    }
                    Ok(response_text)
                }
                Err(e) => Err(anyhow::anyhow!("Stream error: {}", e)),
            }
        });

        Ok(stream)
    }
}
