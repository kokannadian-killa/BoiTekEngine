#!/usr/bin/env bash
# CP-D4 WebSocket rate-limit smoke — burst commands with tight bucket env.

smoke_rate_limit() {
    log "CP-D4 WebSocket rate-limit smoke"

    local burst_script="$ROOT/scripts/smoke/ws_burst.py"
    if [[ ! -f "$burst_script" ]]; then
        skip "ws_burst.py missing — CP-D4 rate-limit smoke skipped"
        return 0
    fi

    for port in 8080 8765 9090; do
        if ! port_free "$port"; then
            skip "port :$port in use — CP-D4 rate-limit smoke skipped"
            return 0
        fi
    done

    local rl_log rl_pid
    rl_log="$(mktemp "${TMPDIR}/rate-limit.XXXXXX.log")"
    trap '[[ -n "${rl_pid:-}" ]] && kill "$rl_pid" 2>/dev/null; rm -f "$rl_log"' RETURN

    log "starting gui with tight WS rate bucket (burst=2)"
    BIOTEKENGINE_WS_RATE_BURST=2 \
    BIOTEKENGINE_WS_RATE_LIMIT_PER_SEC=1 \
        "$BIN" gui >"$rl_log" 2>&1 &
    rl_pid=$!
    sleep 2

    if ! kill -0 "$rl_pid" 2>/dev/null; then
        tail -15 "$rl_log" >&2 || true
        die "gui for rate-limit smoke exited early"
        return 1
    fi

    if ! wait_tcp 127.0.0.1 8765 30; then
        die "WS :8765 not ready for rate-limit smoke"
        return 1
    fi

    chmod +x "$burst_script" 2>/dev/null || true
    local ec=0
    WS_BURST=6 WS_BURST_CMD='{"action":"health"}' \
        python3 "$burst_script" || ec=$?

    kill "$rl_pid" 2>/dev/null || true
    wait "$rl_pid" 2>/dev/null || true
    rl_pid=""
    trap - RETURN
    rm -f "$rl_log"

    if (( ec == 0 )); then
        ok "WS rate-limit — burst triggered rate limited response"
    else
        die "WS rate-limit — expected rate limited response (exit $ec)"
        return 1
    fi
}
