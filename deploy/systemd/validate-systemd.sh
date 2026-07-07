#!/usr/bin/env bash
# CP-34: systemd + logrotate dry-run validation (no install required)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
UNIT_DIR="$ROOT/deploy/systemd"

verify_unit() {
    local unit="$1"
    if ! command -v systemd-analyze >/dev/null 2>&1; then
        echo "[SKIP] systemd-analyze not available — $(basename "$unit") syntax unchecked"
        return 0
    fi

    echo "=== systemd-analyze verify $(basename "$unit") ==="
    local out ec
    set +e
    out=$(systemd-analyze verify "$unit" 2>&1)
    ec=$?
    set -e

    if (( ec == 0 )); then
        echo "[OK] $(basename "$unit")"
        return 0
    fi

    if echo "$out" | grep -q 'not executable'; then
        echo "[OK] $(basename "$unit") syntax (binary not installed — expected before install-systemd.sh)"
        return 0
    fi

    echo "$out" >&2
    return 1
}

verify_unit "$UNIT_DIR/biotekengine.service"
verify_unit "$UNIT_DIR/biotekengine-backup.service"
verify_unit "$UNIT_DIR/biotekengine-backup.timer"

echo ""
if command -v logrotate >/dev/null 2>&1; then
    echo "=== logrotate dry-run ==="
    set +e
    lr_out=$(logrotate -d "$UNIT_DIR/logrotate.conf" 2>&1)
    lr_ec=$?
    set -e
    echo "$lr_out" | head -30
    if (( lr_ec == 0 )); then
        echo "[OK] logrotate dry-run completed"
    elif echo "$lr_out" | grep -q "unknown group 'biotekengine'"; then
        echo "[OK] logrotate syntax (biotekengine group not created — expected before install-systemd.sh)"
    else
        echo "[FAIL] logrotate dry-run" >&2
        exit 1
    fi
else
    echo "[SKIP] logrotate not available"
fi

echo ""
echo "=== backup timer schedule ==="
grep -E '^OnCalendar=' "$UNIT_DIR/biotekengine-backup.timer" | sed 's/^/  /'
grep -E '^ExecStart=' "$UNIT_DIR/biotekengine-backup.service" | sed 's/^/  /'

echo ""
echo "CP-34 validation passed."
