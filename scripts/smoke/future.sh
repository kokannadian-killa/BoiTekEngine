#!/usr/bin/env bash
# CP-PM-2/5 probability mining smoke — mine CLI wired; seed-propose skips until CP-PM-3.
# Flow: mine → seed-propose (if CLI) → report → assert probability_outlook.md

smoke_probability() {
    log "CP-PM-2/5 probability mining smoke"

    if ! cli_has_subcommand mine; then
        skip "mine / mine-prospect / probability-stats — CP-PM-2 Integrator CLI pending"
        skip "seed-propose — CP-PM-3 Integrator CLI pending"
        skip "probability outlook artifact — CP-PM-5 ReportBuilder pending"
        return 0
    fi

    local mine_out vein_id mine_ec=0
    mine_out="$(run_cli_capture mine vulnerability apache)" || mine_ec=$?
    if (( mine_ec != 0 )); then
        printf '       %s\n' "$(echo "$mine_out" | tail -5)" >&2
        die "mine vulnerability apache (exit $mine_ec)"
        return 1
    fi
    if echo "$mine_out" | grep -qiE 'vein|evidence|Vein'; then
        ok "mine vulnerability apache"
    else
        printf '       output tail: %s\n' "$(echo "$mine_out" | tail -3)" >&2
        die "mine vulnerability apache — expected vein/evidence output"
        return 1
    fi

    vein_id="$(printf '%s\n' "$mine_out" | extract_first_vein_id || true)"
    if cli_has_subcommand seed-propose; then
        if [[ -n "$vein_id" ]]; then
            run_cli_if_available "seed-propose $vein_id" seed-propose "$vein_id"
        else
            skip "seed-propose — no vein id in mine output"
        fi
    else
        skip "seed-propose — not in binary yet (CP-PM-3 Integrator pending)"
    fi

    run_cli_if_available "mine-prospect retail-pos" mine-prospect retail-pos
    run_cli_if_available "probability-stats" probability-stats

    # CP-PM-5: mine (+ optional seed) → report pack → assert Probability Outlook section
    run_cli "report (post-mine)" report
    assert_probability_outlook
}
