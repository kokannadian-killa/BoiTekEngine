# BIOTEKENGINE smoke scripts (CP-31 / CP-32)

Modular e2e verification invoked by [`../e2e.sh`](../e2e.sh).

## Lab-host workaround: `TMPDIR` and `CARGO_TARGET_DIR`

Some lab hosts mount `/tmp` with **`noexec`** (Rust test binaries and proc macros fail) or run out of disk space on a small `/tmp` partition. Cargo’s default target dir under `/tmp` can also collide across parallel agents.

**Defaults** (applied by `e2e.sh` and `common.sh` when unset):

| Variable | Default | Purpose |
|----------|---------|---------|
| `TMPDIR` | `$ROOT/.tmp` | `mktemp`, GUI logs, scope stubs |
| `CARGO_TARGET_DIR` | `$ROOT/target` | Release/debug artifacts (`$ROOT/target/release/biotekengine`) |

**Recommended manual export** before any build or e2e run:

```bash
cd /path/to/biotekengine_unified
export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"
cargo build --release
./scripts/e2e.sh
```

**Optional e2e flags** (see `e2e.sh` header):

- `E2E_SKIP_BUILD=1` — use existing release binary
- `E2E_USE_STALE_BIN=1` — continue smoke if `cargo build` fails but a prior binary exists
- `E2E_KILL_STALE=1` (default before live) — kill stale `$BIN` processes to free sled locks / ports
- `E2E_CLEAN_PORTS=1` — same as kill-stale via `pgrep` (legacy alias)

## Suite layout

| File | Checkpoint | Runs when |
|------|------------|-----------|
| `postbuild.sh` | CP-31 | After release build; **no config** required |
| `core.sh` | CP-31 | Config valid: init, model/lab CLI, dry-all, learn, reports |
| `live.sh` | CP-32 | GUI :8080, WS :8765, metrics :9090, report WS event, dry-dummy CLI |
| `future.sh` | CP-PM-2/5 | Probability mining: `mine`/`mine-prospect`/`probability-stats` (wired) → optional `seed-propose` (skips until CP-PM-3 CLI) → `report`; assert `probability_outlook.md` |

## Exit codes

- `0` — all executed checks passed
- `1` — at least one failure
- `2` — build OK but config/live checks skipped (Integrator blocker)

Wait for Integrator **CP-29** commit (green build + valid `config/biotekengine.toml`) before treating a full `./scripts/e2e.sh` run as the CP-31/32 gate.
