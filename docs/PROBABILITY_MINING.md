# Probability Mining — Reference

**Owner:** ProbabilityArchitect (module) · Integrator (wiring) · DocPolisher (this doc)  
**Status:** Phase PM active — CP-PM-1→5 remain **PENDING** until Integrator applies tags `checkpoint-cp-pm1-factual-core` … `checkpoint-cp-pm5-probability-complete`  
**Persistence:** `.biotekengine/probability/registry.sled` (veins, seeds, trees, proposals, outcomes)

---

## Architecture

Prediction → actionable seed → approval → scheduled execution → measured outcome.

```mermaid
flowchart LR
  Cortex[hypergraph_cortex]
  Noosphere[noospheric_cortex]
  Super[superposition_store]
  Predict[predictive_engine]
  Rig[ProbabilityMiningRig]
  Store[ProbabilityStore]
  Gate[approval_gate]
  Sched[scheduler]
  Cortex --> Rig
  Noosphere --> Rig
  Super --> Rig
  Predict --> Rig
  Rig --> Store
  Rig --> Gate
  Gate --> Sched
```

Integrator builds a read-only `MiningInput` snapshot from live organs before each mine or predict extension. ProbabilityArchitect owns detector logic and store schema; Integrator owns biomind commands, CLI, WS, and scheduler dispatch.

---

## On-disk progress (pre-tag)

| Layer | Delivered | Pending Integrator tag |
|-------|-----------|------------------------|
| **CP-PM-1** Factual core | `probability_mining.rs` deterministic `detect_veins`, `MiningInput` refs, `probability_store.rs` (veins/seeds/trees), unit tests (`cargo test probability`) | `checkpoint-cp-pm1-factual-core` |
| **CP-PM-2** Mine wire | `MineProbability`, `MineProspect`, `ProbabilityStats`; CLI `mine`, `mine-prospect`, `probability-stats`; `build_mining_input`; `extend_prediction` on predict-*; cortex/noosphere series (no `synthetic_series`) | `checkpoint-cp-pm2-mine-wire` |
| **CP-PM-3** Seed gate | `propose_seed`, `SeedProposal`, `SeedAction`, `record_outcome`; `ProbabilityStore` `proposal:`/`outcome:` sled; pending: approval gate, `seed-propose`/`seed-list`/`vein-list` CLI, scheduler handler, WS | `checkpoint-cp-pm3-seed-gate` |
| **CP-PM-4** GUI | PROBABILITY nav tab; `probability_vein` WS on mine; pending: `seed_proposed`, `seed_approved`, `tree_collapsed` WS | `checkpoint-cp-pm4-gui-probability` |
| **CP-PM-5** Reports + e2e | Probability Outlook in `report_generator.rs`; `scripts/smoke/future.sh` in e2e; pending: full green smoke | `checkpoint-cp-pm5-probability-complete` |

DocPolisher marks CP-PM-1→5 **DONE** in `CHECKPOINTS.md` only after all five tags exist.

---

## MiningInput (read-only snapshot)

Integrator builds via `Biomind::build_mining_input(domain, engagement_id)`.

| Field | Source organ | Notes |
|-------|--------------|-------|
| `domain` | CLI / command context | e.g. `vulnerability`, `prospect` |
| `findings` | `hypergraph_cortex` | Includes `age_hours` for TemporalGap |
| `predictions` | cortex predictions | `timeline_kind`: `cert`, `patch`, `timeline` |
| `patterns` | `pattern_recognizer` | Cross-domain pattern refs |
| `noosphere_signals` | `noospheric_cortex` | `variance` from signal entropy |
| `held_hypotheses` | `superposition_store` | Sub-0.7 held hypotheses |
| `taxonomy_node_count` | taxonomy search | Scope coverage for InformationAsym |
| `engagement_id` | optional CLI target | Passed through for report seeds |
| `network_phase` | holo/swarm metrics | `peer_churn`, `partition_risk` |

`MiningInput::has_signals()` — when false, `extend_prediction` skips with an explicit insufficient-data narrative (baseline confidence unchanged).

---

## Vein type → data source

Detectors are **deterministic**: same `MiningInput` → same veins (stable sort by uncertainty, vein-type rank, id). No `thread_rng` in the prospect path. RNG is confined to `simulate_collapse` (Monte Carlo tree exploration), not vein discovery.

