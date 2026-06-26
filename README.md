# BIOTEKENGINE v1.0.0-OMEGA

## Autonomous Adversarial Security Research Platform

**PROPRIETARY SOFTWARE — ALL RIGHTS RESERVED**

Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH

---

### What This Is

BIOTEKENGINE is a unified, monolithic Rust application that functions as a
living, learning digital organism for authorized penetration testing and
security auditing. All modules share a single memory space through the central
`Biomind` organism. Nothing is containerized. Everything grows together.

### Architecture (The Organism)

| Organ | Module | Function |
|-------|--------|----------|
| Brainstem | `genesis_kernel` | Self-introspection, activation safeguards |
| Memory | `hypergraph_cortex` | Living knowledge graph (petgraph + sled) |
| Immune Filter | `quantum_ml` | Probabilistic error correction, confidence collapse |
| Cognition | `local_ai` | Dolphin 3.0 GGUF bridge via Ollama |
| Nervous System | `aether_core` | Broadcast message bus between all organs |
| Imagination | `dreaming_engine` | Predictive adversarial simulation |
| Muscle | `swarm_forge` | On-the-fly tool generation |
| Hands | `swarm/` | Scout, Forge, Phantom, Scribe bots |
| Immune System | `the_healer` | Bot resurrection, corruption purge |
| DNA Archive | `the_vault` | Immutable encrypted audit trail |
| Hardware | `hardware_interface` | Zebra/Android/iOS lab device testing (stub) |

### Build

```bash
# Recommended when /tmp is full:
export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target
mkdir -p "$TMPDIR"

cargo build --release
# Binary: ./target/release/biotekengine
```

Or use the fish helper (update `PROJ_PATH` inside if needed):

```bash
chmod +x build.fish
./build.fish
```

### Configuration

Runtime loads `config/biotekengine.toml` (schema in `src/config.rs`).
If CLI fails with a TOML parse error, align the file with
`docs/e2e-config.example.toml`.

### Commands

All commands use the release binary or `cargo run --`:

```bash
# Initialize with authorized scope file
./target/release/biotekengine init ./config/scope.txt

# Core organism
./target/release/biotekengine dream
./target/release/biotekengine swarm <target>
./target/release/biotekengine heal
./target/release/biotekengine speak "analyze the hypergraph"

# Reports, patches, dry runs
./target/release/biotekengine report
./target/release/biotekengine patch-gen
./target/release/biotekengine patch-apply <patch_id>
./target/release/biotekengine patch-batch
./target/release/biotekengine dry-self
./target/release/biotekengine dry-dummy <target>
./target/release/biotekengine dry-all
./target/release/biotekengine learn

# Knowledge & search
./target/release/biotekengine knowledge "<query>"
./target/release/biotekengine search "<query>" --limit 10

# Predictive engine
./target/release/biotekengine predict <stack>
./target/release/biotekengine predict-anything <target>
./target/release/biotekengine predict-social <topic>
./target/release/biotekengine predict-market <indicator>
./target/release/biotekengine predict-adoption <technology>

# Probability mining (Phase PM — see docs/PROBABILITY_MINING.md)
./target/release/biotekengine mine <domain> <target>          # CP-PM-2 wired
./target/release/biotekengine mine-prospect <pattern>         # CP-PM-2 wired
./target/release/biotekengine probability-stats                 # CP-PM-2 wired
# CP-PM-3 pending Integrator: seed-propose <vein_id>, seed-list, vein-list

# Business / POS
./target/release/biotekengine prospects
./target/release/biotekengine pos-audit <target>

# Model registry
./target/release/biotekengine model add <path> [--name <name>]
./target/release/biotekengine model list

# Lab forge
./target/release/biotekengine lab build <template_id> <name>
./target/release/biotekengine lab list

# Approval gate
./target/release/biotekengine pending
./target/release/biotekengine approve <approval_id>
./target/release/biotekengine deny <approval_id>

# GUI + nervous system (static :8080, WebSocket :8765, metrics :9090)
./target/release/biotekengine gui

# Ops
./target/release/biotekengine health
./target/release/biotekengine export-dot <output.dot>
./target/release/biotekengine backup
./target/release/biotekengine execute <task_type> <target> <payload>
```

### Ollama Setup (Dolphin 3.0 GGUF)

```bash
echo "FROM /home/ko-terminal/AI/models/dolphin3.0-llama3.2-3b-q4_k_m.gguf" > ~/Modelfile
ollama create dolphin3.0-llama3.2-3b -f ~/Modelfile
ollama run dolphin3.0-llama3.2-3b
```

### Legal

This software is proprietary and confidential. Unauthorized use, distribution,
or reverse engineering is strictly prohibited. Licensed exclusively for
authorized security research with explicit written permission.

See `LEGAL/LICENSE_PROPRIETARY` for full terms.

---

## Runbook

### Integration Verification

```bash
chmod +x scripts/e2e.sh
./scripts/e2e.sh
```

The script builds release, validates config schema, then smoke-tests
`init`, `model list`, `lab list`, `health`, `pending`, and `search`.
Exit `0` = full pass; `2` = build OK but config/CLI skipped.

Manual spot checks:

```bash
export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target
cargo build --release
./target/release/biotekengine model list
./target/release/biotekengine lab list
./target/release/biotekengine gui   # http://localhost:8080  ws://localhost:8765
curl -s http://localhost:9090/metrics | head
```

### Audit & Checkpoints

- Integration matrix: `docs/CHECKPOINTS.md` (CP-55 complete; **Phase PM** CP-PM-1→5 active)
- Probability mining design: `docs/PROBABILITY_MINING.md`
- Active multitask roster: `docs/BUILD_ROLES.md`
- OMEGA gap sign-off (CP-17): `docs/OMEGA_AUDIT.md`
- Module graft map: `docs/MODULE_MANIFEST.md`

### Troubleshooting

- **Build failures**: Archive modules must compile; see `docs/MODULE_MANIFEST.md`.
- **TOML parse error on startup**: `config/biotekengine.toml` must match
  `docs/e2e-config.example.toml` (fields: `genesis`, `cortex`, `ai`, `swarm`, `vault`).
- **WS connection**: Ensure ports `8080` and `8765` are free before `gui`.
- **Metrics**: Prometheus scrape target `http://localhost:9090/metrics` when GUI mode is running.
