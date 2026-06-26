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
| Memory | `hypergraph_cortex` | Living knowledge graph (petgraph) |
| Immune Filter | `quantum_ml` | Probabilistic error correction, confidence collapse |
| Cognition | `local_ai` | Dolphin 3.0 GGUF bridge via Ollama |
| Nervous System | `aether_core` | Broadcast message bus between all organs |
| Imagination | `dreaming_engine` | Predictive adversarial simulation |
| Muscle | `swarm_forge` | On-the-fly tool generation |
| Hands | `swarm/` | Scout, Forge, Phantom, Scribe bots |
| Immune System | `the_healer` | Bot resurrection, corruption purge |
| DNA Archive | `the_vault` | Immutable encrypted audit trail |
| Hardware | `hardware_interface` | Zebra/Android/iOS lab device testing |

### Commands

```bash
# Initialize with authorized scope
./biotekengine init ./config/scope.txt

# Enter dream state — predictive simulation
./biotekengine dream

# Deploy swarm against authorized target
./biotekengine swarm <target>

# Query vault audit trail
./biotekengine vault all

# Run immune diagnostics
./biotekengine heal

# Speak with the AI core
./biotekengine speak "analyze the hypergraph"
```

### Ollama Setup (Dolphin 3.0 GGUF)

```bash
# Create Modelfile
echo "FROM /home/ko-terminal/AI/models/dolphin3.0-llama3.2-3b-q4_k_m.gguf" > ~/Modelfile
ollama create dolphin3.0-llama3.2-3b -f ~/Modelfile
ollama run dolphin3.0-llama3.2-3b
```

### Build

```bash
chmod +x build.fish
./build.fish
```

### Legal

This software is proprietary and confidential. Unauthorized use, distribution,
or reverse engineering is strictly prohibited. Licensed exclusively for
authorized security research with explicit written permission.

See `LEGAL/LICENSE_PROPRIETARY` for full terms.

---

## Runbook

### Integration Verification
To verify the current integration state, run the E2E script:
```bash
./scripts/e2e.sh
```

### Audit & Checkpoints
- Monitor integration progress in `docs/CHECKPOINTS.md`.
- View the OMEGA gap audit in `docs/OMEGA_AUDIT.md`.

### Troubleshooting
- **Build Failures**: Ensure all archive modules are correctly linked in `main.rs`.
- **WS Connection**: Verify port 8765 is not in use before running `gui`.
