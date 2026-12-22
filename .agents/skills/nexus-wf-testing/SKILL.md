---
name: nexus-wf-testing
description: >-
  Use when running the full verification pass across Rust, Flutter, contracts, DB migrations, and edge cases.
---

# nexus wf testing

## Procedure

1. Run `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, and Layer 0 `wasm32` check.
2. Run `flutter analyze`, `flutter test`, and supported platform build smoke checks.
3. Run contract parity tests and targeted `EC-*` fault-injection tests for modified modules.
4. Never skip or silence failing tests to meet a budget.
5. Report exact pass/fail counts and platform gaps honestly.
