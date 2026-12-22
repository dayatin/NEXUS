---
name: nexus-architecture-review
description: >-
  Use when reviewing NEXUS module boundaries, ADRs, API contracts, or proposed structural changes against the 20-module acyclic DAG.
---

# nexus architecture review

## Procedure

1. Read `AGENTS.md`, `docs/architecture/SYSTEM_ARCHITECTURE.md`, and relevant `docs/adr/ADR-*.md`.
2. Verify zero reverse or circular crate dependencies across `crates/nexus-*`.
3. Confirm Layer 0 (`kernel`, `domain`, `events`) remains pure and `wasm32-unknown-unknown`-clean.
4. Verify new bridge endpoints stay behind `nexus-api` and `NexusEngineRepository`.
5. Report violations with exact file/crate references and smallest corrective change.
