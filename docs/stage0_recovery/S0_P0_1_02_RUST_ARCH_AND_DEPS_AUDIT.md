# S0-P0.1-02 — Rust Architecture, 21-Crate DAG, Dependencies & License Audit

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.1 (`Repository Audit`) → `S0-P0.1-02`
- **Owner:** Rust Core + Security (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Baseline Commit:** `6073bae` (plus `S0-P0.1-01` audit docs)
- **CARGO_TARGET_DIR:** `C:\nexus-bench\target`
- **Estimated / Actual Time:** Estimated 2–3h engineering (5–10m agent) · Actual: single audit pass with live `cargo metadata`, `cargo deny check`, and `cargo audit` *(wall-clock and model token usage not externally metered; no fabricated metrics)*

---

## 1. Workspace Topology & Acyclicity (`cargo metadata --no-deps`)

- **Total workspace crates:** **`21`** (`20` core DAG crates + `1` isolated bridge leaf shim `nexus-frb-glue`).
- **Topological sort (Kahn's algorithm):** **`DAG_ACYCLIC=True` (`21/21` sorted, 0 cycles)**.
- **Order:** `nexus-kernel -> nexus-crypto -> nexus-domain -> nexus-events -> nexus-storage -> nexus-filesystem -> nexus-jobs -> nexus-search -> nexus-metadata -> nexus-plugins -> nexus-sync -> nexus-semantic -> nexus-documents -> nexus-indexer -> nexus-media -> nexus-ai -> nexus-editor -> nexus-knowledge -> nexus-workflows -> nexus-api -> nexus-frb-glue`.
- **Leaf shim isolation:** **`DEPS_ON_FRB_GLUE = []`** — zero core crates depend on `nexus-frb-glue`; `nexus-frb-glue` is strictly `crate-type = ["rlib"]` and depends only on `nexus-api`, `nexus-kernel`, and `serde_json`.
- **Lint inheritance:** **`MISSING_LINTS_WORKSPACE = []`** — all 21 crates inherit `[lints] workspace = true` (`unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::all = "warn"`).

### Per-Crate Inventory, Internal/External Dependencies & LOC

| Crate | Target Types | Src LOC | `tests/` LOC | External Dependencies | Key Observation |
|---|---|---:|---:|---|---|
| `nexus-kernel` | `lib` | 131 | 0 | `serde` | Root errors/API version |
| `nexus-domain` | `lib` | 184 | 0 | `serde` | Domain types |
| `nexus-events` | `lib` | 62 | 0 | `serde` | Event structs |
| `nexus-crypto` | `lib`, `test` | 417 | 140 | `argon2`, `chacha20poly1305`, `ed25519-dalek`, `getrandom`, `sha2`, `zeroize` | Real audited RustCrypto |
| `nexus-storage` | `lib`, `test` | 1,893 | 453 | `rusqlite`, `serde`, `serde_json`, `unicode-normalization` | Largest crate; bundled SQLite |
| `nexus-jobs` | `lib` | 640 | 0 | *(none)* | Bounded scheduler (pure Rust) |
| `nexus-filesystem` | `lib`, `test` | 672 | 159 | *(none)* | Pure `std::fs`; no platform volume crate |
| `nexus-metadata` | `lib` | 236 | 0 | `sha2` | Pure Rust + SHA-256; no EXIF/ID3 crate |
| `nexus-indexer` | `lib`, `test` | 320 | 193 | `notify` | Live OS watcher (`9.0.1`) |
| `nexus-search` | `lib`, `test` | 405 | 133 | `tantivy` | Real Tantivy `0.27` |
| `nexus-documents` | `lib`, `test` | 624 | 217 | `sha2` | **No PDF/DOCX/ODT/XLSX/OCR crates** |
| `nexus-media` | `lib` | 376 | 0 | *(none)* | **No image/audio/video/STT crates** |
| `nexus-semantic` | `lib`, `test` | 1,139 | 411 | `sha2` | `NXV1` `i8` vector store; trait-only embeddings |
| `nexus-ai` | `lib`, `test` | 1,260 | 837 | *(none)* | **No local LLM/ONNX/embedding runtime crates** |
| `nexus-knowledge` | `lib`, `test` | 205 | 317 | *(none)* | Relational projection graph |
| `nexus-editor` | `lib`, `test` | 1,683 | 619 | *(none)* | Pure-Rust text/CSV + raw RGBA/PCM; **no binary Office/PDF/codec crates** |
| `nexus-sync` | `lib`, `test` | 687 | 228 | `serde`, `serde_json` | In-memory relay only; **no network/TLS/relay binary** |
| `nexus-workflows` | `lib`, `test` | 363 | 117 | *(none)* | Allowlisted engine + SQLite audit log |
| `nexus-plugins` | `lib`, `test` | 274 | 130 | *(none)* | Manifest/broker; **no WASM sandbox runtime** |
| `nexus-api` | `lib` | 196 | 0 | `serde` | **CRITICAL GAP: only 2 public functions exported!** |
| `nexus-frb-glue` | `rlib` | 70 | 0 | `serde_json` | Leaf shim (`catch_unwind`), not yet `cdylib`/FRB-generated |
| **Total (21 crates)** | — | **11,837** (`70` files) | **3,954** (`20` files) | — | **15,791 total Rust LOC** |

*(Inline `#[cfg(test)]` unit tests exist in crates with `0` `tests/` LOC, e.g., `nexus-api/src/lib.rs` and `nexus-frb-glue/src/lib.rs`.)*

---

## 2. Static Code Hygiene

| Check | Result | Details |
|---|---|---|
| Real `unsafe` blocks | **`0`** | 3 regex matches were string literals (`session.rs:292`, `conflict.rs:59`, `sync_integration.rs:224`). |
| `todo!()` macros | **`0`** | Clean across all 90 `.rs` files |
| `unimplemented!()` macros | **`0`** | Clean across all 90 `.rs` files |
| `#[allow(...)]` attributes | **`2`** | `nexus-indexer/src/lib.rs:61` and `watcher.rs:104` (both `clippy::too_many_arguments`) |
| `missing_docs` / `unsafe_code` | Enforced workspace-wide | All 21 crates inherit `[lints] workspace = true` |

---

## 3. Security & License Audit (`cargo deny check` & `cargo audit`)

### `cargo deny check` → **`DENY_EXIT=0`**
- **Advisories:** OK (0 denied, yanked = deny)
- **Licenses:** OK (all 21 workspace + 210 third-party crates pass allowlist)
  - 1 minor warning: `Unicode-DFS-2016` in `deny.toml:24` is unmatched (not encountered in lockfile).
- **Bans:** OK (0 `mupdf` / `mupdf-sys` present)
  - 6 duplicate-version warnings (transitive):
    - `getrandom` (`0.3.4`, `0.4.4`) — `tantivy`/`rand` vs RustCrypto
    - `r-efi` (2 versions)
    - `rand_core` (2 versions)
    - `syn` (2 versions)
    - `windows-link` (2 versions)
    - `windows-sys` (`0.59.0`, `0.61.2`, `0.101.0`) — `fs4` / `mio`+`rustix`+`walkdir` / `notify`
- **Sources:** OK (crates.io registry only; unknown registries/git denied)

### `cargo audit` → **`AUDIT_EXIT=0`**
- Advisory database: `1,673` security advisories loaded from `C:\Users\daya\.cargo\advisory-db`.
- Scanned: `231` crate dependencies in `Cargo.lock` (`21` workspace + `210` third-party).
- Vulnerabilities found: **`0`**.

### Third-Party SPDX License Distribution (`210` Packages)
| Count | License Expression |
|---:|---|
| 112 | `MIT OR Apache-2.0` |
| 33 | `MIT` |
| 16 | `Apache-2.0 OR MIT` |
| 9 | `MIT/Apache-2.0` |
| 6 | `BSD-3-Clause` |
| 5 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| 4 | `Unlicense OR MIT` |
| 4 | `Unlicense/MIT` |
| 3 | `Zlib OR Apache-2.0 OR MIT` |
| 2 | `(MIT OR Apache-2.0) AND Unicode-3.0` |
| 2 | `Apache-2.0` |
| 2 | `BSD-2-Clause OR Apache-2.0 OR MIT` |
| 2 | `ISC` |
| 2 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` *(disjunctive — selectable under MIT/Apache-2.0)* |
| 1 each | `Apache-2.0 / MIT`, `Apache-2.0 / MIT / MPL-2.0`, `BSD-3-Clause AND BSD-2-Clause`, `BSL-1.0`, `CC0-1.0`, `MIT OR Apache-2.0 OR BSD-1-Clause`, `Zlib`, `zlib-acknowledgement OR MIT` |

Zero copyleft-only crates. Zero GPL/AGPL/nonfree dependencies.

---

## 4. Major Findings & Defects Logged (`BUG-*`, `DEBT-*`, `SEC-*`)

| ID | Severity | Type | Description | Evidence | Target Fix |
|---|---|---|---|---|---|
| `BUG-002` | **Critical** | Missing API Surface | `nexus-api` (196 LOC) depends on all 19 core crates yet exposes **only 2 public functions** (`registered_modules`, `get_contract_info`). None of the storage, filesystem, search, media, AI, knowledge, editor, workflow, plugin, sync, or settings services are exposed across the bridge facade. | `crates/nexus-api/src/lib.rs` | Stage 2 (`P2.2`) |
| `BUG-003` | **High** | Missing Native Backends | Core intelligence/media/doc/sync/plugin crates have **zero native backend dependencies**: `nexus-documents` (`sha2` only), `nexus-media` (none), `nexus-ai` (none), `nexus-editor` (none), `nexus-metadata` (`sha2` only), `nexus-plugins` (none), `nexus-sync` (in-memory relay, no HTTP/TLS transport). Trait boundaries exist, but PDF/DOCX/ODT/XLSX, OCR, STT, LLM, embeddings, decoders, and relay transport are not yet backed by real libraries. | `cargo metadata --no-deps` | Stages 4–8 |
| `DEBT-007` | High | Bridge Linking | `nexus-frb-glue` is still `rlib` (no `flutter_rust_bridge_codegen 2.13.0` output yet; MinGW debug `cdylib` hits PE 65,535-symbol export cap). | `crates/nexus-frb-glue/Cargo.toml:9-12` | Stage 2 (`P2.1`) |
| `DEBT-008` | Medium | Test Coverage Gaps | 8 crates (`nexus-api`, `nexus-domain`, `nexus-events`, `nexus-frb-glue`, `nexus-jobs`, `nexus-kernel`, `nexus-media`, `nexus-metadata`) have no standalone `tests/*.rs` integration harnesses (only inline unit tests where present; `nexus-jobs` = 640 LOC, `nexus-media` = 376 LOC, `nexus-metadata` = 236 LOC). | Section 1 LOC table | Stage 0 `S0-P0.3-01` / domain stages |
| `DEBT-009` | Low | Lint / Dependency Hygiene | 2 `#[allow(clippy::too_many_arguments)]` in `nexus-indexer`; 6 duplicate transitive crates (`windows-sys` x3, `getrandom` x2, `rand_core` x2, `r-efi` x2, `syn` x2, `windows-link` x2); unused `Unicode-DFS-2016` entry in `deny.toml:24`. | `cargo deny check` | Stage 1 (`P1.1`) |
| `SEC-002` | Info | Security Pass | `0` real `unsafe` blocks, `0` RustSec CVEs (`231` deps vs `1,673` advisories), `0` GPL/AGPL/mupdf crates, `nexus-crypto` uses audited RustCrypto (`chacha20poly1305`, `argon2`, `ed25519-dalek`, `zeroize`). | Sections 2–3 | Ongoing CI |

---

## 5. Acceptance Criteria Verification
- [x] Verified actual 21-crate dependency graph via `cargo metadata` (strictly acyclic, `21/21` sorted, `nexus-frb-glue` isolated leaf).
- [x] Inspected `Cargo.toml`, `deny.toml`, all 21 crate manifests, lint inheritance (`MISSING_LINTS_WORKSPACE=[]`), and `nexus-api` / `nexus-frb-glue` source.
- [x] Ran live `cargo deny check` (`DENY_EXIT=0`) and `cargo audit` (`AUDIT_EXIT=0`, 0 CVEs).
- [x] Verified 0 real `unsafe` blocks, 0 `todo!()`, 0 `unimplemented!()`, and documented all 210 third-party SPDX licenses.
- [x] Read-only audit: zero source code or dependency modifications.

## 6. Limitations & Next Step
- **Limitations:** Did not yet execute `cargo test --workspace` / `clippy` (scheduled in `S0-P0.3-01` baseline verification) or audit Flutter UI (`S0-P0.1-03`), `.agents/` (`S0-P0.1-04`), CI workflows (`S0-P0.1-05`), or SDKs (`S0-P0.1-06`). Duplicate crate check did not inspect `prototypes/p02_search_bench/Cargo.lock` separately.
- **Note on correction:** Row count in `DEBT-008` is `8` crates with `0` `tests/` LOC (table accurately shows all 8: `nexus-api`, `nexus-domain`, `nexus-events`, `nexus-frb-glue`, `nexus-jobs`, `nexus-kernel`, `nexus-media`, `nexus-metadata`).
- **Next Proposed Subphase:** **`S0-P0.1-03` — Flutter App, UI, 16-View Navigation, Contracts & `UnlinkedEngineRepository` Audit** (`READY`, **not started** — awaiting explicit user approval).
