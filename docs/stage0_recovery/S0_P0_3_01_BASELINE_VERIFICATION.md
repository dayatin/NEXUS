# S0-P0.3-01 — Baseline Verification Runs (Rust & Flutter)

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.3 (`Verification and Planning`) → `S0-P0.3-01`
- **Owner:** QA (live execution)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Commit Under Test:** `6073bae` (`CARGO_TARGET_DIR=C:\nexus-bench\target`)
- **Measured Machine Wall-Clock:** `93.0 s` across 7 sequential checks *(model token counts not externally metered; no fabricated metrics)*

---

## 1. Live Verification Results (`7 / 7` Passed)

| Step | Command | Result | Exit | Time (s) |
|---|---|---|---:|---:|
| Rust format | `cargo fmt --all -- --check` | Pass | `0` | `0.7` |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` | Pass | `0` | `1.1` |
| Rust tests | `cargo test --workspace` | **`81 passed; 0 failed; 0 ignored`** across **`62` harnesses** (incl. doctests) | `0` | `24.2` |
| Layer 0 WASM | `cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown` | Pass | `0` | `0.9` |
| Flutter analyze | `flutter analyze` | **`No issues found!`** | `0` | `16.7` |
| Flutter tests | `flutter test` | **`13/13` passed** | `0` | `12.2` |
| Web release build | `flutter build web --release` | **`Built build\web`** (Wasm dry run succeeded) | `0` | `37.2` |

### Cross-Referenced Security/License Checks (`S0-P0.1-02`, same commit `6073bae`)
- `cargo deny check`: **`EXIT=0`** (0 errors; 1 unused allowlist warning `Unicode-DFS-2016`; 6 duplicate transitive-version warnings).
- `cargo audit`: **`EXIT=0`** (**`0` vulnerabilities** across `231` locked deps vs `1,673` advisories).

---

## 2. Important Honesty Note
Passing these `7/7` baseline checks confirms **clean compilation, zero lint regressions, zero unit/widget test failures, and zero known CVEs** for the *existing* Rust workspace and Flutter shell. It does **NOT** validate end-to-end product features because `nexus-api` exports only 2 functions (`BUG-002`), Flutter uses `UnlinkedEngineRepository` (`BUG-001`), `14/16` views are static (`BUG-005`), and native backends remain missing (`BUG-003`).

## 3. Not Run in This Baseline (Honest Exclusions)
- `cargo-llvm-cov` percentage coverage run (installed, skipped here due to `1.85 GB` free RAM constraint; scheduled for Stage 10).
- Local `flutter build windows` / `apk` (blocked by `ENV-02`/`ENV-03`).
- Linux, macOS, iOS builds and GitHub Actions re-run on `6073bae` (`DEBT-005`).
- End-to-end connected-app benchmarks or real LLM/media/OCR evals.

## 4. Next Proposed Subphase (NOT Started)
**`S0-P0.3-02` — Reproduce and Classify Defects (`BUG-*`, `DEBT-*`, `SEC-*`)** (`READY`, awaiting explicit approval).
