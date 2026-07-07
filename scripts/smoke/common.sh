#!/usr/bin/env bash
# Shared helpers for BIOTEKENGINE smoke tests (CP-31/32).
#
# TMPDIR / CARGO_TARGET_DIR: keep artifacts inside the repo tree on lab hosts
# where /tmp is noexec or full. e2e.sh sets defaults; override via export.
# See scripts/smoke/README.md for full reference.

: "${ROOT:?ROOT must be set before sourcing common.sh}"
: "${BIN:?BIN must be set before sourcing common.sh}"

export TMPDIR="${TMPDIR:-$ROOT/.tmp}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"

PASS=0
FAIL=0
SKIP=0

log()  { printf '==> %s\n' "$*"; }
ok()   { printf '[PASS] %s\n' "$*"; PASS=$((PASS + 1)); }
skip() { printf '[SKIP] %s\n' "$*"; SKIP=$((SKIP + 1)); }
die()  { printf '[FAIL] %s\n' "$*" >&2; FAIL=$((FAIL + 1)); return 1; }

integrator_blocker() {
    cat >&2 <<'EOF'

[INTEGRATOR BLOCKER] config/biotekengine.toml is missing or schema-invalid.
  Required schema (src/config.rs):
    [genesis] introspection_interval
    [cortex] data_dir
    [ai] ollama_url, model_name, system_prompt, timeout_secs
    [swarm] max_agents, default_timeout
    [vault] key_path, data_dir
  Quick fix:
    mkdir -p ./data ./keys
    # align legacy [core] config to schema above (see docs/CHECKPOINTS.md Quick Verify)
  Re-run: export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target && ./scripts/e2e.sh

EOF
}

config_ready() {
    if [[ ! -f "$ROOT/config/biotekengine.toml" ]]; then
        skip "config/biotekengine.toml missing — CP-31/32 CLI/live smoke skipped"
        integrator_blocker
        return 1
    fi
    if ! grep -q '^\[genesis\]' "$ROOT/config/biotekengine.toml" \
        || ! grep -q 'model_name' "$ROOT/config/biotekengine.toml"; then
        skip "config/biotekengine.toml schema mismatch (see src/config.rs)"
        integrator_blocker
        return 1
    fi
    mkdir -p "$ROOT/data" "$ROOT/keys"
    return 0
}

run_cli() {
    local label="$1"
    shift
    local out ec
    set +e
    out=$("$BIN" "$@" 2>&1)
    ec=$?
    set -e
    if (( ec == 0 )); then
        ok "$label"
        return 0
    fi
    printf '       %s\n' "$(echo "$out" | tail -5)" >&2
    die "$label"
    return 1
}

cli_has_subcommand() {
    local sub="$1"
    local help_out
    set +e
    help_out=$("$BIN" --help 2>&1)
    set -e
    echo "$help_out" | grep -qE "(^|[[:space:]])${sub}([[:space:]]|$)"
}

run_cli_if_available() {
    local label="$1"
    shift
    if ! cli_has_subcommand "${1%% *}"; then
        skip "$label — not in binary yet"
        return 0
    fi
    local out ec
    set +e
    out=$("$BIN" "$@" 2>&1)
    ec=$?
    set -e
    if echo "$out" | grep -q 'unrecognized subcommand'; then
        skip "$label — not in binary yet"
        return 0
    fi
    if (( ec == 0 )); then
        ok "$label"
        return 0
    fi
    printf '       %s\n' "$(echo "$out" | tail -5)" >&2
    die "$label"
    return 1
}

run_cli_expect() {
    local label="$1"
    local pattern="$2"
    shift 2
    local out ec
    set +e
    out=$("$BIN" "$@" 2>&1)
    ec=$?
    set -e
    if (( ec != 0 )); then
        printf '       %s\n' "$(echo "$out" | tail -5)" >&2
        die "$label (exit $ec)"
        return 1
    fi
    if echo "$out" | grep -qiE "$pattern"; then
        ok "$label"
        return 0
    fi
    printf '       output tail: %s\n' "$(echo "$out" | tail -3)" >&2
    die "$label — expected output matching /$pattern/"
    return 1
}

