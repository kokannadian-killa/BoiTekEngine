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
| **ProbabilityArchitect** | `probability_mining.rs`, `probability_store.rs` (new), `docs/PROBABILITY_MINING.md` | Hotspots, `predictive_engine.rs` body, `client_prospector.rs`, `gui/`, `report_generator.rs` |

### ProbabilityArchitect — charter (Phase PM)

**Owns (write):** vein detection, tree collapse, seed proposals, prospect scoring; sled persistence at `.biotekengine/probability/registry.sled`; vein→data-source mapping doc.

**Reads only:** `hypergraph_cortex.rs`, `predictive_engine.rs` (consume `PredictionResult`), `pattern_recognizer.rs`, `noospheric_cortex.rs`, `superposition_store.rs`.

**Never touches:** `main.rs`, `biomind.rs`, `interaction_router.rs`, `websocket_server.rs`, `Cargo.toml`, `predictive_engine.rs` body, `client_prospector.rs`, `gui/`, `report_generator.rs`.

**Accountability:** no RNG prospecting; deterministic detectors; evidence IDs on every vein; typed `SeedAction` proposals; sled persistence; posts **READY: probability_mining.rs** + **READY: probability_store.rs** before Integrator wires commands.

**Integrator (PM phase):** `MineProbability`, `PlantSeed` → approval gate, `extend_prediction` on predict-*, scheduler `ProspectScan`, WS events (`probability_vein`, `seed_proposed`, `tree_collapsed`); remove `synthetic_series()` from predict paths.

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

## Currently assigned (CP-29→CP-30 wave)

| Role | Agent | Owns (write) | CP | Status |
|------|-------|--------------|-----|--------|
| **Integrator** | (active) | Hotspots, git commits/tags | CP-29 Git Trail | ACTIVE |
| **DocPolisher** | (active) | `docs/*`, `scripts/e2e.sh`, `README.md` | CP-29/30 docs | ACTIVE |
| **OmegaAuditor** | (active) | `docs/OMEGA_AUDIT.md` | CP-30 Omega sign-off | ACTIVE |
| **Scout** | (active) | read-only — `docs/MODULE_MANIFEST.md` | CP-29 verify | ACTIVE |
| **ProbabilityArchitect** | (queued) | `probability_mining.rs`, `probability_store.rs`, `docs/PROBABILITY_MINING.md` | CP-PM-1 | QUEUED (after CP-29) |

### Wave R1 (NOW — parallel, no conflicts)

```
Integrator     ──► commit pending GUI/report/scribe; realign CP-12→CP-28 tags
                 ──► checkpoint-cp29-git-trail
DocPolisher    ──► BUILD_ROLES.md, CHECKPOINTS.md CP-29→55 matrix
OmegaAuditor   ──► OMEGA_AUDIT.md 30/30 PASS/DEFERRED/N/A + evidence
Tester         ──► (queued CP-31) e2e.sh core expansion
Scout          ──► read-only tag/SHA audit; MODULE_MANIFEST freshness
KingdomBuilder ──► (read-only CP-33 prep) deploy/ inventory
```

### Post CP-30

```
Integrator     ──► hand clean tree; begin CP-31 e2e gate
DocPolisher    ──► mark CP-30 DONE; update deferred CP-D* cross-refs
OmegaAuditor   ──► deferral sweep only on new module proofs (CP-45+)
Tester         ──► CP-31 e2e-core then CP-32 e2e-live
```

---

## Phase ownership map (CP-29 → CP-55)

| Phase | CP range | Primary roles |
|-------|----------|---------------|
| **R** Release integrity | CP-29→32 | Integrator, OmegaAuditor, DocPolisher, Tester, RuntimeVerifier |
| **K** Production Kingdom | CP-33→36 | KingdomBuilder, Integrator, ModuleSurgeon(`backup_engine`) |
| **G** Full GUI vision | CP-37→44 | Scout, GUIPolisher, Integrator, BusinessForge, Tester |
| **M** Module runtime depth | CP-45→50 | ModuleSurgeon, TranscendenceFix-D, Integrator |
| **H** Holo + learning | CP-51→52 | Integrator, LabBuilder |
| **B** Business tier | CP-53→55 | ReportBuilder, BusinessForge, Integrator, Tester, DocPolisher |
| **PM** Probability mining | CP-PM-1→5 | ProbabilityArchitect, Integrator, GUIPolisher, ReportBuilder, Tester, DocPolisher |

**Prerequisite:** CP-29 Integrator pass should land first (green build, config fixed) so PM wiring does not fight partial biomind refactors.
