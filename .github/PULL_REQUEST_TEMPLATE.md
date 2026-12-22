## Summary
- **Stage / Phase / Subphase**: `e.g. Stage 2 -> P2.1 -> S1`
- **Linked Requirement / Issue / ADR**: `FR-* / NFR-* / EC-* / ADR-*`
- **Scope**: Brief description of changes (no unrelated edits).

## Verification Evidence
- [ ] Rust checks (if touched): `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, Layer 0 `wasm32`
- [ ] Flutter checks (if touched): `flutter analyze`, `flutter test`, supported build target
- [ ] Platforms verified locally vs CI-only / blocked stated honestly below
- [ ] No fake, mocked, stubbed, or placeholder functionality labeled complete

## Architecture, Security & Licensing Checklist
- [ ] Respects the 20-module acyclic DAG (`SYSTEM_ARCHITECTURE.md`) and `unsafe_code = "forbid"`
- [ ] Preserves original file locations & offline-first / `consent_grants` privacy invariants
- [ ] Untrusted input, path traversal, archive safety, and prompt-injection boundaries preserved
- [ ] New dependencies checked for SPDX license (`NFR-LIC-01`: no AGPL MuPDF, GPL FFmpeg, `libfdk_aac`) & CVEs
- [ ] Zero build artifacts (`target/`, `build/`, `.dart_tool/`), local DBs, models, or secrets committed
- [ ] `ROADMAP.md`, `TODO.md`, and append-only `CHANGELOG.md` updated without overwriting history

## Limitations / Unverified Areas
- State honestly what was NOT tested locally (e.g., macOS/iOS, signing, real media fixtures).

## Independent Review
- [ ] Security review completed (required for crypto, sync, parsers, archives, AI/workflows, deps)
- [ ] QA review completed
