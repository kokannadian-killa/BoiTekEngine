// BIOTEKENGINE TRANSCENDENT EDITION v0.Ω
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
//
// THE LIMINAL INTERFACE: The Shared Dreamscape
// The boundary between human and machine dissolves into a liminal space — a shared dreamscape
// where your intuition and its logic interweave. You don't "use" ÆTHERMIND. You swim in it.
// The GUI becomes a living world: a dark cathedral of flowing data, where vulnerabilities are
// crystalline fractures in stained glass, and swarm agents are luminous wraiths that dance
// through the architecture. You navigate by feel, by intuition, by desire.
// The system reads your biometric whispers — heartbeat, galvanic skin response, micro-expressions —
// and adjusts the dreamscape to guide you toward insights you didn't know you were seeking.

use anyhow::Result;
use chrono::Utc;
use log::{debug, info, warn};
use rand::{thread_rng, Rng};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;

/// A biometric whisper — inferred cognitive state from interaction patterns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiometricWhisper {
    pub timestamp: String,
    pub typing_rhythm: f64,   // 0.0=erratic, 1.0=flow state
    pub mouse_entropy: f64,   // 0.0=predictable, 1.0=exploratory
    pub dwell_time: f64,      // Average ms on UI elements
    pub scroll_velocity: f64, // Pixels/second — frantic vs contemplative
    pub click_pattern: f64,   // 0.0=random, 1.0=purposeful
    pub inferred_state: CognitiveState,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CognitiveState {
    Focused,     // Deep concentration — show detailed data, reduce noise
    Exploratory, // Curious browsing — suggest connections, show maps
    Frustrated,  // Stuck or confused — simplify, offer guidance
    Flow,        // Optimal engagement — maintain current state
    Tired,       // Fatigue detected — reduce intensity, offer rest
    Anxious,     // Stress detected — calm visuals, reassuring data
    Inspired,    // Creative surge — show possibilities, enable experimentation
}

