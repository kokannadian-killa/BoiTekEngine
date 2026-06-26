// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use log::info;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const DEFAULT_PORT: u16 = 8080;

/// Static HTTP server serving biotekengine.html on :8080.
pub struct GuiServer {
    port: u16,
    static_root: PathBuf,
    index_file: String,
}

impl GuiServer {
    pub fn new(static_root: impl Into<PathBuf>) -> Self {
        GuiServer {
            port: DEFAULT_PORT,
            static_root: static_root.into(),
            index_file: "biotekengine.html".to_string(),
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub async fn run(self) -> Result<()> {
        let addr = SocketAddr::from(([0, 0, 0, 0], self.port));
        let listener = TcpListener::bind(addr).await?;
        info!(
            "GUI static server listening on http://{} (root: {})",
            addr,
            self.static_root.display()
        );

        loop {
            let (mut stream, peer) = listener.accept().await?;
            let root = self.static_root.clone();
            let index = self.index_file.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_request(&mut stream, &root, &index).await {
                    log::warn!("HTTP error from {}: {}", peer, e);
                }
            });
        }
    }
}

async fn handle_request(
    stream: &mut tokio::net::TcpStream,
    root: &Path,
    index_file: &str,
) -> Result<()> {
    let mut buf = vec![0u8; 4096];
    let n = stream.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buf[..n]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let (file_path, content_type) = resolve_path(root, index_file, path);
    let response = if file_path.exists() && file_path.is_file() {
        let body = tokio::fs::read(&file_path).await?;
        http_response(200, content_type, &body)
    } else {
        let body = format!("404 Not Found: {}", path);
        http_response(404, "text/plain", body.as_bytes())
    };
    stream.write_all(&response).await?;
    stream.flush().await?;
    Ok(())
}

fn resolve_path(root: &Path, index_file: &str, path: &str) -> (PathBuf, &'static str) {
    if path == "/" || path == "/index.html" {
        return (root.join(index_file), "text/html; charset=utf-8");
    }
    let rel = path.trim_start_matches('/');
    let file = root.join(rel);
    let ct = match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("js") => "application/javascript",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    };
    (file, ct)
}

fn http_response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8> {
    let status_text = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Unknown",
    };
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        status_text,
        content_type,
        body.len()
    );
    let mut resp = header.into_bytes();
    resp.extend_from_slice(body);
    resp
}
