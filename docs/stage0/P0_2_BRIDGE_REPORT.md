# NEXUS — Stage 0 P0.2/S2 Flutter–Rust Bridge Report

**Document ID**: `NEXUS-BENCH-P02-S2`  
**Status**: `validated` (measured locally; approved by user)  
**Resolves (Draft ADR)**: `OQ-03` (Flutter–Rust bridge architecture)  
**Traces To**: `FR-ARCH-01`, `FR-ARCH-02`, `NFR-PERF-04`, `NFR-SEC-01`  
**Prototype Source**: [rust_core/src/lib.rs](../../prototypes/p02_bridge_spike/rust_core/src/lib.rs) · [dart_client/lib/nexus_bridge.dart](../../prototypes/p02_bridge_spike/dart_client/lib/nexus_bridge.dart) · [bridge_test.dart](../../prototypes/p02_bridge_spike/dart_client/test/bridge_test.dart) · [bench.dart](../../prototypes/p02_bridge_spike/dart_client/bin/bench.dart)  
**Raw JSON Output**: `C:\nexus-bench\bridge_results.json`

## 1. Environment & Scope Notes
- **Host**: Windows 11 Pro 26H2 · Intel i7-9750H (6C/12T) · 15.8 GB RAM
- **Toolchain**: `rustc 1.99.1` (`x86_64-pc-windows-gnullvm`, `wasm32-unknown-unknown`), `Dart 3.10.3`, `Flutter 3.38.4`
- **Scoping Constraint**: Visual Studio C++ Build Tools (`ENV-02`) and Android `cmdline-tools` (`ENV-03`) are not installed locally, so **native Flutter GUI** Windows/Android builds were NOT executed here (scheduled for P1.1/P1.3 CI or post-install). Pure Dart VM `dart:ffi` ↔ compiled Rust `.dll` and Rust `wasm32-unknown-unknown` **were** built and verified directly.

## 2. Measured Results (`dart:ffi` ↔ Rust `cdylib` `--release`)

| Metric | Measured Value | Target / Context |
|---|---:|---|
| Stripped release DLL size (`nexus_bridge_spike.dll`) | **341,504 bytes (333.5 KB)** | Pure `serde`/`serde_json` core |
| ABI version handshake | `1` | Versioned contract verified |
| Typed batch round-trip (20 Unicode items, JSON, 10,000 calls) — p50 | **46.0 µs** (0.046 ms) | — |
| Typed batch round-trip — **p95** | **67.0 µs** (0.067 ms) | **Pass** (`< 1 ms` target; **15× headroom**) |
| Typed batch round-trip — p99 / mean | **119.0 µs / 50.1 µs** | — |
| 64 KB binary buffer transfer (500 calls, alloc/fill/copy/free) — p50 / p95 / p99 | **45.0 / 67.0 / 128.0 µs** | ~32 MB cycled cleanly |
| `dart run` JIT VM RSS before → after 10k batch + 500×64 KB | 178.36 MB → 180.05 MB (**+1.69 MB**) | No runaway leak *(JIT VM baseline ≠ AOT Flutter RSS)* |
| Rust unit tests (`cargo test --release`) | **3 / 3 passed** (0 warnings) | Unicode, panic boundary, cancel |
| Dart integration tests (`dart test -r expanded`) | **6 / 6 passed** | ABI, Unicode, panic, FNV-1a checksum, cancel, stream stop |
| `cargo check --target wasm32-unknown-unknown` | **Passed** (0 warnings, 12.16 s) | Pure core compiles cleanly for Web |

*Important RSS caveat*: `dart run` executes under the JIT compiler VM (`~178 MB` baseline). Actual app idle RAM (`NFR-PERF-04`: desktop `< 150 MB`, mobile `< 100 MB`) MUST be measured on **AOT release Flutter builds** in P2.1/P2.2.

