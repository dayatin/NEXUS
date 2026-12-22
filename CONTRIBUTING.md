# Contributing to NEXUS

Thank you for contributing to **NEXUS**, a privacy-first, local-first universal file intelligence platform.

## Core Principles
Before opening a PR, review [AGENTS.md](./AGENTS.md) and the key invariants:
1. **Preserve original file locations** — never silently move, lock, or modify user files.
2. **Offline-first & zero unauthorized upload** — cloud AI, sync, and telemetry require explicit opt-in (`consent_grants`).
3. **Untrusted content isolation** — never execute instructions, macros, scripts, or workflow side effects from indexed files.
4. **Honest status labels** — never present mocked, stubbed, or unverified features as completed.
5. **Licensing (`NFR-LIC-01`)** — do not introduce AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), or `libfdk_aac` (`nonfree`) without explicit maintainer approval.

## Local Development Setup
- **Rust (`crates/`)**: Keep `CARGO_TARGET_DIR` off small drives if needed (e.g., `C:\nexus-bench\target`).
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown`
- **Flutter (`apps/nexus_app/`)**:
  - `flutter analyze`
  - `flutter test`
  - `flutter build web --release` *(Windows/Android/macOS/iOS native builds require the corresponding OS/SDKs — see [PLATFORM_MATRIX.md](./docs/requirements/PLATFORM_MATRIX.md)).*

## Workflow & PR Expectations
- Follow the one-subphase-at-a-time discipline tracked in [ROADMAP.md](./ROADMAP.md) and [TODO.md](./TODO.md).
- Respect the 20-module acyclic DAG in [SYSTEM_ARCHITECTURE.md](./docs/architecture/SYSTEM_ARCHITECTURE.md).
- Use Conventional Commits (`feat:`, `fix:`, `chore:`, `docs:`, `test:`, `perf:`, `sec:`).
- Update `ROADMAP.md`, `TODO.md`, and append-only `CHANGELOG.md` without altering historical entries.
- Security-sensitive, crypto, sync, archive, parser, or dependency changes require **Security** review; behavioral changes require **QA** verification.
- Never commit build outputs (`target/`, `build/`, `.dart_tool/`), local DBs, models, `.env*`, keys, or secrets.

## License Note
The repository license (`OQ-07`) is pending final maintainer confirmation before a `LICENSE` file is added.
