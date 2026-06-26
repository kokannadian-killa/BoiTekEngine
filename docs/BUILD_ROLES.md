# Active Multitask Roster — Zero Conflict

Expanded roster for CP-29→CP-55 full-vision roadmap. Each role owns exclusive write paths; parallel waves run only when scopes do not overlap.

---

## Role roster

| Role | Write scope | Never touches |
|------|-------------|---------------|
| **Integrator** | `main.rs`, `biomind.rs`, `Cargo.toml`, `websocket_server.rs`, `interaction_router.rs`, `actor_model.rs`, **all git commits/tags** | Specialist module bodies, `gui/`, `docs/` |
| **ArchiveFix-A** | `rbac.rs`, `sanitize.rs` | Hotspots |
| **ArchiveFix-B** | `metrics_exporter`, `webhook_dispatcher`, `alerting`, `search_index`, `graphviz_export` | Hotspots |
| **ArchiveFix-C** | `pattern_recognizer.rs` | Hotspots |
| **TranscendenceFix-D** ×8 | One file each: `akashic_ledger` … `liminal_interface` | Hotspots, other transcendence files |
| **ReportBuilder** | `report_generator.rs`, `swarm/scribe.rs` | Hotspots |
| **GUIPolisher** | `gui/biotekengine.html` (sole GUI writer) | All `src/` |
| **LabBuilder** | `lab_forge.rs` | Hotspots |
| **DocPolisher** | `docs/*`, `scripts/*`, `README.md` | `src/`, `gui/` |
| **KingdomBuilder** | `deploy/**`, `.github/**` | `src/`, `gui/` |
| **Tester** | `scripts/e2e.sh`, `scripts/smoke/*`, optional `tests/` | Hotspots, module bodies |
| **OmegaAuditor** | `docs/OMEGA_AUDIT.md`, Omega rows in `CHECKPOINTS.md` | `src/` |
| **RuntimeVerifier** | Shell-only: run build/e2e/curl; report PASS/FAIL | No file writes except test logs |
| **ModuleSurgeon** | **One** assigned file per agent: `local_ai.rs`, `hardware_interface.rs`, `hypergraph_cortex.rs`, `autonomous_learner.rs`, `patch_engine.rs` | Hotspots, other modules |
| **BusinessForge** | `pos_audit.rs`, `client_prospector.rs`, `patch_engine.rs` (coordinate with ModuleSurgeon) | Hotspots |
| **Scout** | Read-only inventory → `docs/MODULE_MANIFEST.md` | Everything write |
| **ProbabilityArchitect** | `probability_mining.rs`, `probability_store.rs` | Hotspots, `predictive_engine.rs` body, `client_prospector.rs`, `gui/`, `report_generator.rs`, `docs/` |

### ProbabilityArchitect — charter (Phase PM)

**Owns (write):** vein detection, tree collapse, seed proposals, prospect scoring; sled persistence at `.biotekengine/probability/registry.sled`. Reference doc maintained by DocPolisher: `docs/PROBABILITY_MINING.md`.

**Reads only:** `hypergraph_cortex.rs`, `predictive_engine.rs` (consume `PredictionResult`), `pattern_recognizer.rs`, `noospheric_cortex.rs`, `superposition_store.rs`.

**Never touches:** `main.rs`, `biomind.rs`, `interaction_router.rs`, `websocket_server.rs`, `Cargo.toml`, `predictive_engine.rs` body, `client_prospector.rs`, `gui/`, `report_generator.rs`.

**Accountability:** no RNG prospecting; deterministic detectors; evidence IDs on every vein; typed `SeedAction` proposals; sled persistence; posts **READY: probability_mining.rs** + **READY: probability_store.rs** before Integrator wires commands.

**Integrator (PM phase):** `MineProbability`, `MineProspect`, `ProbabilityStats`; `propose_seed` → approval gate, `extend_prediction` on predict-*, scheduler `ProspectScan` handler, WS events (`probability_vein`, `seed_proposed`, `seed_approved`, `tree_collapsed`); `synthetic_series()` removed from predict paths.

---

## Handoff protocol

1. **Specialist finishes** module file → posts **READY: filename** in commit message
2. **Integrator** adds `mod`, biomind field, WS event — never edits specialist file body
3. **Integrator** runs `cargo build`, creates commit, moves checkpoint tag
4. **Tester** runs partial e2e for that CP before next wave

---

## Forbidden overlaps

- Two agents on same file: **NEVER**
- Parallel writers on `main.rs`, `biomind.rs`, `gui/biotekengine.html`: **NEVER**
- Specialist editing biomind/main/gui: **NEVER**
- Integrator editing archive module bodies: **NEVER**
- DocPolisher editing `src/`: **NEVER**

---

## Multitask execution waves

| Wave | When | Parallel roles | Serial gate |
|------|------|----------------|-------------|
| **R1** | CP-29 start | DocPolisher, OmegaAuditor, Tester | Integrator commits/tags |
| **K1** | CP-33 | KingdomBuilder, DocPolisher | Integrator backup wiring |
| **G1** | CP-37 | Scout (readonly), GUIPolisher | Integrator WS emits |
| **M1** | CP-45 | 5× ModuleSurgeon/TranscendenceFix on distinct files | Integrator graft one-by-one |
| **B1** | CP-53 | ReportBuilder, BusinessForge | Integrator triggers |
| **Final** | CP-55 | RuntimeVerifier + Tester | Integrator tag |
| **PM-1** | After CP-29 | ProbabilityArchitect only | READY before PM-2 |
| **PM-2** | After PM-1 READY | Integrator | MineProbability + predict bridge |
| **PM-3** | PM-2 | Integrator + BusinessForge (optional) | Seed approval + scheduler |
| **PM-4** | PM-3 | GUIPolisher + Integrator (WS) | PROBABILITY tab |
| **PM-5** | PM-4 | ReportBuilder + Tester | Probability Outlook + e2e smoke |

