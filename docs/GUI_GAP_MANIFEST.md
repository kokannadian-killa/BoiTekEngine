# GUI Gap Manifest — CP-37 Scout

**Generated:** 2026-06-26  
**Scout role:** read-only inventory  
**Canonical archive:** `PartsRaedyForINTEGRATION/biotekengine_Part3/biotekengine_unified/gui/aethermind.html` (1530 lines)  
**Live target:** `gui/biotekengine.html` (1914 lines pre-CP-38→44 merge)

---

## Summary

| Metric | Archive (Part3) | Live (pre-merge) | Delta |
|--------|-----------------|------------------|-------|
| Lines | 1530 | 1914 | Live **+384** (live WS/holo ahead) |
| `KNIFE_DATA` static seeds | 20 | 20 | Parity |
| `simulate()` / random holo churn | **Present** | **Absent** | Live correct — keep live |
| Live `holo_update` handler | Absent | Present | Live ahead |
| Dynamic tab / knife WS wiring | Absent | Present | Live ahead |
| Top nav seed tabs | DISCOVERY … BRIDGE (5) | DISCOVERY … BRIDGE (5, wrong labels) | Needs MSR/POS/SCRIPTURE seed |
| MSR / POS dashboard panels | Absent (archive) | Absent | **Gap — CP-42** |
| Model register UI | Absent | Absent | **Gap — CP-40** |
| Scripture / symbio / liminal UI | Absent | Absent | **Gap — CP-41** |
| Peer ABSORB / shard feedback | Absent | Partial (Inspect/Abort only) | **Gap — CP-43** |

**Verdict:** Live file is a **three-way merge base** — retain all live WebSocket + holo paths; import ecosystem seed tabs and transcendence/business panels from master-plan spec; **never** re-import archive `simulate()` paths.

---

## A. Present in live only (KEEP — do not regress)

| Feature | Evidence in `biotekengine.html` |
|---------|----------------------------------|
| BIOTEKENGINE branding | Title, nav, event strings |
| `unwrapWSMessage()` | Nested `event` envelope parsing |
| `holo_update` → `applyHoloUpdate()` | Live cube peer sync |
| `gui_layout_snapshot` / `gui_tab_spawned` | `rebuildTopTabs`, `ensureCategoryTab` |
| `tool_forged` → `registerKnife()` | Dynamic knife rows |
| `lab_spawned` → `registerDryTests()` | DRY TESTS chip row |
| `holo_peer_detail` → peer tooltip menu | Inspect / Abort / Trace / Pin |
| `audit_report_ready` | Post-audit modal |
| Peer tooltip CSS | `.peer-tooltip`, `.peer-menu-actions` |
| Export toolbar | DOT / D3 / Meili / ES |
| Left tabs INTG / SCHD | Integrations + scheduler panels |
| Right tabs METRICS / SEARCH | Prometheus preview + search |
| `applyLiveHolo()` (no `simulate()`) | Draw loop uses WS-only holo |

---

## B. Present in archive only (DO NOT MERGE simulate paths)

| Feature | Archive location | Merge decision |
|---------|------------------|----------------|
| `function simulate()` | ~L1390 | **REJECT** — random dot state churn |
| `updateMetricsSim()` | ~L1418 | **REJECT** — fake CPU/memory from dot states |
| `simulate()` in draw loop | ~L1434 | **REJECT** |
| ÆTHERMIND branding | title, events | **REJECT** — use BIOTEKENGINE |
| Static hardcoded metrics | bottom bar | **REPLACE** with WS `metrics` / `state` only |

Archive and live share identical **20-knife** `KNIFE_DATA` seed set (NUDGE … SEARCH INDEX).

---

## C. Master-plan gaps (neither file complete — CP-38→44 work)

Reference: ecosystem plan § BIOTEKENGINE GUI — locked UX; CP-29 roadmap Phase G.

### CP-38 — Merge base layout

| Item | Status pre-merge | Action |
|------|------------------|--------|
| Three-zone layout (left / cube / right) | Done | Keep |
| Command bar (DREAM/HEAL/SWARM/REPORT) | Partial (no LEARN/PATCH/FORGE) | Add missing cmds |
| Tool forge modal | In `gui/aethermind.html` v2 only | Port modal, wire `forge` WS |
| Prospects left tab | In v2 only | Add PROSPECTS tab |

### CP-39 — Knives + dynamic tabs

| Item | Status | Action |
|------|--------|--------|
| `registerKnife` on `tool_forged` | Done | Keep |
| `ensureCategoryTab` on spawn | Done | Keep |
| Dynamic left category tabs | Partial | Extend `switchLeftTab` for spawned categories |
| Knife tooltip actions | Missing | Add forge/run actions on tooltip |

