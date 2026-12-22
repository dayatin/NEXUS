# ADR-001: Modular Monolith & Strict 20-Module Boundaries

- **Status**: Accepted (Stage 0 → P0.3/S1)
- **Date**: 2026-12-22
- **Traces To**: `FR-ARCH-02`, `FR-ARCH-03`, `FR-ARCH-01`
- **Evidence**: [NEXUS_REQUIREMENTS.md](../requirements/NEXUS_REQUIREMENTS.md), [P0_2_BRIDGE_REPORT.md](../stage0/P0_2_BRIDGE_REPORT.md) (`wasm32-unknown-unknown` core check passed)

## Context
NEXUS spans 20 distinct technical domains across desktop, mobile, and Web/PWA. Jumping directly to distributed microservices or loosely coupled crates creates premature IPC/build overhead, while a flat monolith quickly devolves into circular imports and OS coupling that breaks mobile/Web builds.

## Decision
1. Implement NEXUS initially as a **modular monolith** organized into a Rust workspace containing **20 strictly separated modules** (`kernel`, `domain`, `api`, `events`, `jobs`, `filesystem`, `metadata`, `indexer`, `search`, `semantic`, `media`, `documents`, `editor`, `ai`, `knowledge`, `workflows`, `storage`, `sync`, `crypto`, `plugins`).
2. Enforce a **strictly acyclic layered dependency DAG** (defined in [SYSTEM_ARCHITECTURE.md](../architecture/SYSTEM_ARCHITECTURE.md)) via Rust crate boundaries and CI checks.
3. Keep Layer 0 (`kernel`, `domain`, `events`) **pure Rust (`wasm32`-clean)** with zero OS, SQLite, FFI, or UI dependencies.
4. Route all OS-specific behavior (watchers, keystores, SAF/bookmarks, HW decoders) through traits and thin platform adapters.

## Consequences
- **Positive**: Fast local builds, single transactional runtime, easy cross-module refactoring, clean WASM/mobile subsetting, zero circular imports.
- **Negative**: Requires discipline to keep adapter traits clean and resist shortcut imports across layers.

## Alternatives Rejected
- **Microservices / multi-process daemons by default**: Unnecessary latency, packaging, RAM (`NFR-PERF-04`), and mobile background restrictions.
- **Single flat crate**: Rapidly breaks layering, testing isolation, and WASM compilation.

## Revisit Triggers
- Extract a module into an isolated helper subprocess when **untrusted C/C++ parsing** (e.g., FFmpeg/PDFium crash isolation) or optional **heavy AI runtimes** (`llama.cpp`) justify process boundaries.
