#!/usr/bin/env bash
# CP-PM-2 probability mining smoke stubs — disabled until Integrator wires mine CLI.
#
# After CP-PM-2 (checkpoint-cp-pm2-mine-wire), uncomment run_cli lines below and
# remove the leading skip in smoke_future_stubs().

smoke_future_stubs() {
    log "CP-PM-2 probability mining stubs (prep only — commands commented)"

    skip "mine / mine-prospect / probability-stats — enable after CP-PM-2"

    # Integrator CP-PM-2: CLI + interaction_router expose mine, mine-prospect, probability-stats
    # Verify: cargo run -- mine vulnerability apache  (veins + evidence IDs)
    #         cargo run -- probability-stats
    #
    # run_cli "mine vulnerability apache" mine vulnerability apache
    # run_cli "mine-prospect" mine-prospect
    # run_cli "probability-stats" probability-stats
}
