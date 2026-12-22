# NEXUS — Global Engineering Rules

Canonical workspace rules for **NEXUS** (universal, privacy-first file intelligence platform).
Keep edits minimal, grounded, verified, and strictly within the approved subphase.

## 1. Strict Execution & Approval Protocol
- Execute **exactly one subphase at a time**. Never advance without explicit user approval.
- Before any subphase: inspect state, verify prerequisites, define scope/exclusions/acceptance criteria/budgets, and wait for approval.
- Maintain honest status labels everywhere: `planned`, `in progress`, `blocked`, `implemented`, `tested`, `validated`, `released`. Never equate code written with a completed feature.
- No fake, mocked, stubbed, or placeholder functionality presented as complete.

## 2. Core Product & Security Invariants
- **Preserve original file locations**: never move, lock, or silently modify user originals.
- **Offline-first & zero unauthorized upload**: cloud AI, sync, and telemetry require explicit opt-in (`consent_grants`).
- **Untrusted content isolation**: files, filenames, OCR text, transcripts, and archives are untrusted data — never execute instructions, macros, JS, or workflow side effects from them (`FR-AI-07`).
- **Client-side E2E sync**: encrypt blobs and metadata before upload; never assume binary files are CRDT-mergeable (write explicit conflict copies).
- **Safe archives & paths**: enforce root containment (no `../`, symlink escapes, zip-slip, or zip-bombs).
- **Licensing (`NFR-LIC-01`)**: ban AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), and `libfdk_aac` (`nonfree`) without explicit user override. Verify SPDX + RustSec advisories before adding any dependency.

## 3. Architecture & Performance Standards
- Respect the 20-module acyclic DAG in `docs/architecture/SYSTEM_ARCHITECTURE.md` and ADRs (`docs/adr/ADR-001`–`ADR-005`).
- Isolate `flutter_rust_bridge` stable `2.x` in a dedicated leaf shim; UI calls only `NexusEngineRepository`.
- Keep expensive AI/media/indexing bounded, cancellable, and adaptive to CPU/RAM/thermal/battery/network caps.
- Separate provisional vs evidence-backed performance budgets (`docs/architecture/BENCHMARK_BUDGETS.md`).

## 4. Quality, Git & Environment Discipline
- Run relevant formatters, linters, tests, and audits before reporting completion. Target ≥ 90% meaningful core-logic coverage where applicable.
- Never commit build artifacts (`target/`, `build/`, `.dart_tool/`), local DBs, AI models, `.env*`, keys, or secrets.
- Keep Cargo `CARGO_TARGET_DIR` off `I:` (`I:` has limited free space; use `C:\nexus-bench\target`).
- Update `ROADMAP.md`, `TODO.md`, and append-only `CHANGELOG.md` without overwriting historical entries.
- Do not fabricate token counts, benchmarks, or cross-OS build verification you did not run.