| VeinType | Signal source | Evidence ID prefix |
|----------|---------------|-------------------|
| `TemporalGap` | Stale findings (≥72h), cert/patch/timeline predictions | `finding:`, `prediction:` |
| `InformationAsym` | High-severity findings vs taxonomy coverage | `finding:` |
| `BehavioralChaos` | Noosphere signals with variance ≥0.25 | `signal:` |
| `NetworkPhase` | `network_phase.peer_churn` or `partition_risk` ≥0.3 | `network:churn:`, `network:partition:` |
| `CryptoWeakness` | Crypto/TLS/cert/cipher findings + patterns | `finding:`, `pattern:` |
| `EntropyGradient` | Hypotheses held below 0.7 confidence | `hypothesis:` |

Vein IDs are SHA256-derived: `vein-{hex8}` from domain + vein type + sorted evidence.

### Detector thresholds (constants)

| Constant | Value | Used by |
|----------|-------|---------|
| `STALE_FINDING_HOURS` | 72 | TemporalGap |
| `MIN_SEVERITY` | 0.4 | InformationAsym |
| `COVERAGE_GAP_RATIO` | 0.15 | InformationAsym |
| `CHAOS_VARIANCE_THRESHOLD` | 0.25 | BehavioralChaos |
| `NETWORK_CHURN_THRESHOLD` | 0.3 | NetworkPhase |
| `ENTROPY_HOLD_THRESHOLD` | 0.7 | EntropyGradient |

---

## Core API (`ProbabilityMiningRig`)

| Method | Purpose |
|--------|---------|
| `mine_from_input(&MiningInput)` | Full deterministic mine pass; persists veins |
| `mine_prospect(pattern, &MiningInput)` | Mine + `rank_prospects_from_veins` |
| `extend_prediction(PredictCommand, target, baseline, &MiningInput)` | Additive predict-* extension block |
| `propose_seed(vein_id)` | Typed `SeedProposal` for approval gate |
| `record_outcome(seed_id, …)` | Predicted vs actual for retrocausal loop |
| `plant_seed(…)` | Legacy direct seed plant (Integrator prefers proposal flow) |
| `simulate_collapse(root, iterations)` | Monte Carlo tree (RNG allowed) |
| `stats()` | `MiningStats` — veins/seeds/trees/proposals/outcomes (in-memory max store counts) |

CLI formatters: `format_veins_cli`, `format_prospects_cli`, `format_extension_cli`, `format_proposal_cli`.

---

## SeedAction taxonomy

Integrator dispatches after approval. Risk gates live ops.

| Action | Risk | Purpose |
|--------|------|---------|
| `RunSwarm { target }` | **High** | Live swarm recon — requires approval |
| `RunProspectScan { pattern }` | Medium | Client prospecting scan |
| `RunDryLab { template_id }` | Low | Dry lab; may auto-run on scheduler |
| `RunAutonomousLearning` | Low | Nightly learn hook |
| `ScheduleReport { engagement_id }` | Low | Engagement pack trigger |
| `HoldHypothesis { label }` | Low | Dry-only — no live op |

### Vein type → default seed action

| VeinType | Mapped action |
|----------|---------------|
| `TemporalGap` | `ScheduleReport` (if domain `eng:*`) else `RunProspectScan` |
| `InformationAsym` | `RunSwarm` |
| `BehavioralChaos` | `RunProspectScan { noosphere-chaos }` |
| `NetworkPhase` | `RunSwarm { network:… }` |
| `CryptoWeakness` | `RunDryLab { crypto-entropy-audit }` |
| `EntropyGradient` | `HoldHypothesis` (from first `hypothesis:` evidence) |

---

## Confidence adjustment

`extend_prediction` builds a deterministic tree via `collapse_tree_from_veins` (branch weights from vein `collapse_probability`, no RNG). `compute_adjusted_confidence` combines:

1. Baseline from `predictive_engine`
2. Entropy factor from branch distribution
3. Small vein collapse boost (≤10% of mean collapse probability)

When `MiningInput` is empty, extension is skipped with message: *"insufficient organ data"*.

---

## Persistence (`ProbabilityStore`)

Path: `.biotekengine/probability/registry.sled`

| Key prefix | Type |
|------------|------|
| `vein:` | `ProbabilityVein` |
| `seed:` | `ProbabilitySeed` |
| `tree:` | `ProbabilityTree` |
| `proposal:` | `SeedProposal` (via `save_proposal` / `list_proposals`) |
| `outcome:` | `OutcomeRecord` (via `outcome_record`) |

