# NEXUS — Universal File Intelligence Platform

Privacy-first, local-first file intelligence platform preserving original filesystem locations across Windows, Linux, macOS, Android, iOS, and Web/PWA.

> **Current Status**: Stage 0 (`validated`) complete; Stage 1 → **P1.1/S1** (20-crate Rust workspace foundation scaffold) in progress. No application features are claimed complete yet — see [ROADMAP.md](./ROADMAP.md) for honest status labels.

## Key Documentation
- **Requirements & Traceability**: [NEXUS_REQUIREMENTS.md](./docs/requirements/NEXUS_REQUIREMENTS.md) · [ACCEPTANCE_MATRIX.md](./docs/requirements/ACCEPTANCE_MATRIX.md) · [PLATFORM_MATRIX.md](./docs/requirements/PLATFORM_MATRIX.md) · [FORMAT_MATRIX.md](./docs/requirements/FORMAT_MATRIX.md)
- **Stage 0 Research & Benchmarks**: [P0_2_STAGE_SUMMARY.md](./docs/stage0/P0_2_STAGE_SUMMARY.md) · [Search/Vector Report](./docs/stage0/P0_2_SEARCH_BENCHMARK_REPORT.md) · [Bridge Report](./docs/stage0/P0_2_BRIDGE_REPORT.md) · [Dependency/AI/License Audit](./docs/stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md)
- **Architecture & ADRs**: [SYSTEM_ARCHITECTURE.md](./docs/architecture/SYSTEM_ARCHITECTURE.md) · [API_BRIDGE_CONTRACTS.md](./docs/architecture/API_BRIDGE_CONTRACTS.md) · [DATABASE_AND_INDEXING_SPEC.md](./docs/architecture/DATABASE_AND_INDEXING_SPEC.md) · [SECURITY_PRIVACY_SYNC_SPEC.md](./docs/architecture/SECURITY_PRIVACY_SYNC_SPEC.md) · [ADAPTIVE_UI_DESIGN_SPEC.md](./docs/architecture/ADAPTIVE_UI_DESIGN_SPEC.md) · [BENCHMARK_BUDGETS.md](./docs/architecture/BENCHMARK_BUDGETS.md)
- **Tracking**: [ROADMAP.md](./ROADMAP.md) · [TODO.md](./TODO.md) · [CHANGELOG.md](./CHANGELOG.md)

## Workspace Layout
- `crates/nexus-*` — 20-crate Rust modular monolith obeying the acyclic DAG in `SYSTEM_ARCHITECTURE.md`
- `prototypes/` — Stage 0 reference benchmark & bridge spikes (outside root workspace)
- `docs/` — Requirements, ADRs, architecture specs, and Stage 0 reports

## License
Pending user decision (`OQ-07`). No `LICENSE` file has been added yet.