```mermaid
flowchart LR
  subgraph wave1 [Wave1_Parallel]
    OA[OmegaAuditor]
    TB[Tester]
    KB[KingdomBuilder]
  end
  subgraph wave2 [Wave2_Parallel]
    MS1[ModuleSurgeon local_ai]
    MS2[ModuleSurgeon hypergraph]
    RB[ReportBuilder]
    LB[LabBuilder]
  end
  subgraph serial [Serial_Bottleneck]
    INT[Integrator]
  end
  subgraph wave3 [Wave3_Parallel]
    GP[GUIPolisher]
    TD[TranscendenceFix x5]
    BF[BusinessForge]
  end
  wave1 --> INT
  wave2 --> INT
  INT --> wave3
  wave3 --> RV[RuntimeVerifier]
  RV --> CP55[CP55]
```

---

## Currently assigned (Phase PM — CP-PM-1 → CP-PM-5)

| Role | Agent | Owns (write) | CP | Status |
|------|-------|--------------|-----|--------|
| **ProbabilityArchitect** | (delivered) | `probability_mining.rs`, `probability_store.rs` | CP-PM-1 Factual Core | **READY** — awaiting Integrator tag `checkpoint-cp-pm1-factual-core` |
| **Integrator** | (active) | Hotspots, git commits/tags | CP-PM-2→3 Mine Wire + Seed Gate | **ACTIVE** — PM-2 CLI/predict bridge on-disk; PM-3 seed gate + tags pending |
| **DocPolisher** | (active) | `docs/*` | CP-PM docs matrix | **ACTIVE** — `PROBABILITY_MINING.md` aligned; marks CP-PM-1→5 DONE when tags land |
| **GUIPolisher** | (delivered) | `gui/biotekengine.html` | CP-PM-4 PROBABILITY tab | **ON-DISK** — tab + handlers; `seed_*`/`tree_collapsed` WS pending Integrator |
| **ReportBuilder** | (delivered) | `report_generator.rs`, `swarm/scribe.rs` | CP-PM-5 Probability Outlook | **ON-DISK** — outlook section + scribe payload; e2e green + tag pending |
| **Tester** | (active) | `scripts/e2e.sh`, `scripts/smoke/*` | CP-PM-5 e2e smoke | **ACTIVE** — `future.sh` wired; auto-skips until build green |
| **BusinessForge** | (optional) | `client_prospector.rs` | CP-PM-3 prospect enrichment | PARALLEL (optional) |

### Wave PM-1 (ProbabilityArchitect — READY)

```
ProbabilityArchitect ──► probability_store.rs + deterministic detectors + unit tests ✓
                       ──► READY: probability_mining.rs + READY: probability_store.rs
Integrator           ──► tag checkpoint-cp-pm1-factual-core (pending)
DocPolisher          ──► PROBABILITY_MINING.md + CHECKPOINTS evidence ✓
```

### Wave PM-2 (Integrator — on-disk, tag pending)

```
Integrator           ──► MineProbability, mine-prospect CLI, extend_prediction on predict-* ✓
                       ──► synthetic_series removed; tag checkpoint-cp-pm2-mine-wire (pending)
ProbabilityArchitect ──► (read-only) support API fixes only if Integrator reports gaps
DocPolisher          ──► mark CP-PM-1/2 DONE when tags land
```

### Wave PM-3 → PM-5 (serial gates)

```
PM-3  Integrator + BusinessForge (optional) ──► SeedProposal → approval → scheduler (API ✓, wiring pending)
PM-4  GUIPolisher + Integrator WS           ──► PROBABILITY tab ✓; seed/tree WS pending
PM-5  ReportBuilder + Tester + DocPolisher  ──► Probability Outlook ✓; e2e smoke + tags; CP-PM-1→5 DONE when all tags exist
```

```mermaid
flowchart LR
  PA[ProbabilityArchitect PM-1]
  INT[Integrator PM-2-3]
  GP[GUIPolisher PM-4]
  RB[ReportBuilder PM-5]
  PA -->|READY + tag| INT
  INT --> GP
  INT --> RB
```

**Prerequisite met:** CP-29→CP-55 complete; tag `checkpoint-cp55-full-vision-complete` applied.

---

## Phase ownership map (CP-29 → CP-PM-5)

| Phase | CP range | Primary roles |
|-------|----------|---------------|
| **R** Release integrity | CP-29→32 | Integrator, OmegaAuditor, DocPolisher, Tester, RuntimeVerifier |
| **K** Production Kingdom | CP-33→36 | KingdomBuilder, Integrator, ModuleSurgeon(`backup_engine`) |
| **G** Full GUI vision | CP-37→44 | Scout, GUIPolisher, Integrator, BusinessForge, Tester |
| **M** Module runtime depth | CP-45→50 | ModuleSurgeon, TranscendenceFix-D, Integrator |
| **H** Holo + learning | CP-51→52 | Integrator, LabBuilder |
| **B** Business tier | CP-53→55 | ReportBuilder, BusinessForge, Integrator, Tester, DocPolisher |
| **PM** Probability mining | CP-PM-1→5 | ProbabilityArchitect, Integrator, GUIPolisher, ReportBuilder, Tester, DocPolisher |

**Phase PM status:** ACTIVE (on-disk progress across CP-PM-1→5). Becomes **COMPLETE** only when all five `checkpoint-cp-pm*` tags exist and DocPolisher marks CP-PM-1→5 **DONE** in `CHECKPOINTS.md`.