# Run CLI and print combined stdout/stderr (caller checks exit code).
run_cli_capture() {
    local out ec
    set +e
    out=$("$BIN" "$@" 2>&1)
    ec=$?
    set -e
    printf '%s' "$out"
    return "$ec"
}

# First vein-* id from mine CLI output (deterministic hash ids).
extract_first_vein_id() {
    grep -oE 'vein-[0-9a-f]+' | head -1
}

wait_tcp() {
    local host="$1" port="$2" timeout="${3:-45}"
    local i
    for (( i = 1; i <= timeout; i++ )); do
        if (echo >/dev/tcp/"$host"/"$port") 2>/dev/null; then
            return 0
        fi
        sleep 1
    done
    return 1
}

wait_http() {
    local url="$1" timeout="${2:-45}"
    local i
    for (( i = 1; i <= timeout; i++ )); do
        if curl -sf --max-time 3 "$url" >/dev/null 2>&1; then
            return 0
        fi
        sleep 1
    done
    return 1
}

cleanup_stale_ports() {
    if [[ "${E2E_CLEAN_PORTS:-0}" == "1" ]] || [[ "${E2E_KILL_STALE:-1}" == "1" ]]; then
        local pid
        while read -r pid; do
            [[ -z "$pid" ]] && continue
            log "cleaning stale biotekengine pid $pid"
            kill "$pid" 2>/dev/null || true
        done < <(pgrep -f "${BIN}" 2>/dev/null || true)
        sleep 2
    fi
    local port pids
    for port in 8080 8765 9090; do
        if (echo >/dev/tcp/127.0.0.1/"$port") 2>/dev/null; then
            pids="$(ss -ltnp 2>/dev/null | awk -v p=":$port" '$4 ~ p {print}' | grep -o 'pid=[0-9]*' | cut -d= -f2 | sort -u || true)"
            if [[ -n "$pids" ]]; then
                log "freeing port :$port (pids: $pids)"
                kill $pids 2>/dev/null || true
            fi
        fi
    done
    sleep 1
}

assert_report_pack() {
    local reports_root="$ROOT/.biotekengine/reports"
    if [[ ! -d "$reports_root" ]]; then
        die "reports pack — directory missing: $reports_root"
        return 1
    fi
    local latest
    latest="$(find "$reports_root" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort | tail -1)"
    if [[ -z "$latest" ]]; then
        die "reports pack — no engagement directories under $reports_root"
        return 1
    fi
    local missing=()
    for f in assessment.md hardening_guide.md graph_export.json graph_export.dot; do
        [[ -f "$latest/$f" ]] || missing+=("$f")
    done
    if ((${#missing[@]} > 0)); then
        die "reports pack — missing in $(basename "$latest"): ${missing[*]}"
        return 1
    fi
    ok "reports pack — $(basename "$latest") has assessment, hardening, graph artifacts"
}

latest_report_dir() {
    local reports_root="$ROOT/.biotekengine/reports"
    [[ -d "$reports_root" ]] || return 1
    find "$reports_root" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort | tail -1
}

assert_probability_outlook() {
    local latest
    latest="$(latest_report_dir)" || true
    if [[ -z "$latest" ]]; then
        die "probability outlook — no engagement directories under .biotekengine/reports"
        return 1
    fi

    local outlook="$latest/probability_outlook.md"
    if [[ ! -f "$outlook" ]]; then
        if ! cli_has_subcommand mine; then
            skip "probability outlook — CP-PM-5 pending (mine CLI + ReportBuilder not in binary)"
            return 0
        fi
        die "probability outlook — missing $outlook (run mine then report)"
        return 1
    fi

    if ! grep -qi 'Probability Outlook' "$outlook"; then
        die "probability outlook — Probability Outlook heading missing in $(basename "$latest")"
        return 1
    fi
    ok "probability outlook — $(basename "$latest")/probability_outlook.md"
}

smoke_summary() {
    printf '\nE2E complete: %d passed, %d skipped, %d failed\n' "$PASS" "$SKIP" "$FAIL"
}

smoke_exit() {
    smoke_summary
    if (( FAIL > 0 )); then
        exit 1
    fi
    if (( SKIP > 0 && PASS <= 1 )); then
        exit 2
    fi
    exit 0
}
