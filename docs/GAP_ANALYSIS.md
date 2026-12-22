# NEXUS — Gap Analysis & Severity Prioritization

**Baseline Commit:** `6073bae` · **Last Updated:** 2026-12-22 (`S0-P0.3-05`)  
**Total Findings Audited:** `33` (`10` `BUG-*`, `20` `DEBT-*`, `3` `SEC-*`) — see [S0_P0_3_02](stage0_recovery/S0_P0_3_02_DEFECT_CLASSIFICATION.md)

---

## 1. Executive Summary
NEXUS has a **clean, well-structured, acyclic, zero-CVE Rust core** (`21` crates, `15,791` LOC, `81/81` tests passing) and a **clean, honest Material 3 Flutter shell** (`12` files, `1,738` LOC, `13/13` tests passing, zero fake data).

The **core recovery gap is NOT rewriting the architecture** — it is **connecting the engine to the UI**, **fixing two real search/indexer bugs**, and **replacing the `7` `Unavailable*` + `2` `InMemory*` boundaries with real native backends, OS adapters, and a self-hosted relay**.

---

## 2. Priority Tiers (Root-Cause & Dependency Order)

### P0 — Critical Unblockers (Must Fix First)
| Rank | ID(s) | Root-Cause Gap | Unblocks | Target Stage |
|---:|---|---|---|---|
| 1 | `BUG-004`, `DEBT-007` | `flutter_rust_bridge.yaml` broken (`crate::api` missing, wrong `io_directory`), `pubspec.yaml` lacks FRB, `nexus-frb-glue` is `rlib` (MinGW PE 65,535-symbol cap) | All Rust ↔ Flutter communication | `S2-P2.1` |
| 2 | `BUG-002` | `nexus-api` exports only `2` functions (`registered_modules`, `get_contract_info`); `0` domain calls across 19 core deps | All 16 UI views | `S2-P2.2` |
| 3 | `BUG-001`, `BUG-006` | Flutter hardcodes `UnlinkedEngineRepository()`; `NexusEngineRepository` has 2 members; `FileRef.toJson()` drops `content_hash` | Live app operation | `S2-P2.3` |

### P1 — High-Impact Core Product Correctness & Usability
| Rank | ID(s) | Gap | Target Stage |
|---:|---|---|---|
| 4 | `BUG-008` | `sync_outbox_batch`/`rebuild_from_store` index empty `""` body; `index_storage_root` overwrites `volume_uuid`/`sync_enabled` | `S3-P3.2` / `S4-P4.1` |
| 5 | `BUG-007`, `BUG-010` | Missing OS volume enumeration, Trash/restore, undo runner, paginated `list_dir`, rename reconciliation, `notify` error propagation | `S3-P3.1`–`P3.3` |
| 6 | `BUG-005` | `14/16` UI views render static `NexusEmptyState(planned)` cards | Stages 2–9 |
| 7 | `BUG-003` | `7` `Unavailable*` backends (PDF/Office/OCR, decoders/STT, LLM/embedder/reranker, media exporters) | Stages 4–6 |
| 8 | `DEBT-020` | Missing OS keystores, self-hosted relay/TLS + pull sync, WASM plugin sandbox, persistent workflow daemon, SQLite job queue, OS thermal/battery probes | Stages 3, 7, 8 |

### P2 — Medium Quality, Security Hardening & Foundation Hygiene
- `DEBT-001` (`pubspec.yaml` `1.0.0+1` vs `0.1.0` drift), `DEBT-004` *(now resolved by `S0-P0.3-03`–`05`!)*, `DEBT-005` (`6073bae` live CI re-run), `DEBT-008` (8 crates without `tests/*.rs`), `DEBT-010` (router, persistence, `l10n`, drag/drop, shortcuts), `DEBT-013` (floating Rust toolchain, uncached `cargo-deny`), `DEBT-014` (`release.yml` gates/signing), `DEBT-016` (update `ACCEPTANCE_MATRIX.md`), `DEBT-017` (SQLite encryption at rest), `DEBT-018` (`InMemoryConsentGate` → SQLite, live LLM evals, KG extractor), `SEC-003` (SHA-pin 24 Actions `uses:` refs), `BUG-009` (`now_ms=0`, snippets/facets/cancel/pagination/bulk writer).

