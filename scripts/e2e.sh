#!/usr/bin/env bash
# BIOTEKENGINE E2E smoke verification (CP-31 core + CP-32 live + CP-PM-5 probability + CP-47 hardware)
#
# Lab-host workaround — keep build artifacts inside the repo tree:
#   Some hosts mount /tmp noexec or run out of space; Cargo defaults break.
#   Defaults: TMPDIR=$ROOT/.tmp  CARGO_TARGET_DIR=$ROOT/target
#   Manual:    export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target
#   Full docs: scripts/smoke/README.md
#
# Optional flags:
#   E2E_SKIP_BUILD=1       — skip cargo build (use existing release binary)
#   E2E_USE_STALE_BIN=1    — after failed build, continue with last good binary
#   E2E_CLEAN_PORTS=1      — kill stale "$BIN gui" before CP-32 live smoke
#
# Exit codes: 0 = pass, 1 = failure, 2 = build OK but config/live skipped
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export TMPDIR="${TMPDIR:-$ROOT/.tmp}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"

BIN="$CARGO_TARGET_DIR/release/biotekengine"

# shellcheck source=scripts/smoke/common.sh
source "$ROOT/scripts/smoke/common.sh"
# shellcheck source=scripts/smoke/postbuild.sh
source "$ROOT/scripts/smoke/postbuild.sh"
# shellcheck source=scripts/smoke/core.sh
source "$ROOT/scripts/smoke/core.sh"
# shellcheck source=scripts/smoke/future.sh
source "$ROOT/scripts/smoke/future.sh"
# shellcheck source=scripts/smoke/hardware.sh
source "$ROOT/scripts/smoke/hardware.sh"
# shellcheck source=scripts/smoke/live.sh
source "$ROOT/scripts/smoke/live.sh"
# shellcheck source=scripts/smoke/rate_limit.sh
source "$ROOT/scripts/smoke/rate_limit.sh"

log "BIOTEKENGINE E2E smoke (CP-31/32/PM-5/47/D4)"
log "TMPDIR=$TMPDIR CARGO_TARGET_DIR=$CARGO_TARGET_DIR"

log "Release build"
if [[ "${E2E_SKIP_BUILD:-0}" == "1" && -x "$BIN" ]]; then
    skip "cargo build — skipped (E2E_SKIP_BUILD=1, using $BIN)"
elif cargo build --release; then
    ok "cargo build --release"
else
    if [[ -x "$BIN" && "${E2E_USE_STALE_BIN:-0}" == "1" ]]; then
        skip "cargo build --release failed — using existing binary (E2E_USE_STALE_BIN=1)"
        cat >&2 <<'EOF'

[INTEGRATOR BUILD BLOCKER] cargo build --release failed (see rustc output above).
  Fix compile errors in src/ (backup_engine, akashic_ledger, swarm/scribe, interaction_router).
  Re-run: cargo build --release && ./scripts/e2e.sh
  Interim smoke against last good binary: E2E_USE_STALE_BIN=1 ./scripts/e2e.sh

EOF
    else
        die "cargo build --release"
        if [[ -x "$BIN" ]]; then
            cat >&2 <<'EOF'

[INTEGRATOR BUILD BLOCKER] release build failed but stale binary exists.
  Fix src/ compile errors, or run: E2E_USE_STALE_BIN=1 ./scripts/e2e.sh

EOF
        fi
        smoke_summary
        exit 1
    fi
fi

if [[ ! -x "$BIN" ]]; then
    die "release binary missing at $BIN"
    smoke_summary
    exit 1
fi

smoke_postbuild

if config_ready; then
    export E2E_KILL_STALE="${E2E_KILL_STALE:-1}"
    cleanup_stale_ports
    smoke_core
    smoke_probability
    smoke_hardware
    smoke_rate_limit
    smoke_live
else
    log "CP-31/32/PM-5 skipped — Integrator must fix config (see blocker above)"
fi

smoke_exit
