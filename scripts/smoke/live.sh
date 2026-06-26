#!/usr/bin/env bash
# CP-32 live smoke: GUI :8080/:8765, metrics :9090, swarm dummy, WS audit_report_ready.

GUI_PID=""
GUI_LOG=""

cleanup_live() {
    if [[ -n "$GUI_PID" ]] && kill -0 "$GUI_PID" 2>/dev/null; then
        kill "$GUI_PID" 2>/dev/null || true
        wait "$GUI_PID" 2>/dev/null || true
    fi
    [[ -n "$GUI_LOG" && -f "$GUI_LOG" ]] && rm -f "$GUI_LOG"
}

port_free() {
    local port="$1"
    ! (echo >/dev/tcp/127.0.0.1/"$port") 2>/dev/null
}

smoke_live() {
    log "CP-32 live GUI/WS/metrics/swarm smoke"

    for port in 8080 8765 9090; do
        if ! port_free "$port"; then
            skip "port :$port already in use — live smoke skipped (free ports and re-run)"
            return 0
        fi
    done

    GUI_LOG="$(mktemp "${TMPDIR}/gui.XXXXXX.log")"
    trap 'cleanup_live' RETURN

    log "starting gui (background)"
    "$BIN" gui >"$GUI_LOG" 2>&1 &
    GUI_PID=$!
    sleep 2
    if ! kill -0 "$GUI_PID" 2>/dev/null; then
        printf '       gui exited early:\n' >&2
        tail -20 "$GUI_LOG" >&2 || true
        die "GUI process exited before live smoke"
        return 1
    fi
    if grep -qiE 'could not acquire lock|Address already in use' "$GUI_LOG"; then
        printf '       gui log tail:\n' >&2
        tail -20 "$GUI_LOG" >&2 || true
        die "GUI failed to start (lock or port conflict — re-run after freeing :8080/:8765/:9090)"
        return 1
    fi
    if ! wait_http "http://127.0.0.1:8080/" 60; then
        printf '       gui log tail:\n' >&2
        tail -20 "$GUI_LOG" >&2 || true
        die "GUI static server :8080 did not serve HTTP"
        return 1
    fi
    if ! wait_tcp 127.0.0.1 8765 30; then
        die "WebSocket server :8765 did not become ready"
        return 1
    fi
    if ! wait_http "http://127.0.0.1:9090/metrics" 30; then
        die "Prometheus metrics :9090/metrics did not become ready"
        return 1
    fi

    local metrics tmp_html http_code
    tmp_html="$(mktemp "${TMPDIR}/gui-smoke.XXXXXX.html")"
    http_code="$(curl -sf -o "$tmp_html" -w '%{http_code}' --max-time 15 http://127.0.0.1:8080/ || echo 000)"
    if [[ "$http_code" == "200" ]] && grep -qiE 'biotekengine|nervous.system' "$tmp_html"; then
        ok "GUI static :8080 serves biotekengine.html (HTTP $http_code)"
    else
        printf '       HTTP %s; body head: %s\n' "$http_code" "$(head -1 "$tmp_html" 2>/dev/null || true)" >&2
        die "GUI static :8080 — expected biotekengine.html markup"
    fi
    rm -f "$tmp_html"

    metrics="$(curl -sf --max-time 10 http://127.0.0.1:9090/metrics)"
    if echo "$metrics" | grep -qE '^(# HELP|# TYPE|biotekengine_)'; then
        ok "metrics :9090/metrics returns Prometheus text"
    else
        die "metrics :9090/metrics — unexpected body"
    fi

    local ws_script="$ROOT/scripts/smoke/ws_listen.py"
    if [[ -f "$ws_script" ]]; then
        chmod +x "$ws_script" 2>/dev/null || true
        log "report via WS — audit_report_ready on engagement pack (dry-all dummy targets exercised in CP-31 core)"
        local ws_ec=0
        WS_SEND='{"action":"report"}' \
            WS_TIMEOUT=60 WS_EVENT=audit_report_ready \
            python3 "$ws_script" || ws_ec=$?
        if (( ws_ec == 0 )); then
            ok "WS report + audit_report_ready on :8765"
        else
            die "swarm dummy via WS — audit_report_ready not observed (exit $ws_ec)"
        fi
    else
        skip "WS listener script missing — swarm/audit_report_ready skipped"
    fi

    assert_report_pack
    cleanup_live
    trap - RETURN

    run_cli "dry-dummy web_dummy" dry-dummy web_dummy
}
