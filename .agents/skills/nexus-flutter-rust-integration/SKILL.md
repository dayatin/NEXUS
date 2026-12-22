---
name: nexus-flutter-rust-integration
description: >-
  Use when adding or changing typed contracts, DTOs, errors, streams, cancellation tokens, or flutter_rust_bridge bindings between Flutter and Rust.
---

# nexus flutter rust integration

## Procedure

1. Read `docs/architecture/API_BRIDGE_CONTRACTS.md` and `docs/architecture/BRIDGE_SETUP_NOTES.md`.
2. Keep `unsafe_code = "forbid"` in all 20 core crates; isolate generated FRB shims in a leaf crate.
3. Mirror `serde` `snake_case` field names 1:1 in `apps/nexus_app/lib/core/contracts/`.
4. Add both Rust JSON schema tests and Dart parity/Unicode tests (`EC-01`).
5. Verify `cargo test -p nexus-api`, `flutter analyze`, and `flutter test`.
