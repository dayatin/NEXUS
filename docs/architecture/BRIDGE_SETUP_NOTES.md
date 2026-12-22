# NEXUS — `flutter_rust_bridge` Wiring & Cross-OS Integration Notes

**Document ID**: `NEXUS-BRG-001`  
**Status**: `VALIDATED` (updated in `S2-P2.1-01`; see [STAGE2_API_SURFACE_PLAN.md](STAGE2_API_SURFACE_PLAN.md) for exact `api.rs`, `.def`/MSVC export strategy, and phased `nexus-api` service plan)  
**Traces To**: `ADR-002`, `FR-ARCH-02`, `OQ-03`

## 1. Verified Upstream Versions (2026-12-22)
- **`pub.dev` latest stable**: `flutter_rust_bridge` **`2.13.0`** (pin **stable `2.x`**, NOT prerelease)
- **`crates.io` newest prerelease**: `2.14.0-beta.2` (MIT license, MSRV `1.70.0`) — avoid `beta` in production builds.
- **Current state**:
  - Dedicated leaf shim crate [`crates/nexus-frb-glue/`](../../crates/nexus-frb-glue/Cargo.toml) wraps `nexus_api::get_contract_info()` and `registered_modules()` with `catch_unwind` panic containment (keeping all 20 core DAG crates strictly `unsafe_code = "forbid"`).
  - [`apps/nexus_app/flutter_rust_bridge.yaml`](../../apps/nexus_app/flutter_rust_bridge.yaml) pins `flutter_rust_bridge` stable `2.13.0`.
  - **Real Windows MinGW linker finding**: building `nexus-frb-glue` as a debug `cdylib` hit `ld.lld: error: too many exported symbols (got 76399, max 65535)` across `tantivy`/`rusqlite`/`zstd`/`curve25519-dalek`. Keep `rlib` for dev/tests and pass an explicit symbol `.def` / version script when enabling `cdylib` via `flutter_rust_bridge_codegen` `2.13.0` (once `ENV-02`/`ENV-03`/`flutter_rust_bridge_codegen` are installed).
  - `apps/nexus_app` continues using `NexusEngineRepository` + `UnlinkedEngineRepository` until codegen runs (zero fake data).

## 2. Preserving `unsafe_code = "forbid"` (`Cargo.toml`)
Our 20 workspace crates enforce `unsafe_code = "forbid"`. When enabling `flutter_rust_bridge` `2.13.0` codegen:
1. Keep all 20 crates (`crates/nexus-kernel` .. `crates/nexus-api`) strictly `unsafe_code = "forbid"`.
2. Add a **single dedicated leaf shim crate** (e.g., `crates/nexus-frb-glue/`) holding generated `frb_generated.rs`, exposing only thin pass-through calls to `nexus_api::*`.
3. Never leak `flutter_rust_bridge` types into Layer 0–4 domain crates or Flutter widgets (widgets depend on `NexusEngineRepository`).

## 3. Platform Build Readiness (Local vs CI)
| Platform | Shell Generated | Local Build Ready | CI Runner (P1.3) |
|---|---|---|---|
| Web / PWA | Yes (`apps/nexus_app/web`) | **Yes** (`flutter build web --release` verified in P1.1/S2) | `ubuntu-latest` |
| Windows | Yes (`apps/nexus_app/windows`) | Blocked (`ENV-02`: VS C++ Build Tools missing) | `windows-latest` |
| Linux | Yes (`apps/nexus_app/linux`) | Requires Linux host/CI | `ubuntu-latest` |
| Android | Yes (`apps/nexus_app/android`) | Blocked (`ENV-03`: Android `cmdline-tools` missing) | `ubuntu-latest` |
| macOS | Yes (`apps/nexus_app/macos`) | Requires macOS host | `macos-latest` |
| iOS | Yes (`apps/nexus_app/ios`) | Requires macOS + Xcode + signing | `macos-latest` |
