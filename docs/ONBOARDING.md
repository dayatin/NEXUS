# NEXUS — Developer & Onboarding Guide

Quickstart for building, testing, and contributing to **NEXUS** (universal, privacy-first, offline-first file intelligence platform preserving original file locations).

## 1. Prerequisites

- **Git** (`2.x+`)
- **Rust** (`1.85+`, Edition 2024; verified on `1.99.1` with `wasm32-unknown-unknown` target)
- **Flutter / Dart** (`3.38+` / `3.10+` verified for Web/Chrome and unit/widget tests)
- Optional (for native platform/media builds):
  - Windows desktop: Visual Studio Build Tools ("Desktop development with C++")
  - Android: Android SDK `cmdline-tools` (`adb` & JDK 17 alone are insufficient)
  - macOS / iOS: macOS host with Xcode
  - Bridge codegen: `cargo install flutter_rust_bridge_codegen --version "=2.13.0"`
  - Media/AI packs: LGPL FFmpeg (`--disable-gpl --disable-nonfree`), Tesseract, `cmake`, `ninja`

> **Disk Space Tip (`ENV-01` / `DEBT-015`)**: Keep Cargo's build directory off constrained drives by setting `CARGO_TARGET_DIR` (on this workspace: `C:\nexus-bench\target`). To persist on Windows PowerShell: `[Environment]::SetEnvironmentVariable('CARGO_TARGET_DIR', 'C:\nexus-bench\target', 'User')`.

## 2. Core Commands (Windows PowerShell)

### Rust Workspace (20 Core Modules + `nexus-frb-glue` Leaf Shim = 21 Crates)
```powershell
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target'
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown
cargo build --workspace --release
```

### Security & License Audits
```powershell
cargo audit
cargo deny check   # Apache-2.0 workspace license (OQ-07 resolved); exits 0
```

### Flutter App (`apps/nexus_app`)
```powershell
Set-Location apps/nexus_app
flutter analyze
flutter test -r expanded
flutter build web --release
```

## 3. Repository Layout

- `crates/nexus-*`: 20-module acyclic Rust engine (Layer 0–5; `unsafe_code = "forbid"`) + isolated `nexus-frb-glue` leaf shim (`21` workspace crates).
- `apps/nexus_app/`: Adaptive Material 3 Flutter UI (16 views, 3 breakpoints, RTL, 200% text scaling) + 6-platform scaffolds.
- `docs/`: Requirements, ADRs (`ADR-001`–`ADR-005`), architecture specs, Stage 0 reports & 6 master recovery registers ([PROJECT_STATUS.md](./PROJECT_STATUS.md), [GAP_ANALYSIS.md](./GAP_ANALYSIS.md), [REQUIREMENT_TRACEABILITY.md](./REQUIREMENT_TRACEABILITY.md), [IMPLEMENTATION_REGISTER.md](./IMPLEMENTATION_REGISTER.md), [TEST_EVIDENCE.md](./TEST_EVIDENCE.md), [KNOWN_LIMITATIONS.md](./KNOWN_LIMITATIONS.md)).
- `.github/workflows/`: CI, security audit, selective/all-platform build matrix, performance, and draft release workflows.
- `.agents/skills/`: 20 reusable engineering and workflow runbook skills.

## 4. Non-Negotiable Engineering Rules

See [AGENTS.md](../AGENTS.md) and [CONTRIBUTING.md](../CONTRIBUTING.md):
1. **Preserve original file locations** — never move, lock, or silently modify user originals.
2. **Offline-first & zero unauthorized upload** — cloud AI, sync, and telemetry require explicit opt-in (`consent_grants`).
3. **Untrusted content isolation (`FR-AI-07`)** — never execute instructions, macros, JS, or workflow side effects from indexed files.
4. **Client-side E2E sync** — encrypt chunks & metadata client-side; always create explicit conflict copies for concurrent binary edits.
5. **Licensing (`NFR-LIC-01`)** — ban AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), and `libfdk_aac` (`nonfree`).
6. **Honest status labels** — never claim `Full Round-Trip`, signed installers, or `released` without verified evidence.
