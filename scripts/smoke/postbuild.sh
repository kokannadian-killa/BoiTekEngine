#!/usr/bin/env bash
# CP-31 post-build CLI sanity — runs before config-dependent smoke.

smoke_postbuild() {
    log "CP-31 post-build CLI checks (no config required)"

    local help_out ec=0
    set +e
    help_out=$("$BIN" --help 2>&1)
    ec=$?
    set -e

    if (( ec != 0 )); then
        printf '       %s\n' "$(echo "$help_out" | tail -5)" >&2
        die "CLI --help (exit $ec)"
        return 1
    fi

    if echo "$help_out" | grep -qiE 'BIOTEKENGINE|biotekengine'; then
        ok "CLI --help shows BIOTEKENGINE branding"
    else
        die "CLI --help — BIOTEKENGINE branding not found"
        return 1
    fi

    local sub
    for sub in init model lab gui dry-all learn; do
        if echo "$help_out" | grep -qE "(^|[[:space:]])${sub}([[:space:]]|$)"; then
            ok "CLI --help lists subcommand: $sub"
        else
            die "CLI --help — missing subcommand: $sub"
            return 1
        fi
    done

    if echo "$help_out" | grep -qE '(^|[[:space:]])status([[:space:]]|$)'; then
        ok "CLI --help lists lab status"
    else
        skip "CLI --help — lab status not in help yet (CP-16 wiring pending)"
    fi
}