CP-PM-3 completion still requires Integrator wiring: `seed-propose`/`seed-list` CLI, approval-gate dispatch, scheduler `ProspectScan` → `MineProspect`, and `seed_proposed`/`seed_approved` WS events.

---

## CLI / router commands

### Wired (Integrator)

| Command | BiomindCommand | Notes |
|---------|----------------|-------|
| `mine <domain> <target>` | `MineProbability` | Emits `probability_vein` WS per vein |
| `mine-prospect <pattern>` | `MineProspect` | `mine_prospect` → vein-backed `RankedProspect` list; also reports `client_prospector` match count |
| `probability-stats` | `ProbabilityStats` | `MiningStats` incl. `total_proposals`, `total_outcomes` |

### Pending CP-PM-3 wiring

| Command | Intended behavior |
|---------|-------------------|
| `seed-propose <vein_id>` | `propose_seed` → approval queue + `seed_proposed` WS |
| `seed-list` / `vein-list` | Read store / in-memory rig state |

Existing `predict-*` commands unchanged at the CLI surface; output appends the mining extension block when organ data is sufficient.

---

## WebSocket events

| Event | Status | Payload highlights |
|-------|--------|-------------------|
| `probability_vein` | Wired on `mine` / `mine-prospect` | `id`, `domain`, `vein_type`, `uncertainty_depth`, `evidence_ids` |
| `seed_proposed` | Pending CP-PM-3 | Proposal id, vein_id, action, risk |
| `seed_approved` | Pending CP-PM-3 | Post-approval dispatch ack |
| `tree_collapsed` | Pending CP-PM-4 | `dominant_branch`, entropy |

GUI PROBABILITY tab (`gui/biotekengine.html`) consumes these events; no simulate paths.

---

## Report integration (CP-PM-5)

Every engagement pack writes **Probability Outlook** markdown:

- Artifact: `.biotekengine/reports/{engagement}/probability_outlook.md` (always; e2e asserts this path)
- When Integrator supplies `ProbabilitySummary`: richer outlook body + optional `.biotekengine/reports/{engagement}/probability_summary.json`
- Scribe `audit_report_ready` manifest includes `probability_outlook`; may include `probability_summary_path`

Run `mine` or `mine-prospect` before report generation so outlook sections list vein-backed data.

---

## Evidence rules (anti-regression)

1. **No RNG prospecting** — every vein cites evidence IDs; prospect path uses deterministic detectors only.
2. **Factual confidence** — `adjusted_confidence` from baseline + measured branch entropy + vein collapse weights.
3. **Do not edit `predictive_engine.rs`** — compose via `extend_prediction` only.
4. **Approval gate blocks live seeds** — `RunSwarm` and external prospect outreach require approval; dry labs may auto-run on scheduler.
5. **Replace simulation, don't stack it** — `synthetic_series()` removed from predict-social/market/adoption; use cortex/noosphere series or explicit insufficient-data response.
6. **One writer per file** — ProbabilityArchitect never touches biomind; Integrator never edits vein detector logic.

---

## Verify

```bash
export TMPDIR=$PWD/.tmp CARGO_TARGET_DIR=$PWD/target
cargo test probability                    # CP-PM-1 unit tests
cargo run -- mine vulnerability apache    # CP-PM-2 — veins with evidence IDs
cargo run -- mine-prospect retail-pos      # CP-PM-2 — ranked prospects
cargo run -- probability-stats             # store + in-memory counts
cargo run -- predict-social "topic"        # extension block when data present
./scripts/e2e.sh                           # CP-PM-5 probability smoke (future.sh)
```

Full matrix: `docs/CHECKPOINTS.md`. Role charter: `docs/BUILD_ROLES.md`.

---

## Checkpoints

| CP | Tag | Status |
|----|-----|--------|
| CP-PM-1 | `checkpoint-cp-pm1-factual-core` | PENDING (on-disk READY; tag not applied) |
| CP-PM-2 | `checkpoint-cp-pm2-mine-wire` | PENDING (CLI + predict bridge on-disk; tag not applied) |
| CP-PM-3 | `checkpoint-cp-pm3-seed-gate` | PENDING (API + proposal/outcome sled on-disk; approval/CLI/scheduler/WS wiring incomplete) |
| CP-PM-4 | `checkpoint-cp-pm4-gui-probability` | PENDING (tab + partial WS; tag not applied) |
| CP-PM-5 | `checkpoint-cp-pm5-probability-complete` | PENDING (outlook + e2e hook on-disk; tag not applied) |
