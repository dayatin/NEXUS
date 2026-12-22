# NEXUS — `flutter_rust_bridge` Wiring & Cross-OS Integration Notes

**Document ID**: `NEXUS-BRG-001`  
**Status**: `VALIDATED` (updated in `S2-P2.1-01`; see [STAGE2_API_SURFACE_PLAN.md](STAGE2_API_SURFACE_PLAN.md) for exact `api.rs`, `.def`/MSVC export strategy, and phased `nexus-api` service plan)  
**Traces To**: `ADR-002`, `FR-ARCH-02`, `OQ-03`

## 1. Verified Upstream Versions (2026-12-22)
- **`pub.dev` latest stable**: `flutter_rust_bridge` **`2.13.0`** (pin **stable `2.x`**, NOT prerelease)
- **`crates.io` newest prerelease**: `2.14.0-beta.2` (MIT license, MSRV `1.70.0`) — avoid `beta` in production builds.
- **Current state**:
  - Dedicated leaf shim crate [`crates/nexus-frb-glue/`](../../crates/nexus-frb-glue/Cargo.toml) now exposes [`src/api.rs`](../../crates/nexus-frb-glue/src/api.rs) (27 panic-contained JSON endpoints wrapping `nexus_api::EngineSession`) and pins `flutter_rust_bridge = "=2.13.0"` (`unsafe_code = "allow"` ONLY in this leaf shim; all 20 core DAG crates remain strictly `unsafe_code = "forbid"`).
  - **`flutter_rust_bridge_codegen v2.13.0` + `cargo-expand` installed** locally; [`apps/nexus_app/flutter_rust_bridge.yaml`](../../apps/nexus_app/flutter_rust_bridge.yaml) fixed against the real v2.13.0 schema (removed invalid `default_external_library_loader`, removed Windows `\\?\` `rust_output` mismatch, set `web: false` for now), and `ffigen: ^13.0.0` added to `pubspec.yaml`.
  - **Real `flutter_rust_bridge` 2.13.0 bindings GENERATED & VERIFIED (`S2-P2.1-02`)**:
    - `LLVM 23.1.7` installed via `winget` (`C:\Program Files\LLVM\bin\libclang.dll`).
    - Regenerated cleanly with `flutter_rust_bridge_codegen generate --llvm-path "C:\Program Files\LLVM" "--llvm-compiler-opts=-IC:/PROGRA~1/LLVM/lib/clang/23/include"`.
    - Generated files: `crates/nexus-frb-glue/src/frb_generated.rs` + `apps/nexus_app/lib/core/bridge/frb_generated/{api.dart,frb_generated.dart,frb_generated.io.dart}`.
    - All checks green: `cargo test -p nexus-frb-glue --lib` (`1/1`), `cargo clippy -p nexus-frb-glue --lib -- -D warnings` (`0`), `cargo fmt --all -- --check` (`0`), `flutter analyze` (`0` issues), `flutter test` (`15/15`).
    - **Honest remaining link note (`DEBT-007`):** Debug MinGW `cdylib` linking still hits PE 65,535-symbol cap (`got 86742, max 65535`); keep `crate-type = ["rlib"]` for dev/tests and build `cdylib` on MSVC (`ENV-02` / `windows-latest` CI) or with `-Wl,--exclude-all-symbols` + `.def` export list. One non-fatal `stdlib.h` warning in `ffigen` C pass did not affect generated Rust/Dart types.
    - `cargo deny check` passed (`DENY_EXIT=0`; transitive `allo-isolate = 0.1.27` has `no-license-field` manifest warning).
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
