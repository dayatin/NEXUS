# NEXUS — Stage 10 Security, License & Malformed-Input Stress Report (`S10-P10.2-01`)

**Date:** 2026-12-22 · **Commit Base:** `78f20dc` (`origin/main`)

## 1. Dependency & License Audit
- **`cargo deny check`** → exit `0` (**`advisories ok, bans ok, licenses ok, sources ok`**)
  - Zero AGPL MuPDF, zero GPL FFmpeg (`libx264`/`libx265`), zero `libfdk_aac` (`NFR-LIC-01`).
  - Known warn-only findings: transitive `allo-isolate = 0.1.27` (via `flutter_rust_bridge 2.13.0`) omits `license` in its `Cargo.toml`; routine transitive version duplicates (e.g. `block-buffer`, `crypto-common`, `windows-sys`).
- **`cargo audit`** → exit `0` (**`0` vulnerabilities** across `278` crate dependencies vs `1,683` RustSec advisories).

## 2. Core `unsafe` Audit
- Scanned all non-test `.rs` files across the **20 core Rust crates** (excluding isolated leaf shim `nexus-frb-glue`):
  - **`CORE_UNSAFE_HITS=0`** — `unsafe_code = "forbid"` invariant intact.

## 3. Deterministic Malformed-Input Stress Suite (`crates/nexus-api/tests/malformed_inputs_stress.rs`)
- Corpus: `>= 350` inputs (`365` total: empty, 1-byte, `0xFF`-flooded, truncated/corrupt media & archive magic headers, unclosed CSV quotes, invalid UTF-8, `200` seeded `xorshift64` random payloads, and `144` magic-prefixed mutated headers).
- Tested **10 pure-safe parsers** (`3,650` calls total):
  - `parse_image_header`
  - `parse_av_header`
  - `parse_pdf_header`
  - `inspect_zip_central_directory`
  - `parse_wav_pcm16`
  - `TextDocument::parse`
  - `CsvDocument::parse` (`,` and `\t`)
  - `EncryptedEnvelope::from_bytes`
  - `StoredOfficeEditor::docx().apply_patch`
- Result: **`1/1` passed (`0` panics, `0` overflows, `0.00s`)**.

## 4. Honest Remaining Gaps
- Coverage-guided `cargo-fuzz` / libFuzzer (nightly Linux) was **not executed** on this Windows host; deterministic corpus stress testing does not substitute for multi-hour coverage-guided fuzzing.
- Open security debt remains honestly tracked: `DEBT-017` (SQLite at-rest encryption), `DEBT-020` (WAN TLS/QUIC sync relay server), `SEC-003` (GitHub Actions SHA pinning).
