#!/usr/bin/env bash
# CP-47 hardware stub smoke — emulator mode avoids adb/xcrun on CI hosts.

smoke_hardware() {
    log "CP-47 hardware stub smoke"

    if ! cli_has_subcommand hardware-status; then
        skip "hardware-status — CP-47 Integrator CLI pending"
        return 0
    fi

    local status_out probe_out status_ec=0 probe_ec=0

    status_out="$(
        BIOTEKENGINE_HARDWARE_EMULATOR=1 run_cli_capture hardware-status
    )" || status_ec=$?
    if (( status_ec != 0 )); then
        printf '       %s\n' "$(echo "$status_out" | tail -5)" >&2
        die "hardware-status (exit $status_ec)"
        return 1
    fi
    if echo "$status_out" | grep -qiE 'HARDWARE|emulator=true|Emulator'; then
        ok "hardware-status (emulator)"
    else
        printf '       output tail: %s\n' "$(echo "$status_out" | tail -3)" >&2
        die "hardware-status — expected emulator hardware output"
        return 1
    fi

    if ! cli_has_subcommand hardware-probe; then
        skip "hardware-probe — CP-47 Integrator CLI pending"
        return 0
    fi

    probe_out="$(
        BIOTEKENGINE_HARDWARE_EMULATOR=1 run_cli_capture hardware-probe zebra lab-device
    )" || probe_ec=$?
    if (( probe_ec != 0 )); then
        printf '       %s\n' "$(echo "$probe_out" | tail -5)" >&2
        die "hardware-probe zebra lab-device (exit $probe_ec)"
        return 1
    fi
    if echo "$probe_out" | grep -qiE 'ZEBRA|success=true|emulator=true'; then
        ok "hardware-probe zebra (emulator)"
    else
        printf '       output tail: %s\n' "$(echo "$probe_out" | tail -3)" >&2
        die "hardware-probe — expected Zebra emulator probe output"
        return 1
    fi
}
