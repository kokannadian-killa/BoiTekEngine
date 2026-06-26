# Probability Mining — Design Stub

**Owner:** ProbabilityArchitect  
**Status:** CP-PM-1 pending — stub for vein→data-source mapping and seed taxonomy  
**Persistence:** `.biotekengine/probability/registry.sled`

---

## Problem (current state)

`probability_mining.rs` has strong types (`ProbabilityVein`, `ProbabilitySeed`, `ProbabilityTree`, `extend_prediction`) but prospects with RNG and is never called from `biomind.rs`. Predict paths still use `synthetic_series()`. Target: prediction → actionable seed → approval → scheduled execution → measured outcome.

---

## Vein type → data source

Every vein must cite evidence IDs (finding UUIDs, prediction IDs, feed keys, hypothesis labels). Detectors are deterministic: same `MiningInput` snapshot → same veins (stable sort, no `thread_rng` in prospect path).

| VeinType | Real signal source |
|----------|-------------------|
| `TemporalGap` | Finding ages, cert/patch timeline predictions, scheduler last-run gaps |
| `InformationAsym` | Scope coverage vs finding severity in cortex |
| `BehavioralChaos` | Noosphere social/market signal variance |
| `NetworkPhase` | Holo/swarm peer churn metrics (passed in input metadata) |
| `CryptoWeakness` | Crypto-related findings + entropy gradient from vault commits |
| `EntropyGradient` | Superposition hypotheses stuck below 0.7 |

---

## MiningInput (read-only snapshot)

Integrator builds; ProbabilityArchitect consumes.

| Field | Source organ |
|-------|--------------|
| `findings` | `hypergraph_cortex` — id, severity, title, discovered_at |
| `predictions` | `predictive_engine` results |
| `patterns` | `pattern_recognizer` |
| `noosphere_signals` | `noospheric_cortex` |
| `held_hypotheses` | `superposition_store` |
| `taxonomy_node_count` | cortex / taxonomy |
| `engagement_id` | optional engagement context |

---

## SeedAction taxonomy (Integrator dispatches after approval)

| Action | Purpose |
|--------|---------|
| `RunSwarm { target }` | Live swarm recon — requires approval |
| `RunDryLab { template_id }` | Dry lab execution |
| `RunAutonomousLearning` | Nightly learn loop hook |
| `RunProspectScan { pattern }` | Client prospecting veins |
| `ScheduleReport { engagement_id }` | Engagement pack trigger |
| `HoldHypothesis { label }` | Dry-only — no live op |

---

## CLI / router commands (Integrator adds)

- `mine <domain> <target>` — full mine pass
- `mine-prospect <pattern>` — client prospecting veins + ranked prospects
- `probability-stats` — MiningStats + store counts
- `seed-propose <vein_id>` — create proposal → approval queue
- `seed-list` / `vein-list` — read store
- Existing `predict-*` — unchanged CLI surface; output appends mining extension when data sufficient

---

## Evidence rules

1. No RNG prospecting — every vein cites evidence IDs.
2. `adjusted_confidence` derived from predictor baseline + measured entropy from real branch weights.
3. Approval gate blocks live seeds (`RunSwarm`, external prospect outreach); dry labs may auto-run on scheduler.
4. Do not edit `predictive_engine.rs` — compose via `extend_prediction` only.
5. Replace `synthetic_series()`, do not stack simulation on top of it (CP-PM-2 success criterion).

---

## Checkpoints

| CP | Tag | Primary deliverable |
|----|-----|---------------------|
| CP-PM-1 | `checkpoint-cp-pm1-factual-core` | `probability_store.rs`, deterministic detectors, unit tests |
| CP-PM-2 | `checkpoint-cp-pm2-mine-wire` | Integrator: `MineProbability`, predict bridge, CLI |
| CP-PM-3 | `checkpoint-cp-pm3-seed-gate` | Seeds → approval → scheduler |
| CP-PM-4 | `checkpoint-cp-pm4-gui-probability` | PROBABILITY nav tab + WS events |
| CP-PM-5 | `checkpoint-cp-pm5-probability-complete` | Probability Outlook in engagement pack + e2e smoke |

Full matrix: `docs/CHECKPOINTS.md`. Role charter: `docs/BUILD_ROLES.md`.
