---
name: nexus-cross-platform-testing
description: >-
  Use when planning or executing unit, integration, contract, golden-fixture, fuzz, accessibility, or multi-platform tests.
---

# nexus cross platform testing

## Procedure

1. Map test coverage directly to `FR-*`, `NFR-*`, and `EC-01..20` in `docs/requirements/ACCEPTANCE_MATRIX.md`.
2. Run Rust (`fmt`, `clippy`, `test`, `wasm32`) and Flutter (`analyze`, `test`, `build`) checks for touched areas.
3. Distinguish locally verified platforms from CI-only or SDK-blocked platforms honestly.
4. Prioritize behavior & edge-case tests over vanity line-coverage numbers (target ≥ 90% core logic).
5. Capture exact command exit codes and summary lines as evidence.
