# NEXUS — Rust Workspace Rules (`crates/`)

Applies to all 20 core crates under `crates/nexus-*` plus the isolated bridge leaf shim `crates/nexus-frb-glue/` (`21` workspace crates total).

- Enforce workspace lints: `unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::all` (`-D warnings` in CI).
- Preserve the strict acyclic DAG (`SYSTEM_ARCHITECTURE.md`). Never add reverse or circular crate dependencies.
- Keep Layer 0 (`nexus-kernel`, `nexus-domain`, `nexus-events`) pure Rust and `wasm32-unknown-unknown`-clean (zero OS, SQLite, FFI, or blocking IO).
- Return structured `NexusError` (`NexusErrorCode`, safe message, `retryable`) across module boundaries; avoid `.unwrap()`/`.expect()` in production paths outside provably infallible code or tests.
- Accept `CancelToken` on long-running loops, scanning, indexing, OCR, AI, editing, and sync routines.
- Enforce memory/page/pixel/decompression caps on every parser/decoder (`EC-08/09`).
- Verify `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and Layer 0 `wasm32` check before closing a Rust subphase.
- If `flutter_rust_bridge` codegen is added, isolate `unsafe` generated code inside a dedicated leaf shim crate so all 20 core crates retain `unsafe_code = "forbid"`.
- Audit licenses & advisories (`cargo-deny`, `cargo-audit`) before adopting any new dependency.
