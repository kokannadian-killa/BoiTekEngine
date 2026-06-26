#!/usr/bin/env bash
# CP-31 core CLI smoke: init, model list, lab list/status, dry-all, learn.

smoke_core() {
    log "CP-31 core CLI smoke"

    SCOPE="$(mktemp "${TMPDIR}/scope.XXXXXX")"
    printf '# E2E authorized scope stub\n127.0.0.1/32 lab-only\n' >"$SCOPE"

    run_cli "init" init "$SCOPE"
    rm -f "$SCOPE"

    run_cli "model list" model list
    run_cli "lab list" lab list
    run_cli_if_available "lab status" lab status
    run_cli "dry-all" dry-all
    run_cli "learn" learn

    assert_report_pack

    # CP-PM-2 stubs (commented mine commands) — see scripts/smoke/future.sh
    smoke_future_stubs
}
