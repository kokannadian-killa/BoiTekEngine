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
