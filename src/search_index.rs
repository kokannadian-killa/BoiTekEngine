// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sled::Db;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

/// A searchable document in the knowledge index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchDocument {
    pub id: String,
    pub doc_type: String, // "finding", "prediction", "knowledge", "audit", "report"
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub metadata: HashMap<String, String>,
    pub timestamp: String,
    pub score: f64, // Relevance score (0.0-1.0)
}

/// Inverted index: term -> list of document IDs with frequency.
#[derive(Default, Serialize, Deserialize)]
struct InvertedIndex {
    term_map: HashMap<String, Vec<(String, u32)>>, // term -> [(doc_id, frequency)]
    doc_count: u64,
}

/// Full-text search engine with local sled persistence and Meilisearch/Elasticsearch export.
pub struct SearchIndex {
    db: Db,
    index: Arc<RwLock<InvertedIndex>>,
    stop_words: HashSet<String>,
}

impl SearchIndex {
    pub fn new(data_dir: &str) -> Result<Self> {
        let path = std::path::Path::new(data_dir).join("search_index");
        std::fs::create_dir_all(&path)?;
        let db = sled::open(path)?;

        let index = if let Ok(Some(raw)) = db.get("__inverted_index__") {
            match bincode::deserialize::<InvertedIndex>(&raw) {
                Ok(idx) => {
                    info!(
                        "SearchIndex loaded: {} terms, {} docs",
                        idx.term_map.len(),
                        idx.doc_count
                    );
                    idx
                }
                Err(e) => {
                    warn!("Failed to deserialize index: {}, rebuilding", e);
                    InvertedIndex::default()
                }
            }
        } else {
            InvertedIndex::default()
        };

        let mut stop_words = HashSet::new();
        for word in &[
            "the", "a", "an", "is", "are", "was", "were", "be", "been", "being", "have", "has",
            "had", "do", "does", "did", "will", "would", "could", "should", "may", "might", "must",
            "shall", "can", "need", "dare", "ought", "used", "to", "of", "in", "for", "on", "with",
            "at", "by", "from", "as", "into", "through", "during", "before", "after", "above",
            "below", "between", "under", "and", "but", "or", "yet", "so", "if", "because",
            "although", "though", "while", "where", "when", "that", "which", "who", "whom",
            "whose", "what", "this", "these", "those", "it", "its", "they", "them", "their", "we",
            "us", "our", "you", "your", "he", "him", "his", "she", "her", "i", "me", "my", "mine",
        ] {
            stop_words.insert(word.to_string());
        }

        Ok(Self {
            db,
            index: Arc::new(RwLock::new(index)),
            stop_words,
        })
    }

    /// Tokenize and index a document.
    pub async fn index_document(&self, doc: &SearchDocument) -> Result<()> {
        let tokens = self.tokenize(&format!(
            "{} {} {}",
            doc.title,
            doc.content,
            doc.tags.join(" ")
        ));

        let mut term_freqs: HashMap<String, u32> = HashMap::new();
        for token in tokens {
            *term_freqs.entry(token).or_insert(0) += 1;
        }

        let raw_index = {
            let mut idx = self.index.write().await;

            for (term, freq) in term_freqs {
                let entries = idx.term_map.entry(term).or_insert_with(Vec::new);
                // Remove old entry for this doc if exists
                entries.retain(|(id, _)| id != &doc.id);
                entries.push((doc.id.clone(), freq));
            }

            idx.doc_count += 1;
            bincode::serialize(&*idx)?
        };

        // Persist document
        let key = format!("doc:{}", doc.id);
        self.db.insert(key, serde_json::to_vec(doc)?)?;

        // Persist index
        self.db.insert("__inverted_index__", raw_index)?;
        self.db.flush()?;

        debug!("Indexed document {} (type: {})", doc.id, doc.doc_type);
        Ok(())
    }

