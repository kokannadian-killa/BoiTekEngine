# BIOTEKENGINE Module Manifest (Scout audit)

Generated from read-only exploration. All 60 `src/*.rs` files are declared in `main.rs`; 16 require compile fixes and logic integration.

| Module | Fix type | Graft CP | ArchiveFixer batch |
|--------|----------|----------|-------------------|
| `rbac.rs` | Minor syntax/import | CP-11 | A |
| `sanitize.rs` | Clean | CP-11 | A |
| `metrics_exporter.rs` | Minor syntax/import | CP-12 | B |
| `webhook_dispatcher.rs` | base64 0.22 API update | CP-12 | B |
| `alerting.rs` | Minor syntax/import | CP-12 | B |
| `search_index.rs` | Minor syntax/import | CP-12 | B |
| `graphviz_export.rs` | Minor syntax/import | CP-12 | B |
| `pattern_recognizer.rs` | Finding field alignment | CP-13 | B/C |
| `akashic_ledger.rs` | Minor syntax/import | CP-19 | D |
| `noospheric_cortex.rs` | Minor syntax/import | CP-20 | D |
| `chrysalis_protocol.rs` | Minor syntax/import | CP-21 | D |
| `symbiogenesis.rs` | Minor syntax/import | CP-22 | D |
| `aesthetic_void.rs` | Minor syntax/import | CP-23 | D |
| `probability_mining.rs` | Minor syntax/import | CP-24 | D |
| `mythogenesis_engine.rs` | Minor syntax/import | CP-25 | D |
| `liminal_interface.rs` | Minor syntax/import | CP-26 | D |

**Highest integration risk:** `pattern_recognizer.rs` — verify against `hypergraph_cortex::Finding` fields.

**Dependencies:** All required crates already in `Cargo.toml`.

---

## CP-29 Readiness (Scout audit — 2026-06-26)

**HEAD:** `11fe902` (`checkpoint-cp28-project-complete`)  
**CP-29 scope:** Git Trail — commit specialist + integrator delta, realign CP-12→CP-28 tags, tag `checkpoint-cp29-git-trail`.

### Uncommitted files

| Path | Owner role |
|------|------------|
| `config/biotekengine.toml` | DocPolisher / Integrator |
| `scripts/e2e.sh` | Tester |
| `src/actor_model.rs` | Integrator |
| `src/biomind.rs` | Integrator |
| `src/client_prospector.rs` | BusinessForge |
| `src/interaction_router.rs` | Integrator |
| `src/main.rs` | Integrator |
| `src/pos_audit.rs` | BusinessForge |
| `src/report_generator.rs` | ReportBuilder |
| `src/swarm/mod.rs` | Integrator |
| `src/swarm/scribe.rs` | ReportBuilder |
| `scripts/smoke/` (untracked) | Tester |

(+1348 / −247 lines vs `11fe902`; do not commit `target/` or `.biotekengine/` runtime artifacts.)

### Tag misalignment

- `checkpoint-cp29-git-trail`: **not present**
- CP-28 tag predates uncommitted CP-14→16 integrator wiring (+1348 LOC delta)
- CP-12→CP-28 tags may not point at SHAs that include post-cp28 body work — **realign after commit**

### Integrator wiring (`src/` grep + hotspot audit)

| Signal / gate | @ cp28 HEAD | Working tree |
|---------------|-------------|--------------|
| `pub mod scribe` | FAIL | **PASS** |
| `tool_forged` | FAIL | **PASS** |
| `lab_spawned` | FAIL | **PASS** |
| `gui_layout_snapshot` | FAIL | **PASS** |
| `holo_peer_detail` | FAIL | **PASS** |
| `lab_status` / `lab-status` | PARTIAL | **PASS** |
| `Biomind::new(_, event_tx)` | FAIL | **PASS** |
| `cargo build` | PASS @ cp28 | **re-verify** (last full build: FAIL — 9–17 errors mid-wiring) |
| CP-29 commit + tag | FAIL | pending Integrator |

GUI handlers already on disk: `gui/biotekengine.html` (lines ~1059–1085) — `tool_forged`, `lab_spawned`, `gui_layout_snapshot`, `holo_peer_detail`, `audit_report_ready`.

**@ HEAD `11fe902`:** all integrator rows above are **FAIL** except GUI-side CP-15 handlers.

### Specialist READY

| Role | READY | Notes |
|------|-------|-------|
| ReportBuilder | ✓ | `report_generator.rs`, `swarm/scribe.rs` — engagement pack + scribe body done |
| LabBuilder | ✓ | `lab_forge.rs` committed; `lab_status_snapshot_json` consumed by biomind |
| GUIPolisher | ✓ | CP-15 event handlers in `gui/biotekengine.html` |
| BusinessForge | ✓ | `pos_audit.rs`, `client_prospector.rs` in uncommitted delta |
| DocPolisher / Tester | ✓ | `scripts/e2e.sh`, `config/biotekengine.toml` modified |
| Integrator | ☐ | Hotspot wiring in WT; needs green build, commit, tag |
| Scout | ✓ (audit) | This section |
