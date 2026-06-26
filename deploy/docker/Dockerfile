# BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
# Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
# ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.
# Local-first deployment — no cloud dependencies. Sovereign compute.

# Stage 1: Builder
FROM rust:1.79-slim-bookworm AS builder

WORKDIR /build

# Install system deps for local compilation
RUN apt-get update && apt-get install -y --no-install-recommends     pkg-config     libssl-dev     ca-certificates     && rm -rf /var/lib/apt/lists/*

# Copy manifests first for layer caching
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY config ./config
COPY gui ./gui

# Build release binary with optimizations
ENV RUSTFLAGS="-C target-cpu=native -C opt-level=3 -C lto=fat -C codegen-units=1"
RUN cargo build --release --locked

# Strip binary for minimal size
RUN strip /build/target/release/biotekengine

# Stage 2: Runtime — minimal, hardened, local
FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="BIOTEKENGINE"       org.opencontainers.image.description="Autonomous Adversarial Security Platform — Local Sovereign Edition"       org.opencontainers.image.version="1.0.0-OMEGA"       org.opencontainers.image.vendor="BIOTEKENGINE SECURITY RESEARCH"

# Install only runtime essentials
RUN apt-get update && apt-get install -y --no-install-recommends     ca-certificates     libssl3     && rm -rf /var/lib/apt/lists/*     && apt-get clean

# Create non-root user for security
RUN groupadd -r biotekengine && useradd -r -g biotekengine -d /data -s /bin/false biotekengine

# Create data directories (persistent local storage)
RUN mkdir -p /data/{vault,cortex,search,backups,snapshots,logs}     && chown -R biotekengine:biotekengine /data

# Copy binary from builder
COPY --from=builder /build/target/release/biotekengine /usr/local/bin/biotekengine
COPY --from=builder /build/config /etc/biotekengine/config
COPY --from=builder /build/gui /usr/share/biotekengine/gui

# Set permissions
RUN chmod 755 /usr/local/bin/biotekengine     && chown -R biotekengine:biotekengine /etc/biotekengine     && chown -R biotekengine:biotekengine /usr/share/biotekengine

# Security hardening
RUN chmod 700 /data/vault /data/cortex /data/search /data/backups /data/snapshots

USER biotekengine
WORKDIR /data

# Environment defaults (local-first, no cloud)
ENV BIOTEKENGINE_DATA_DIR=/data     BIOTEKENGINE_CONFIG=/etc/biotekengine/config/biotekengine.toml     BIOTEKENGINE_LOG_LEVEL=info     BIOTEKENGINE_GUI_DIR=/usr/share/biotekengine/gui     RUST_LOG=info

# Expose ports
# 8765 — WebSocket (ÆTHERMIND GUI bridge)
# 9090 — Prometheus metrics
EXPOSE 8765 9090

# Health check
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3     CMD /usr/local/bin/biotekengine health || exit 1

# Default: run the organism with GUI bridge
ENTRYPOINT ["/usr/local/bin/biotekengine"]
CMD ["gui"]
