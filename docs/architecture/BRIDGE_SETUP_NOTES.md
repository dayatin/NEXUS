# NEXUS — `flutter_rust_bridge` Wiring & Cross-OS Integration Notes

**Document ID**: `NEXUS-BRG-001`  
**Status**: `implemented` (Stage 1 → P1.1/S2; awaiting approval)  
**Traces To**: `ADR-002`, `FR-ARCH-02`, `OQ-03`

## 1. Verified Upstream Versions (2026-12-22)
- **`pub.dev` latest stable**: `flutter_rust_bridge` **`2.13.0`** (pin **stable `2.x`**, NOT prerelease)
- **`crates.io` newest prerelease**: `2.14.0-beta.2` (MIT license, MSRV `1.70.0`) — avoid `beta` in production builds.
- **Current P1.1/S2 state**: `apps/nexus_app` uses `NexusEngineRepository` + `UnlinkedEngineRepository` mirroring `nexus-api` JSON contracts 1:1 (zero fake data). Native library linking is intentionally deferred to **P1.3 CI / post-SDK setup**.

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