### P3 — Low Polish & Maintenance
- `DEBT-002` (`.gitattributes`), `DEBT-003` (stale `README.md`/`TODO.md` lines), `DEBT-006` (`*.nxrs` in `.gitignore`), `DEBT-009` (2 `#[allow]`, 6 duplicate transitive crates, unused `Unicode-DFS-2016`), `DEBT-011`/`012` (legacy labels in rules/skills, `nexus-frb-glue` owner, runbook depth), `DEBT-015` (persistent `CARGO_TARGET_DIR`), `DEBT-019` (`UnavailableFormatEditor` error code, legacy encodings).

---

## 3. Recommended Execution Sequence
1. **Stage 1 (`P1.1`–`P1.3`):** Low-risk hygiene fixes (`DEBT-001/002/003/006/009/011/015`), CI hardening (`SEC-003`, `DEBT-013/014`), and verify `6073bae` live on GitHub Actions (`DEBT-005`).
2. **Stage 2 (`P2.1`–`P2.3`):** Fix `BUG-004` + `DEBT-007` (FRB 2.13.0 codegen & linking), build full `nexus-api` surface (`BUG-002`), wire Flutter live repository (`BUG-001/006`).
3. **Stage 3 (`P3.1`–`P3.3`):** Fix `BUG-007/008/010` — make real volume browsing, indexing, live watching, Trash/undo work end-to-end.
4. **Stage 4–5:** Search (`BUG-008/009`), previews, SPDX-clean native PDF/Office/OCR/media/STT/embedding/LLM backends (`BUG-003`, `OQ-08`), persistent consent (`DEBT-018`), AI Workspace & KG UI.
5. **Stage 6–8:** Unified editors UI, org/storage/workflows UI, SQLite encryption (`DEBT-017`), OS keystores, self-hosted E2E relay (`DEBT-020`).
6. **Stage 9–11:** Cross-platform runtime validation, UX/a11y/l10n, real benchmarks/fuzzing/E2E, signing & production release.


---

## 4. Stage 11 Recovery Resolution Update (`S11-P11.2-01`, 2026-12-22 — Historical Stage 0 Snapshot Above Preserved)

- **Resolved across Stages 1–10:**
  - `BUG-001` / `BUG-002` / `BUG-005` / `BUG-006`: `nexus-api` expanded to full `EngineSession` (`engine.rs`, `slice2.rs`, `slice3.rs`), `RustBridgeEngineRepository` wired with honest fallbacks, `FileRef.contentHash` fixed, and **`16/16` Flutter views** exhaustively wired (`_buildPlannedView` removed).
  - `BUG-007` / `BUG-008` / `BUG-009` / `BUG-010`: OS volume detection, pagination, safe ops/undo, Tantivy `text_excerpt` preservation, snippets/facets/offset/cancel, `notify` `WatchHealth` propagation, and 1-to-1 SHA-256 rename reconciliation.
  - `DEBT-001` / `002` / `003` / `006` / `011` / `013` / `018`: Version parity (`0.1.0` / `0.1.0+1`), `.gitattributes`, `*.nxrs`, pinned Rust `1.99.1`, cached `cargo-deny`/`audit`, SQLite-persisted `consent_grants`, and clean `README`/`PROJECT_STATUS` sync.
  - Local `DiskRelay` (zero-knowledge opaque `NXE1`/`NXM1` blobs), `VaultEnvelope` rotation/revocation, `StoredOfficeEditor` (method-0 `.docx`/`.odt`/`.xlsx`), pure-safe `wav_pcm.rs`, and `EC-16` workflow dry-run firewall implemented and tested.
- **Still Open Pre-GA (see [S11_RELEASE_READINESS.md](release/S11_RELEASE_READINESS.md)):**
  - `DEBT-007` (FRB `2.13.0` codegen refresh & MSVC `cdylib` symbol export linking for newer Stage 3–9 endpoints)
  - `BUG-003` / `ENV-05` (native PDF, DEFLATE Office, OCR, STT, local LLM/embedder, video transcode backends)
  - `DEBT-017` (SQLite encryption at rest), `DEBT-020` (WAN TLS/QUIC sync relay server + WASM plugin sandbox)
  - `ENV-02`/`ENV-03`/`ENV-04` (local MSVC/Android SDKs, unverified live GH Actions runs), `SEC-003` (tag-pinned Actions), code signing/notarization, and `release.yml` double-archiving ([S11_DISTRIBUTION_AUDIT.md](release/S11_DISTRIBUTION_AUDIT.md)).