### CP-40 — Model register UI

| Item | Status | Action |
|------|--------|--------|
| TERMINAL tab panel | Shell only | Add GGUF path + name form → `model_add` |
| KNOWLEDGE register knife row | Missing | Add REGISTER MODEL knife → `model_add` |
| `model_list` display | Missing | Render list from WS response |

Router actions ready: `model_add`, `model_list` (`interaction_router.rs`).

### CP-41 — Transcendence tabs

| Item | Status | Action |
|------|--------|--------|
| SCRIPTURE top tab | Missing | Panel → `generate_scripture` |
| BRIDGE symbiogenesis panel | Tab label only | Partners list, register, handshake, fuse |
| Liminal wraith overlays | Missing | CSS overlay + `liminal_record` on peer hover |

Router actions ready: `generate_scripture`, `symbio_*`, `liminal_record`.

### CP-42 — POS / MSR panels

| Item | Status | Action |
|------|--------|--------|
| MSR SUITE top tab | Missing (live had INTEGRATIONS) | MSR metrics + engagement tier summary |
| POS VAULT top tab | Missing | Terminal register + `pos_audit` run + findings list |

Router action ready: `pos_audit`.

### CP-43 — Holo peer interactions

| Item | Status | Action |
|------|--------|--------|
| Click dot → menu | Done | Keep |
| ABSORB / shard absorption | Missing | Add button → `holo_peer_action: absorb` |
| Shard feedback toast | Missing | Handle `holo_shard_absorbed` WS |

### CP-44 — Strip simulate paths

| Item | Status pre-merge | Action |
|------|------------------|--------|
| `simulate()` | Not present | Keep absent |
| Random initial dot states | Present (~L1719) | Init all IDLE until `holo_update` |
| `Math.random()` taxonomy counts | Present (~L1440) | Use live `taxonomyStats` from WS |
| Fake progress `setTimeout` in `showProgress` | Present | Indeterminate bar until WS `hideProgress` |
| `updateMetricsSim()` stub | Present (empty) | Remove |

---

## D. Top navigation seed set (ecosystem locked UX)

| Tab ID | Label | Panel purpose |
|--------|-------|---------------|
| `discovery` | DISCOVERY | Default holo + command deck |
| `msr` | MSR SUITE | Managed security review dashboard |
| `pos` | POS VAULT | POS terminal audit + PCI findings |
| `terminal` | TERMINAL | Model register + CLI bridge |
| `scripture` | SCRIPTURE | Mythogenesis sacred texts |
| `bridge` | BRIDGE | Symbiogenesis partner mesh |

Dynamic tabs append via `gui_layout_snapshot.tabs` — not capped at six.

---

## E. WebSocket events — GUI handler matrix

| Event type | Live pre-merge | Required post CP-44 |
|------------|----------------|---------------------|
| `holo_update` | ✓ | ✓ |
| `gui_layout_snapshot` | ✓ | ✓ |
| `gui_tab_spawned` | ✓ | ✓ |
| `tool_forged` | ✓ | ✓ |
| `lab_spawned` | ✓ | ✓ |
| `holo_peer_detail` | ✓ | ✓ |
| `audit_report_ready` | ✓ | ✓ |
| `scripture_result` | ✗ | ✓ |
| `symbio_status` | ✗ | ✓ |
| `pos_audit_result` | ✗ | ✓ |
| `model_list` | ✗ | ✓ |
| `holo_shard_absorbed` | ✗ | ✓ |
| `liminal_wraith` | ✗ | ✓ |

---

## F. Files touched by GUIPolisher (CP-38→44)

| File | Role |
|------|------|
| `gui/biotekengine.html` | Sole write target |
| `docs/GUI_GAP_MANIFEST.md` | This manifest (Scout) |

**Never edit:** `src/` (Integrator owns WS emit parity).

---

## G. Verification checklist (CP-44)

- [x] GUI loads at `:8080` — JS syntax validated (2026-06-26)
- [x] Cube dots idle until `holo_update`; no random state flicker
- [x] `rg simulate\\(` on `gui/biotekengine.html` → zero matches
- [x] Top tabs include DISCOVERY, MSR SUITE, POS VAULT, TERMINAL, SCRIPTURE, BRIDGE
- [x] Register Model form sends `model_add`
- [x] POS panel sends `pos_audit`
- [x] Scripture panel sends `generate_scripture`
- [x] BRIDGE panel sends `symbio_register` / `symbio_status`
- [x] Peer menu includes ABSORB; shard event shows feedback toast
- [x] `tool_forged` adds knife row with tooltip + forge modal output

**Post-merge line count:** ~2547 lines (`gui/biotekengine.html`). Integrator must emit matching WS payloads for full runtime proof.