    /// Search the index using AND/OR/NOT query syntax.
    /// Examples: "apache vulnerability", "apache AND openssl", "sql NOT injection"
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchDocument>> {
        let idx = self.index.read().await;
        let query_lower = query.to_lowercase();

        // Parse query
        let mut required = Vec::new();
        let mut excluded = Vec::new();
        let mut optional = Vec::new();

        let parts: Vec<&str> = query_lower.split_whitespace().collect();
        let mut i = 0;
        while i < parts.len() {
            let part = parts[i];
            if part == "and" || part == "&&" {
                i += 1;
                continue;
            }
            if part == "not" || part == "!" || part == "-" {
                if i + 1 < parts.len() {
                    excluded.push(
                        parts[i + 1]
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_string(),
                    );
                    i += 2;
                    continue;
                }
            }
            if part == "or" || part == "||" {
                i += 1;
                continue;
            }
            let clean = part.trim_matches(|c| c == '"' || c == '\'').to_string();
            if !self.stop_words.contains(&clean) && clean.len() > 2 {
                if i + 1 < parts.len() && (parts[i + 1] == "and" || parts[i + 1] == "&&") {
                    required.push(clean);
                } else if i > 0 && (parts[i - 1] == "or" || parts[i - 1] == "||") {
                    optional.push(clean);
                } else {
                    required.push(clean);
                }
            }
            i += 1;
        }

        if required.is_empty() && optional.is_empty() {
            // Fallback: treat all as optional
            for part in parts {
                let clean = part.trim_matches(|c| c == '"' || c == '\'').to_string();
                if !self.stop_words.contains(&clean) && clean.len() > 2 {
                    optional.push(clean);
                }
            }
        }

        // Score documents
        let mut scores: HashMap<String, f64> = HashMap::new();

        for term in &required {
            if let Some(entries) = idx.term_map.get(term) {
                for (doc_id, freq) in entries {
                    let tf = *freq as f64;
                    let idf = (idx.doc_count as f64 / (entries.len() as f64 + 1.0)).ln();
                    *scores.entry(doc_id.clone()).or_insert(0.0) += tf * idf * 2.0;
                    // Required terms weighted higher
                }
            }
        }

        for term in &optional {
            if let Some(entries) = idx.term_map.get(term) {
                for (doc_id, freq) in entries {
                    let tf = *freq as f64;
                    let idf = (idx.doc_count as f64 / (entries.len() as f64 + 1.0)).ln();
                    *scores.entry(doc_id.clone()).or_insert(0.0) += tf * idf;
                }
            }
        }

        // Exclude documents matching excluded terms
        for term in &excluded {
            if let Some(entries) = idx.term_map.get(term) {
                for (doc_id, _) in entries {
                    scores.remove(doc_id);
                }
            }
        }

        // Filter: all required terms must be present
        let mut filtered_scores = HashMap::new();
        for (doc_id, score) in scores {
            let mut all_required = true;
            for term in &required {
                if let Some(entries) = idx.term_map.get(term) {
                    if !entries.iter().any(|(id, _)| id == &doc_id) {
                        all_required = false;
                        break;
                    }
                } else {
                    all_required = false;
                    break;
                }
            }
            if all_required || required.is_empty() {
                filtered_scores.insert(doc_id, score);
            }
        }

        // Sort by score
        let mut results: Vec<(String, f64)> = filtered_scores.into_iter().collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        // Fetch documents
        let mut docs = Vec::new();
        for (doc_id, score) in results.into_iter().take(limit) {
            if let Ok(Some(raw)) = self.db.get(format!("doc:{}", doc_id)) {
                if let Ok(mut doc) = serde_json::from_slice::<SearchDocument>(&raw) {
                    doc.score = score.min(1.0);
                    docs.push(doc);
                }
            }
        }

        Ok(docs)
    }

    /// Delete a document from the index.
    pub async fn remove_document(&self, doc_id: &str) -> Result<()> {
        let raw_index = {
            let mut idx = self.index.write().await;
            for entries in idx.term_map.values_mut() {
                entries.retain(|(id, _)| id != doc_id);
            }
            idx.term_map.retain(|_, v| !v.is_empty());
            bincode::serialize(&*idx)?
        };

        self.db.remove(format!("doc:{}", doc_id))?;
        self.db.insert("__inverted_index__", raw_index)?;
        self.db.flush()?;
        Ok(())
    }

    /// Export all documents as Meilisearch-compatible NDJSON bulk format.
    pub async fn export_meilisearch_ndjson(&self) -> Result<String> {
        let mut output = String::new();
        for item in self.db.iter().filter(|r| r.is_ok()) {
            let (key, value) = item.unwrap();
            let key_str = String::from_utf8_lossy(&key);
            if key_str.starts_with("doc:") {
                if let Ok(doc) = serde_json::from_slice::<SearchDocument>(&value) {
                    output.push_str(&serde_json::to_string(&json!({
                        "id": doc.id,
                        "title": doc.title,
                        "content": doc.content,
                        "tags": doc.tags,
                        "type": doc.doc_type,
                        "metadata": doc.metadata,
                        "timestamp": doc.timestamp,
                    }))?);
                    output.push('\n');
                }
            }
        }
        Ok(output)
    }

    /// Export all documents as Elasticsearch-compatible bulk format.
    pub async fn export_elasticsearch_bulk(&self, index_name: &str) -> Result<String> {
        let mut output = String::new();
        for item in self.db.iter().filter(|r| r.is_ok()) {
            let (key, value) = item.unwrap();
            let key_str = String::from_utf8_lossy(&key);
            if key_str.starts_with("doc:") {
                if let Ok(doc) = serde_json::from_slice::<SearchDocument>(&value) {
                    let action = json!({"index": {"_index": index_name, "_id": doc.id}});
                    output.push_str(&serde_json::to_string(&action)?);
                    output.push('\n');
                    output.push_str(&serde_json::to_string(&json!({
                        "title": doc.title,
                        "content": doc.content,
                        "tags": doc.tags,
                        "type": doc.doc_type,
                        "metadata": doc.metadata,
                        "timestamp": doc.timestamp,
                        "score": doc.score,
                    }))?);
                    output.push('\n');
                }
            }
        }
        Ok(output)
    }

    /// Statistics about the index.
    pub async fn stats(&self) -> IndexStats {
        let idx = self.index.read().await;
        let mut doc_count = 0u64;
        for item in self.db.iter().filter(|r| r.is_ok()) {
            let (key, _) = item.unwrap();
            if String::from_utf8_lossy(&key).starts_with("doc:") {
                doc_count += 1;
            }
        }
        IndexStats {
            terms: idx.term_map.len(),
            documents: doc_count,
            total_indexed: idx.doc_count,
        }
    }

    fn tokenize(&self, text: &str) -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|s| s.len() > 2 && !self.stop_words.contains(*s))
            .map(|s| s.to_string())
            .collect()
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct IndexStats {
    pub terms: usize,
    pub documents: u64,
    pub total_indexed: u64,
}
