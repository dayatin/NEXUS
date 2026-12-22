# NEXUS — Implementation Register

**Baseline Commit:** `6073bae` · **Last Updated:** 2026-12-22 (`S0-P0.3-03`)  
**Rule:** Tracks actual implemented artifacts per workspace crate and app layer honestly (*code-written ≠ feature-complete*).

## 1. Rust Workspace (`21` Crates — `15,791` Total LOC)

| Crate | Layer | Src LOC | `tests/` LOC | External Deps | Exposed in `nexus-api`? | Status | Notes / Gaps |
|---|---|---:|---:|---|---|---|---|
| `nexus-kernel` | 0 | 131 | 0 | `serde` | `API_VERSION` only | `IMPLEMENTED` | `wasm32` clean; no `tests/*.rs` |
| `nexus-domain` | 0 | 184 | 0 | `serde` | None (`[]`) | `IMPLEMENTED` | `wasm32` clean; no `tests/*.rs` |
| `nexus-events` | 0 | 62 | 0 | `serde` | None (`[]`) | `IMPLEMENTED` | `wasm32` clean; no `tests/*.rs` |
| `nexus-crypto` | 1 | 417 | 140 | RustCrypto (6) | Consts only | `IMPLEMENTED` | Real AEAD/Argon2id/Ed25519; no OS keystore |
| `nexus-storage` | 1 | 1,893 | 453 | `rusqlite`, `serde*`, `unicode-normalization` | Consts only | `IMPLEMENTED` | WAL real; unencrypted (`DEBT-017`) |
| `nexus-jobs` | 1 | 640 | 0 | *(none)* | Consts only | `IMPLEMENTED` | In-memory; no OS probes / SQLite queue |
| `nexus-filesystem` | 2 | 672 | 159 | *(none)* | Consts only | `IMPLEMENTED` | No OS volumes/Trash/undo/`list_dir` (`BUG-007`) |
| `nexus-metadata` | 2 | 236 | 0 | `sha2` | Consts only | `IMPLEMENTED` | Hash/MIME only; no EXIF/ID3 |
| `nexus-indexer` | 2 | 320 | 193 | `notify` (`9.0.1`) | Consts only | `IMPLEMENTED` | `BUG-008` (root overwrite), `BUG-010` |
| `nexus-search` | 3 | 405 | 133 | `tantivy` (`0.27`) | Consts only | `FAILED` | `BUG-008` (empty body on sync/rebuild), `BUG-009` |
| `nexus-documents` | 3 | 624 | 217 | `sha2` | Consts only | `BLOCKED` | Text/CSV real; PDF/Office/OCR `UnavailableBackend` |
| `nexus-media` | 3 | 376 | 0 | *(none)* | Consts only | `BLOCKED` | Guards/math only; decoders/STT unavailable |
| `nexus-semantic` | 3 | 1,139 | 411 | `sha2` | Consts only | `BLOCKED` | `NXV1`/RRF real; embedder unavailable |
| `nexus-ai` | 4 | 1,260 | 837 | *(none)* | Consts only | `BLOCKED` | Firewall/router real; LLM/reranker unavailable, `InMemoryConsentGate` |
| `nexus-knowledge` | 4 | 205 | 317 | *(none)* | Consts only | `IMPLEMENTED` | Projection graph real; no extractor/UI |
| `nexus-editor` | 4 | 1,683 | 619 | *(none)* | Consts only | `BLOCKED` | UTF-8 text/CSV real; PDF/Office/media unavailable |
| `nexus-sync` | 4 | 687 | 228 | `serde`, `serde_json` | Consts only | `BLOCKED` | Protocol real; `InMemoryRelay` only |
| `nexus-workflows` | 4 | 363 | 117 | *(none)* | Consts only | `IMPLEMENTED` | Engine real; no daemon/sync/UI |
| `nexus-plugins` | 4 | 274 | 130 | *(none)* | Consts only | `IMPLEMENTED` | Manifest/broker real; no WASM runtime |
| `nexus-api` | 5 | 196 | 0 | `serde` | Self (2 fns) | `FAILED` | `BUG-002` — 0 domain service endpoints |
| `nexus-frb-glue` | Leaf | 70 | 0 | `serde_json` | N/A | `BLOCKED` | `rlib` only; no `pub mod api` / FRB codegen (`BUG-004`, `DEBT-007`) |

## 2. Flutter Client (`apps/nexus_app/` — `12` `lib/` Files, `1,738` LOC)

| Area | Files | Engine Linked? | Status | Notes |
|---|---|---|---|---|
| App / Theme / Contracts | 7 files | No (`UnlinkedEngineRepository`) | `IMPLEMENTED` | `BUG-001`, `BUG-006`, `DEBT-001` |
| Shell / Command Palette | 2 files | No | `IMPLEMENTED` | 3 breakpoints, `Ctrl/Cmd+K`; `DEBT-010` |
| Shared Widgets | 2 files | N/A | `IMPLEMENTED` | Honest empty state + status pill |
| 16 Views (`nexus_view_body.dart`) | 1 file | No | `BLOCKED` | `2/16` partial (`Home`/`Settings`), `14/16` static (`BUG-005`) |

## 3. Subphase Execution Register (Master Roadmap v2 — Stage 0)
- `S0-P0.1-01`..`06`: `VALIDATED` (Phase `P0.1` closed)
- `S0-P0.2-01`..`09`: `VALIDATED` (Phase `P0.2` closed)
- `S0-P0.3-01`..`02`: `VALIDATED`
- `S0-P0.3-03`: `IMPLEMENTED` *(awaiting approval)*
- `S0-P0.3-04`..`S11-P11.2-01`: `NOT_STARTED` / `READY` *(see [ROADMAP.md](../ROADMAP.md))*


---

## 4. Stage 11 Live Codebase Snapshot (`S11-P11.2-01`, 2026-12-22 — Historical Stage 0 Table Above Preserved)

- **Git:** `110` commits on `main` (`HEAD = c2b2bfa` prior to `S11-P11.2-01`).
- **Rust workspace (`21` crates, `Apache-2.0`, `0.1.0`):** `130` `.rs` files, **`29,805` LOC** (`20` core crates `unsafe_code = "forbid"`, **`CORE_UNSAFE_HITS=0`**; `126/126` workspace tests in `S10-P10.1-01` + Stage 10 `malformed_inputs_stress` `1/1`, `security_attack_suite` `4/4`, `e2e_acceptance` `1/1`).
- **Flutter client (`apps/nexus_app`, `0.1.0+1`):** `24` `lib/` `.dart` files (**`10,368` LOC**), `11` `test/` `.dart` files (**`2,475` LOC**), **`16/16` views exhaustively wired** (`42/42` tests + `build web --release` green in `S9-P9.2-02`).
- **Subphases `S0-P0.1-01` through `S11-P11.2-01`:** **`VALIDATED`** (Master Recovery Roadmap Stages 0–11 closed; see [ROADMAP.md](../ROADMAP.md); **NO tag/release published**).