## 3. Critical Real Defect Caught During Testing
During initial `dart test`, test 4 (`64 KB binary buffer transfers`) crashed the Dart VM with exit code 1:
- **Root cause**: `nexus_fake_thumbnail` returned `STATUS_OK` without initializing `err_buf` to `NexusBytes::empty()`. Dart allocated `err_buf` with `malloc` (uninitialized garbage) and called `nexus_bytes_free(err_buf.ref)`, passing garbage into `Vec::from_raw_parts`.
- **Fix applied**: Defensively initialized **all** out-parameters to `NexusBytes::empty()` before `guard_ffi` in Rust, and switched Dart out-param slots to `calloc<NexusBytes>()` (zero-initialized).
- **Architectural takeaway**: Hand-written `unsafe extern "C"` FFI makes subtle UB/lifetime bugs easy to introduce across every new endpoint. Code generation eliminates most of this boilerplate risk.

## 4. Comparison Matrix: Manual `dart:ffi` C-ABI vs `flutter_rust_bridge` (`OQ-03`)

Note: `flutter_rust_bridge` latest crates.io query returned **`2.14.0-beta.2`** (v2.x series actively maintained). It was **not compiled** in this spike; comparison reflects its documented capabilities vs our tested C-ABI spike.

| Criterion | Hand-Written `dart:ffi` C-ABI *(Tested)* | `flutter_rust_bridge` v2.x *(Evaluated via docs/crates.io)* |
|---|---|---|
| Raw latency overhead | **67 µs p95** (JSON + FFI) | Comparable FFI path + minor wrapper overhead (binary codecs faster than JSON) |
| Type safety & UB risk | **High manual risk** (real `malloc`/out-param crash caught in S2!) | **Low** — generated Rust/Dart bindings manage ownership, lifetimes & errors |
| Async / `tokio` / Streams | Manual callbacks + `NativeCallable` / `SendPort` plumbing | Built-in `Future` / `Stream` / cancellation / `tokio` runtime integration |
| Web / WASM support | Separate manual `wasm-bindgen` layer required | First-class Web/WASM target codegen (requires COOP/COEP for threads) |
| Cross-platform build setup | Full manual `.dll`/`.so`/`.dylib`/`.xcframework` + header glue | CargoKit/automated integration across desktop, mobile & Web (verify in P1.1 CI) |
| Panic containment | Manual `catch_unwind` per endpoint | Automatic boundary handling |
| Binary format / zero-copy | Custom `NexusBytes` + manual copy/free | Typed `Uint8List` / zero-copy views supported |
| Version stability note | Zero external bridge dependency churn | Pin exact stable `2.x` release (avoid `beta` in production; verify license in P0.2/S3) |

## 5. Draft Architectural Recommendation (`OQ-03`)
- **Recommended primary contract**: Adopt **`flutter_rust_bridge` (latest stable `2.x`, NOT beta)** in Stage 1 (P1.1) **behind a thin, clean `nexus_api` Rust facade + Dart repository interface** — isolating domain code from bridge-library churn and eliminating hand-written `unsafe` out-param bugs.
- **Keep pure core free of FFI/OS deps**: Notice `nexus_bridge_spike` passed `cargo check --target wasm32-unknown-unknown` cleanly because core DTOs/logic have zero OS coupling. Enforce that same boundary across the 20 modules (`FR-ARCH-03`).
- **Fallback**: Retain a tiny, documented C-ABI escape hatch only if a future target or external plugin host requires raw C symbols.
- **Validation gate carried to P1.1 / P1.3**: Prove `flutter_rust_bridge` builds end-to-end on Windows, Linux, macOS, Android, iOS, and Web/PWA in GitHub Actions (since local host lacks `ENV-02`/`ENV-03` and macOS).
- **WASM note for search/DB**: While our pure core crate compiles to `wasm32`, full native `rusqlite` (bundled C) and `tantivy` (mmap/threads) on Web/PWA require dedicated browser builds/OPFS/WASM adapters (to be scoped honestly as `Degraded` per `PLATFORM_MATRIX.md`, not assumed identical to desktop).
