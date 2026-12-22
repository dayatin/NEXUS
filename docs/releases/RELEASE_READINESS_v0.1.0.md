# NEXUS — `v0.1.0` Release Readiness & Handoff Checklist

**Document ID**: `NEXUS-REL-010`  
**Date**: 2026-12-22  
**Overall Release Status**: **`pre-release (NOT yet tagged or published)`**  
**Evidence Report**: [P9_1_VERIFICATION_AND_AUDIT_REPORT.md](P9_1_VERIFICATION_AND_AUDIT_REPORT.md)

> **Strict Honesty Rule**: NEXUS `v0.1.0` is **NOT** labeled `released`. No `git tag`, signed OS installer, or GitHub Release has been published because `OQ-07` (repository license), `P1.3/S2` (remote GitHub repo & live Actions run), native cross-OS SDKs/runners, and platform code-signing secrets remain open user/external inputs.

## 1. Verified Release-Readiness Gates

| Gate (`nexus-wf-release`) | Status | Evidence |
|---|---|---|
| 20/20 acyclic Rust modules implemented & tested | **PASS** | `crates/nexus-*` matching [SYSTEM_ARCHITECTURE.md](../architecture/SYSTEM_ARCHITECTURE.md) |
| Rust workspace regression & `--release` build | **PASS** | `fmt`, `clippy -D warnings`, **79/79 tests** (59 harnesses, 0 failed/ignored), `wasm32`, `--release` (`3m 49s`) |
| Flutter Material 3 shell (16 views, 3 breakpoints, RTL, 200% scale) | **PASS** | `flutter analyze` (0 issues), **13/13 tests**, `flutter build web --release` (`build\web`, Wasm dry run OK) |
| Zero secrets / DBs / artifacts tracked in Git | **PASS** | `git ls-files` scan → 0 hits |
| Zero `unsafe` code in `crates/` | **PASS** | `unsafe_code = "forbid"` + regex scan → 0 code occurrences |
| RustSec vulnerability audit (`cargo audit`) | **PASS** | **0 vulnerabilities** (216 locked deps vs 1,673 advisories) |
| Third-party SPDX license audit (`cargo deny check` + local scan) | **PASS** | `advisories ok`, `bans ok`, `sources ok`; **0 third-party license failures** (188 permissive verified, 8 unfetched non-Windows) |
| **Internal crate `license` field (`OQ-07`)** | **BLOCKED (user choice)** | 20 `nexus-*` crates lack `license = "..."` until `LICENSE` is selected |
| **GitHub remote & live Actions matrix (`P1.3/S2`)** | **BLOCKED (remote/`gh`)** | 5 workflows exist & locally validated; live runner execution pending remote push |
| **Cross-OS native binaries & signing** | **BLOCKED (SDKs/certs)** | Requires VS C++ Build Tools, Android `cmdline-tools`, macOS/iOS runner, and signing secrets |
| **Live optional native engines** | **PLANNED / DEFERRED** | `flutter_rust_bridge 2.13.0` leaf shim, `notify` watcher, PDF/Office/OCR, `ort`/`llama.cpp`/`whisper.cpp`, OS keystores, self-hosted HTTP/TLS sync server, LGPL FFmpeg |
| **10 GB / 100 GB media & 1M file benchmarks (`ENV-01`)** | **BLOCKED (storage)** | 500k synthetic search/vector baseline validated in P0.2/S1; `I:` has limited free space |

## 2. Verified Module Inventory (20/20 DAG Modules)

- **Layer 0 (Pure / `wasm32`-clean)**: `nexus-kernel`, `nexus-domain`, `nexus-events`
- **Layer 1 (Core Infra)**: `nexus-crypto` (`XChaCha20-Poly1305`, `Argon2id`, `Ed25519`, `Zeroize`), `nexus-storage` (SQLite WAL, 18 tables, tags/collections, `chunks`/`kg_*`, storage analytics), `nexus-jobs` (bounded priority scheduler + adaptive policy)
- **Layer 2 (Filesystem & Index)**: `nexus-filesystem` (path guards, discovery, atomic writes, safe ops), `nexus-metadata` (magic-byte MIME, streaming SHA-256), `nexus-indexer` (incremental reconciliation)
- **Layer 3 (Search & Content Intelligence)**: `nexus-search` (Tantivy `0.27`, outbox sync, rebuild), `nexus-documents` (TXT/MD/CSV/TSV, `EC-09` archive bomb guard, PDF/Office/OCR traits), `nexus-media` (safety caps, dHash, waveforms, scenes, STT/decoder traits), `nexus-semantic` (`i8` quantized `NXV1` vector store, exact root pre-filter, compaction, RRF hybrid fusion)
- **Layer 4 (Intelligence, Editing, Sync, Automation & Plugins)**: `nexus-ai` (registry, 5 unified traits, default-OFF cloud consent gate, router, nonce-delimited RAG firewall, classifier), `nexus-knowledge` (relational-projection KG + recommendations), `nexus-editor` (sessions, undo/redo, `NXRS` recovery, `EC-11` conflict copies, UTF-8 `FullRoundTrip` TXT/MD/CSV/TSV, bounded image/audio/video ops + `NFR-LIC-01` codec bans), `nexus-sync` (zero-knowledge E2E chunked protocol, device revocation, explicit non-CRDT binary conflict copies), `nexus-workflows` (default dry-run, approval gates, `EC-16` untrusted-trigger firewall, audit log), `nexus-plugins` (Ed25519-signed manifests, SPDX/API gates, deny-by-default capability broker)
- **Layer 5 (Bridge Facade)**: `nexus-api` (`ContractInfo` handshake + Rust↔Dart JSON schema parity)

## 3. Go-Live Runbook (Executing a Real Signed Release Later)

1. **Choose `OQ-07` License**: Add root `LICENSE`, set `[workspace.package] license = "..."` in [Cargo.toml](../../Cargo.toml), inherit in all 20 crates, and confirm `cargo deny check` exits `0`.
2. **Connect GitHub Remote (`P1.3/S2`)**: Create repository, configure branch protections & `release-approval` environment ([GITHUB_POLICIES.md](../engineering/GITHUB_POLICIES.md)), push `main`, verify live `ci.yml`, `security-audit.yml`, and selective/`all` `build-matrix.yml`.
3. **Wire Live Bridge & Optional Adapters**: Complete `flutter_rust_bridge` `2.13.0` leaf shim ([BRIDGE_SETUP_NOTES.md](../architecture/BRIDGE_SETUP_NOTES.md)), `notify` watcher, and desired OS/native engines.
4. **Provision Signing Secrets**: Add protected signing certificates for Windows (Authenticode), macOS (Developer ID + notarization), iOS (App Store / Ad Hoc), Android (keystore), and optional GPG/Sigstore.
5. **Tag & Publish Draft Release**: Only after explicit user approval, push `v0.1.0` tag to trigger `.github/workflows/release.yml` (draft-only), inspect SHA-256 checksums, manifests, and CycloneDX SBOMs, verify installation on each target OS, and then update status to `released`.
