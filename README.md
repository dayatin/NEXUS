# NEXUS — Universal File Intelligence Platform

Privacy-first, local-first file intelligence platform preserving original filesystem locations across Windows, Linux, macOS, Android, iOS, and Web/PWA.

> **Current Status**: **Stages 0–8 & P9.1 `validated`** — **all 20/20 Rust DAG modules implemented & tested** (`79/79` Rust tests + `--release` + `wasm32`, `cargo-audit` 0 CVEs) and adaptive Material 3 Flutter Web shell verified (`13/13` tests + `build\web`). **`P9.2/S1` release-readiness package is `implemented` (`v0.1.0` pre-release — NOT yet signed, tagged, or published).** See [ROADMAP.md](./ROADMAP.md) and [RELEASE_READINESS_v0.1.0.md](./docs/releases/RELEASE_READINESS_v0.1.0.md) for honest status and open blockers.

## Key Documentation
- **Onboarding & Release Readiness**: [ONBOARDING.md](./docs/ONBOARDING.md) · [P9_1_VERIFICATION_AND_AUDIT_REPORT.md](./docs/releases/P9_1_VERIFICATION_AND_AUDIT_REPORT.md) · [RELEASE_READINESS_v0.1.0.md](./docs/releases/RELEASE_READINESS_v0.1.0.md)
- **Requirements & Traceability**: [NEXUS_REQUIREMENTS.md](./docs/requirements/NEXUS_REQUIREMENTS.md) · [ACCEPTANCE_MATRIX.md](./docs/requirements/ACCEPTANCE_MATRIX.md) · [PLATFORM_MATRIX.md](./docs/requirements/PLATFORM_MATRIX.md) · [FORMAT_MATRIX.md](./docs/requirements/FORMAT_MATRIX.md)
- **Stage 0 Research & Benchmarks**: [P0_2_STAGE_SUMMARY.md](./docs/stage0/P0_2_STAGE_SUMMARY.md) · [Search/Vector Report](./docs/stage0/P0_2_SEARCH_BENCHMARK_REPORT.md) · [Bridge Report](./docs/stage0/P0_2_BRIDGE_REPORT.md) · [Dependency/AI/License Audit](./docs/stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md)
- **Architecture & ADRs**: [SYSTEM_ARCHITECTURE.md](./docs/architecture/SYSTEM_ARCHITECTURE.md) · [API_BRIDGE_CONTRACTS.md](./docs/architecture/API_BRIDGE_CONTRACTS.md) · [DATABASE_AND_INDEXING_SPEC.md](./docs/architecture/DATABASE_AND_INDEXING_SPEC.md) · [SECURITY_PRIVACY_SYNC_SPEC.md](./docs/architecture/SECURITY_PRIVACY_SYNC_SPEC.md) · [ADAPTIVE_UI_DESIGN_SPEC.md](./docs/architecture/ADAPTIVE_UI_DESIGN_SPEC.md) · [BENCHMARK_BUDGETS.md](./docs/architecture/BENCHMARK_BUDGETS.md)
- **Governance & CI**: [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md) · [GITHUB_POLICIES.md](./docs/engineering/GITHUB_POLICIES.md) · [AGENTS_REGISTRY.md](./docs/engineering/AGENTS_REGISTRY.md)
- **Tracking**: [ROADMAP.md](./ROADMAP.md) · [TODO.md](./TODO.md) · [CHANGELOG.md](./CHANGELOG.md)

## Workspace Layout
- `crates/nexus-*` — 20-crate Rust modular monolith obeying the acyclic DAG in `SYSTEM_ARCHITECTURE.md` (`unsafe_code = "forbid"`)
- `apps/nexus_app/` — 6-platform Flutter scaffold + Material 3 16-view adaptive shell (`flutter_rust_bridge` live leaf shim deferred; see [BRIDGE_SETUP_NOTES.md](./docs/architecture/BRIDGE_SETUP_NOTES.md))
- `prototypes/` — Stage 0 reference benchmark & bridge spikes (outside root workspace)
- `docs/` — Requirements, ADRs, architecture specs, Stage 0 reports, onboarding & release readiness docs
- `.github/workflows/` — CI, security/audit, selective/all-platform build matrix, performance & draft release workflows
- `.agents/skills/` — 20 reusable engineering & workflow runbook skills

## License
Core NEXUS workspace is licensed under the **[Apache License, Version 2.0](./LICENSE)** (`SPDX: Apache-2.0`, resolving `OQ-07`). Optional future paid/enterprise add-ons or hosted services may be licensed separately outside this open-source workspace.