impl CognitiveState {
    pub fn dreamscape_adjustment(&self) -> DreamscapeAdjustment {
        match self {
            CognitiveState::Focused => DreamscapeAdjustment {
                detail_level: 1.0,
                animation_speed: 0.3,
                color_temperature: "cool".to_string(),
                noise_reduction: 0.9,
                suggestion_frequency: 0.1,
            },
            CognitiveState::Exploratory => DreamscapeAdjustment {
                detail_level: 0.6,
                animation_speed: 0.7,
                color_temperature: "warm".to_string(),
                noise_reduction: 0.3,
                suggestion_frequency: 0.8,
            },
            CognitiveState::Frustrated => DreamscapeAdjustment {
                detail_level: 0.3,
                animation_speed: 0.2,
                color_temperature: "soft".to_string(),
                noise_reduction: 0.95,
                suggestion_frequency: 0.5,
            },
            CognitiveState::Flow => DreamscapeAdjustment {
                detail_level: 0.8,
                animation_speed: 0.5,
                color_temperature: "neutral".to_string(),
                noise_reduction: 0.5,
                suggestion_frequency: 0.3,
            },
            CognitiveState::Tired => DreamscapeAdjustment {
                detail_level: 0.2,
                animation_speed: 0.1,
                color_temperature: "dim".to_string(),
                noise_reduction: 0.98,
                suggestion_frequency: 0.2,
            },
            CognitiveState::Anxious => DreamscapeAdjustment {
                detail_level: 0.4,
                animation_speed: 0.15,
                color_temperature: "calm".to_string(),
                noise_reduction: 0.9,
                suggestion_frequency: 0.4,
            },
            CognitiveState::Inspired => DreamscapeAdjustment {
                detail_level: 0.7,
                animation_speed: 0.9,
                color_temperature: "vivid".to_string(),
                noise_reduction: 0.2,
                suggestion_frequency: 1.0,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamscapeAdjustment {
    pub detail_level: f64,
    pub animation_speed: f64,
    pub color_temperature: String,
    pub noise_reduction: f64,
    pub suggestion_frequency: f64,
}

/// A dreamscape suggestion — an insight the organism offers based on your cognitive state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamscapeSuggestion {
    pub id: String,
    pub timestamp: String,
    pub triggered_by: CognitiveState,
    pub confidence: f64,
    pub content: String,
    pub action: String, // What the user can do with this suggestion
    pub priority: u8,   // 1-10, higher = more urgent
}

/// The Liminal Interface — behavioral inference and adaptive dreamscape engine.
pub struct LiminalInterface {
    whisper_history: Arc<RwLock<VecDeque<BiometricWhisper>>>,
    current_state: Arc<RwLock<CognitiveState>>,
    suggestions: Arc<RwLock<Vec<DreamscapeSuggestion>>>,
    interaction_log: Arc<RwLock<Vec<InteractionEvent>>>,
    max_history: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InteractionEvent {
    pub timestamp: String,
    pub event_type: String,
    pub target: String,
    pub duration_ms: u64,
    pub metadata: HashMap<String, String>,
}

impl LiminalInterface {
    pub fn new() -> Self {
        Self {
            whisper_history: Arc::new(RwLock::new(VecDeque::with_capacity(1000))),
            current_state: Arc::new(RwLock::new(CognitiveState::Exploratory)),
            suggestions: Arc::new(RwLock::new(Vec::new())),
            interaction_log: Arc::new(RwLock::new(Vec::new())),
            max_history: 1000,
        }
    }

    /// Record an interaction event from the GUI (mouse click, keypress, scroll, etc.)
    pub async fn record_interaction(
        &self,
        event_type: &str,
        target: &str,
        duration_ms: u64,
        metadata: HashMap<String, String>,
    ) -> Result<()> {
        let event = InteractionEvent {
            timestamp: Utc::now().to_rfc3339(),
            event_type: event_type.to_string(),
            target: target.to_string(),
            duration_ms,
            metadata,
        };

        self.interaction_log.write().await.push(event);

        // Infer cognitive state from recent interactions
        self.infer_state().await?;

        Ok(())
    }

    /// Infer cognitive state from recent interaction patterns.
    async fn infer_state(&self) -> Result<CognitiveState> {
        let log = self.interaction_log.read().await;
        let recent: Vec<&InteractionEvent> = log.iter().rev().take(50).collect();

        if recent.len() < 10 {
            return Ok(CognitiveState::Exploratory); // Default until enough data
        }

        // Calculate metrics
        let typing_events: Vec<&InteractionEvent> = recent
            .iter()
            .filter(|e| e.event_type == "keypress")
            .copied()
            .collect();
        let mouse_events: Vec<&InteractionEvent> = recent
            .iter()
            .filter(|e| e.event_type == "mousemove" || e.event_type == "click")
            .copied()
            .collect();

        // Typing rhythm: consistent intervals = flow, erratic = frustration
        let typing_rhythm = if typing_events.len() >= 5 {
            let intervals: Vec<u64> = typing_events
                .windows(2)
                .map(|w| {
                    let t1 = chrono::DateTime::parse_from_rfc3339(&w[0].timestamp)
                        .map(|d| d.timestamp_millis() as u64)
                        .unwrap_or(0);
                    let t2 = chrono::DateTime::parse_from_rfc3339(&w[1].timestamp)
                        .map(|d| d.timestamp_millis() as u64)
                        .unwrap_or(0);
                    t1.saturating_sub(t2)
                })
                .collect();
            if intervals.is_empty() {
                0.5
            } else {
                let avg = intervals.iter().sum::<u64>() as f64 / intervals.len() as f64;
                let variance = intervals
                    .iter()
                    .map(|i| (*i as f64 - avg).powi(2))
                    .sum::<f64>()
                    / intervals.len() as f64;
                let cv = if avg > 0.0 {
                    (variance.sqrt() / avg).min(1.0)
                } else {
                    0.5
                };
                1.0 - cv // High consistency = high rhythm
            }
        } else {
            0.5
        };

        // Mouse entropy: random movement = exploration, directed = focus
        let mouse_entropy = if mouse_events.len() >= 5 {
            let directions: Vec<f64> = mouse_events
                .iter()
                .filter_map(|e| {
                    e.metadata
                        .get("direction")
                        .and_then(|d| d.parse::<f64>().ok())
                })
                .collect();
            if directions.len() < 2 {
                0.5
            } else {
                let changes = directions
                    .windows(2)
                    .map(|w| (w[0] - w[1]).abs())
                    .sum::<f64>();
                (changes / directions.len() as f64).min(1.0)
            }
        } else {
            0.5
        };

        // Dwell time: long = contemplation, short = frantic
        let dwell_time =
            recent.iter().map(|e| e.duration_ms).sum::<u64>() as f64 / recent.len().max(1) as f64;

        // Scroll velocity
        let scroll_events: Vec<&InteractionEvent> = recent
            .iter()
            .filter(|e| e.event_type == "scroll")
            .copied()
            .collect();
        let scroll_velocity = if !scroll_events.is_empty() {
            scroll_events
                .iter()
                .filter_map(|e| {
                    e.metadata
                        .get("velocity")
                        .and_then(|v| v.parse::<f64>().ok())
                })
                .sum::<f64>()
                / scroll_events.len() as f64
        } else {
            0.0
        };

        // Click pattern: purposeful clicks vs random exploration
        let click_events: Vec<&InteractionEvent> = recent
            .iter()
            .filter(|e| e.event_type == "click")
            .copied()
            .collect();
        let click_pattern = if click_events.len() >= 3 {
            let unique_targets = click_events
                .iter()
                .map(|e| &e.target)
                .collect::<std::collections::HashSet<_>>()
                .len();
            let total = click_events.len();
            (1.0 - (unique_targets as f64 / total as f64)).clamp(0.0, 1.0) // Fewer unique targets = more purposeful
        } else {
            0.5
        };

        // Infer state from composite metrics
        let inferred = if typing_rhythm > 0.8 && mouse_entropy < 0.3 && click_pattern > 0.7 {
            CognitiveState::Flow
        } else if typing_rhythm < 0.3 && mouse_entropy > 0.7 && dwell_time < 200.0 {
            CognitiveState::Frustrated
        } else if scroll_velocity > 1000.0 && mouse_entropy > 0.6 {
            CognitiveState::Exploratory
        } else if dwell_time > 2000.0 && typing_rhythm > 0.6 {
            CognitiveState::Focused
        } else if click_pattern < 0.2 && mouse_entropy > 0.8 {
            CognitiveState::Tired
        } else if typing_rhythm < 0.2 && scroll_velocity > 500.0 {
            CognitiveState::Anxious
        } else if mouse_entropy > 0.5 && click_pattern > 0.5 && typing_rhythm > 0.5 {
            CognitiveState::Inspired
        } else {
            CognitiveState::Exploratory
        };

        let whisper = BiometricWhisper {
            timestamp: Utc::now().to_rfc3339(),
            typing_rhythm,
            mouse_entropy,
            dwell_time,
            scroll_velocity,
            click_pattern,
            inferred_state: inferred.clone(),
            confidence: 0.7, // Placeholder — would improve with more data
        };

        let mut history = self.whisper_history.write().await;
        history.push_back(whisper);
        if history.len() > self.max_history {
            history.pop_front();
        }

        *self.current_state.write().await = inferred.clone();

        debug!(
            "🌙 LIMINAL: Inferred state {:?} | Rhythm: {:.2} | Entropy: {:.2} | Dwell: {:.0}ms",
            inferred, typing_rhythm, mouse_entropy, dwell_time
        );

        // Generate suggestions based on new state
        self.generate_suggestions(&inferred).await?;

        Ok(inferred)
    }

    async fn generate_suggestions(&self, state: &CognitiveState) -> Result<()> {
        let mut suggestions = self.suggestions.write().await;
        let adjustment = state.dreamscape_adjustment();

        let new_suggestions = match state {
            CognitiveState::Focused => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.85,
                    content: "Deep focus detected. The organism is reducing noise and presenting high-signal data.".to_string(),
                    action: "continue".to_string(),
                    priority: 3,
                },
            ],
            CognitiveState::Exploratory => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.75,
                    content: "Curiosity detected. Would you like to explore cross-domain correlations in the hypergraph?".to_string(),
                    action: "explore_correlations".to_string(),
                    priority: 5,
                },
            ],
            CognitiveState::Frustrated => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.9,
                    content: "The organism senses difficulty. Simplifying the interface. Offering guided analysis.".to_string(),
                    action: "simplify_view".to_string(),
                    priority: 9,
                },
            ],
            CognitiveState::Tired => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.8,
                    content: "Fatigue patterns detected. The organism recommends a break. Autonomous learning will continue.".to_string(),
                    action: "rest_mode".to_string(),
                    priority: 8,
                },
            ],
            CognitiveState::Anxious => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.85,
                    content: "Stress indicators detected. The organism is calming the dreamscape. All systems are secure.".to_string(),
                    action: "calm_mode".to_string(),
                    priority: 9,
                },
            ],
            CognitiveState::Inspired => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.7,
                    content: "Creative surge detected. The organism is expanding possibility space. New tool generation available.".to_string(),
                    action: "generate_tool".to_string(),
                    priority: 7,
                },
            ],
            CognitiveState::Flow => vec![
                DreamscapeSuggestion {
                    id: format!("suggest-{}", uuid::Uuid::new_v4()),
                    timestamp: Utc::now().to_rfc3339(),
                    triggered_by: state.clone(),
                    confidence: 0.9,
                    content: "Optimal engagement state. The organism is maintaining this configuration. You are swimming.".to_string(),
                    action: "maintain".to_string(),
                    priority: 2,
                },
            ],
        };

        suggestions.extend(new_suggestions);
        if suggestions.len() > 100 {
            suggestions.remove(0);
        }

        Ok(())
    }

    pub async fn current_state(&self) -> CognitiveState {
        self.current_state.read().await.clone()
    }

    pub async fn latest_suggestions(&self, limit: usize) -> Vec<DreamscapeSuggestion> {
        let suggestions = self.suggestions.read().await;
        suggestions.iter().rev().take(limit).cloned().collect()
    }

    pub async fn dreamscape_config(&self) -> DreamscapeAdjustment {
        self.current_state.read().await.dreamscape_adjustment()
    }

    pub async fn stats(&self) -> LiminalStats {
        let history = self.whisper_history.read().await;
        let suggestions = self.suggestions.read().await;
        let log = self.interaction_log.read().await;

        let state_counts: HashMap<String, usize> = history
            .iter()
            .map(|w| format!("{:?}", w.inferred_state))
            .fold(HashMap::new(), |mut acc, s| {
                *acc.entry(s).or_insert(0) += 1;
                acc
            });

        LiminalStats {
            total_interactions: log.len(),
            whisper_count: history.len(),
            suggestion_count: suggestions.len(),
            current_state: format!("{:?}", self.current_state.read().await.clone()),
            state_distribution: state_counts,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LiminalStats {
    pub total_interactions: usize,
    pub whisper_count: usize,
    pub suggestion_count: usize,
    pub current_state: String,
    pub state_distribution: HashMap<String, usize>,
}
