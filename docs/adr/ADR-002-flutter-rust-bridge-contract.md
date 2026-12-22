# ADR-002: Typed Flutter–Rust Bridge Contract (`flutter_rust_bridge` Stable 2.x)

- **Status**: Accepted (Stage 0 → P0.3/S1; pending cross-OS CI proof in P1.1/P1.3)
- **Date**: 2026-12-22
- **Traces To**: `FR-ARCH-02`, `FR-ARCH-01`, `NFR-SEC-01`, `OQ-03`
- **Evidence**: [P0_2_BRIDGE_REPORT.md](../stage0/P0_2_BRIDGE_REPORT.md) (`67 µs` p95 batch & 64 KB binary transfer; caught real uninitialized `malloc` out-param UB crash in manual C-ABI spike)

## Context
Flutter/Dart renders the adaptive UI while Rust runs indexing, search, crypto, storage, AI, and editing. Our P0.2/S2 spike proved native FFI overhead is negligible (`67 µs` p95 vs `< 1 ms` target), **and** caught a real memory-safety crash from an uninitialized out-parameter in hand-written `extern "C"` glue.

## Decision
1. Adopt **`flutter_rust_bridge` (latest stable `2.x` release — never `beta` in production)** as the primary code-generated contract layer between Flutter and Rust.
2. Isolate the bridge strictly behind a **thin `api` facade (`nexus_api`)** on the Rust side and **typed repository interfaces** on the Dart side so UI/domain layers never couple directly to bridge-generator annotations.
3. Enforce explicit API versioning, structured `NexusError` codes (no panics escaping), `CancelToken` support, streaming cursors for progressive search/jobs, and typed binary buffers (`Uint8List`) across the contract (full spec in [API_BRIDGE_CONTRACTS.md](../architecture/API_BRIDGE_CONTRACTS.md)).
4. Retain the option of a tiny C-ABI escape hatch **only** if a future external plugin host requires raw C symbols.

## Consequences
- **Positive**: Eliminates repetitive `unsafe` boilerplate and out-param UB bugs; first-class Dart `Future`/`Stream` support; Web/WASM codegen pathway; single source of truth for typed DTOs.
- **Negative**: Adds a codegen step and third-party dependency; native Flutter GUI builds across Win/Linux/macOS/Android/iOS/Web MUST be verified in Stage 1 CI (`ENV-02`/`ENV-03` + macOS runner).

## Alternatives Rejected
- **Hand-written `dart:ffi` C-ABI everywhere**: High ongoing UB/lifetime maintenance risk (demonstrated directly by the S2 crash) and manual async/Web/stream plumbing.
- **Local HTTP/gRPC loopback daemon**: Unacceptable idle RAM, port/firewall exposure, startup delay, and iOS/Android background restrictions.

## Revisit Triggers
- Re-evaluate if `flutter_rust_bridge` stable `2.x` blocks a required Flutter/Dart upgrade, breaks iOS/Web builds, or fails security/license review in `cargo-deny`.
