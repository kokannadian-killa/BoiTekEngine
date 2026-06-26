# Active Multitask Roster — Zero Conflict

## Currently running / assigned

| Role | Agent | Owns (write) | CP | Status |
|------|-------|--------------|-----|--------|
| **Integrator** | eb1a6450 | main.rs, biomind.rs, Cargo.toml, websocket_server.rs, interaction_router.rs, actor_model.rs | CP-12→28 wire | ACTIVE |
| **ArchiveFix-B** | (launch) | metrics_exporter, webhook_dispatcher, alerting, search_index, graphviz_export | CP-12 compile | ACTIVE |
| **ReportBuilder** | (launch) | report_generator.rs, swarm/scribe.rs | CP-14 body | ACTIVE |
| **GUIPolisher** | (launch) | gui/biotekengine.html | CP-15 handlers | ACTIVE |
| **LabBuilder** | (launch) | lab_forge.rs | CP-16 sled | ACTIVE |
| **TranscendenceFix-D** | (launch) | ONE file per subagent below | CP-19→26 prep | QUEUED |

## Handoff protocol

1. **Specialist finishes** module file → posts "READY: filename" in commit message
2. **Integrator** adds `mod`, biomind field, WS event — never edits specialist file body
3. **Integrator** runs `cargo build`, tags checkpoint
4. **Tester** runs verify after each tag (scripts/e2e.sh partial)

## Forbidden overlaps

- Two agents on same file: NEVER
- Specialist editing biomind/main/gui: NEVER
- Integrator editing archive module bodies: NEVER
- DocPolisher editing src/: NEVER

## Phase B parallel (NOW)

```
Integrator     ──► hotspot wiring CP-12 (after ArchiveFix-B ready)
ArchiveFix-B   ──► 5 nervous modules compile fixes
ReportBuilder  ──► engagement pack (parallel, no hotspot)
GUIPolisher    ──► WS event handlers (parallel, no src)
LabBuilder     ──► registry.sled (parallel, no hotspots)
```

## Phase C parallel (after CP-12 tag)

```
ArchiveFix-C   ──► pattern_recognizer.rs only
TranscendenceFix-D × 8 ──► one module per agent (akashic…liminal)
Integrator     ──► graft one module per CP-19..26
Tester         ──► curl :9090/metrics, e2e partial
```
