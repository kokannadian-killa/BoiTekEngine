// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Compression strategy selected by entropy analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompressMode {
    RunLength,
    Dictionary,
    Raw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressedBlock {
    pub mode: CompressMode,
    pub original_len: usize,
    pub payload: Vec<u8>,
    pub entropy: f64,
}

/// Shannon entropy in bits per byte (0.0–8.0).
pub fn measure_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut freq = [0u64; 256];
    for &b in data {
        freq[b as usize] += 1;
    }
    let len = data.len() as f64;
    freq.iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / len;
            -p * p.log2()
        })
        .sum()
}

fn run_length_encode(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return vec![];
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let byte = data[i];
        let mut run = 1usize;
        while i + run < data.len() && data[i + run] == byte && run < 255 {
            run += 1;
        }
        out.push(run as u8);
        out.push(byte);
        i += run;
    }
    out
}

fn run_length_decode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < data.len() {
        let run = data[i] as usize;
        let byte = data[i + 1];
        out.extend(std::iter::repeat(byte).take(run));
        i += 2;
    }
    out
}

fn dictionary_encode(data: &[u8]) -> Vec<u8> {
    let mut dict: HashMap<&[u8], u16> = HashMap::new();
    let mut next_id: u16 = 0;
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let mut best_len = 1usize;
        let mut best_id = u16::MAX;
        for len in (1..=4).rev() {
            if i + len > data.len() {
                continue;
            }
            let slice = &data[i..i + len];
            if let Some(&id) = dict.get(slice) {
                best_len = len;
                best_id = id;
                break;
            }
        }
        if best_id == u16::MAX {
            let slice = &data[i..i + 1];
            if next_id < u16::MAX - 1 {
                dict.insert(slice, next_id);
                next_id += 1;
            }
            out.push(0);
            out.push(data[i]);
            i += 1;
        } else {
            out.extend_from_slice(&best_id.to_le_bytes());
            i += best_len;
        }
    }
    out
}

fn dictionary_decode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        if data[i] == 0 && i + 1 < data.len() {
            out.push(data[i + 1]);
            i += 2;
        } else if i + 1 < data.len() {
            let id = u16::from_le_bytes([data[i], data[i + 1]]);
            out.extend_from_slice(&id.to_le_bytes());
            i += 2;
        } else {
            break;
        }
    }
    out
}

pub fn compress(data: &[u8]) -> CompressedBlock {
    let entropy = measure_entropy(data);
    let mode = if entropy < 2.0 {
        CompressMode::RunLength
    } else if entropy < 5.0 {
        CompressMode::Dictionary
    } else {
        CompressMode::Raw
    };
    let payload = match mode {
        CompressMode::RunLength => run_length_encode(data),
        CompressMode::Dictionary => dictionary_encode(data),
        CompressMode::Raw => data.to_vec(),
    };
    CompressedBlock {
        mode,
        original_len: data.len(),
        payload,
        entropy,
    }
}

pub fn decompress(block: &CompressedBlock) -> Vec<u8> {
    match block.mode {
        CompressMode::RunLength => run_length_decode(&block.payload),
        CompressMode::Dictionary => dictionary_decode(&block.payload),
        CompressMode::Raw => block.payload.clone(),
    }
}
