# NEXUS — Developer & Onboarding Guide

Quickstart for building, testing, and contributing to **NEXUS** (universal, privacy-first, offline-first file intelligence platform preserving original file locations).

## 1. Prerequisites

- **Git** (`2.x+`)
- **Rust** (`1.85+`, Edition 2024; verified on `1.99.1` with `wasm32-unknown-unknown` target)
- **Flutter / Dart** (`3.38+` / `3.10+` verified for Web/Chrome and unit/widget tests)
- Optional (for native platform/media builds):
  - Windows desktop: Visual Studio Build Tools ("Desktop development with C++")
  - Android: Android SDK `cmdline-tools`
  - macOS / iOS: macOS host with Xcode
  - Media/AI packs: LGPL FFmpeg (`--disable-gpl --disable-nonfree`), Tesseract, `cmake`, `ninja`

> **Disk Space Tip (`ENV-01`)**: Keep Cargo's build directory off constrained drives by setting `CARGO_TARGET_DIR` (on this workspace: `C:\nexus-bench\target`).

## 2. Core Commands (Windows PowerShell)

### Rust Workspace (All 20 Modules)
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
cargo deny check   # note: 20 internal nexus-* crates await OQ-07 LICENSE choice
```

### Flutter App (`apps/nexus_app`)
```powershell
Set-Location apps/nexus_app
flutter analyze
flutter test -r expanded
flutter build web --release
```

## 3. Repository Layout

- `crates/nexus-*`: 20-module acyclic Rust engine (Layer 0–5; `unsafe_code = "forbid"`).
- `apps/nexus_app/`: Adaptive Material 3 Flutter UI (16 views, 3 breakpoints, RTL, 200% text scaling) + 6-platform scaffolds.
- `docs/`: Requirements, ADRs (`ADR-001`–`ADR-005`), architecture specs, Stage 0 benchmark/license reports, engineering registry, and P9.1/P9.2 release docs.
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
