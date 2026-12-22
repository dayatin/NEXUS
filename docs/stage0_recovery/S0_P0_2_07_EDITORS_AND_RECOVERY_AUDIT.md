# S0-P0.2-07 — Functional Audit: Format-Specific Editors, Undo/Redo & Crash Recovery

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-07`
- **Owner:** Document Editing (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Crate Audited:** `crates/nexus-editor/` (`1,683` src LOC, `619` `tests/` LOC)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: source-level API & format registry audit *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Real Implementation vs Read-Only / Trait-Only Formats

| Capability | File | Real Today? | Honest Status |
|---|---|---|---|
| Edit sessions, undo/redo (`64`), `32 MB` cap, conflict copy | `session.rs` | **YES** | Pure-Rust `EditSession` with dual `mtime_ms`+SHA-256 `EC-11` detection |
| `NXRS` autosave & crash recovery | `recovery.rs` | **YES** | `write_autosave`, `load_recovery`, `recover_session`, `discard_recovery` |
| TXT & Markdown round-trip (BOM, LF/CRLF, frontmatter) | `text_editor.rs` | **YES (`FullRoundTrip`)** | UTF-8 only; verified by `golden_roundtrip.rs` |
| CSV & TSV round-trip (RFC-4180 quoting, formula guard) | `csv_editor.rs` | **YES (`FullRoundTrip`)** | UTF-8 only; verified by `golden_roundtrip.rs` |
| PDF, DOCX, ODT, XLSX editing | `formats.rs` | **NO (`ReadOnly`)** | `DocumentFormatEditor` trait + `UnavailableFormatEditor` only (`BUG-003`) |
| Image pixel ops (`RgbaImage`) | `media_editor.rs` | **PARTIAL (RAM only)** | In-memory pixel ops; **no file encode/decode** (`UnavailableMediaExporter`) |
| Audio PCM ops (`trim`, `fade`, `normalize`) | `media_editor.rs` | **PARTIAL (RAM only)** | NaN-safe `f32` PCM ops; **no audio file encode/decode** |
| Video edit-plan validator + `BANNED_CODECS` | `media_editor.rs` | **YES (policy only)** | Bans `libx264`, `libx265`, `libfdk_aac` (`NFR-LIC-01`); **no renderer/exporter** |
| Unified Editors UI, tabs, diff, recovery dialog | `apps/nexus_app/` + `nexus-api` | **NO** | Static `NexusEmptyState(planned)` card (`BUG-002`, `BUG-005`) |

---

## 2. Findings Logged
- **`DEBT-019` (Low — Semantics & Scope):** `UnavailableFormatEditor` returns `NexusErrorCode::ModelUnavailable` (`formats.rs:148`) instead of a format-unsupported error code; `recovery.rs` (`NXRS`) is not encrypted at rest and not ignored in `.gitignore` (`DEBT-006`); UTF-16/Latin-1 legacy encodings are not handled in `text_editor.rs` / `csv_editor.rs`.
- Refines existing IDs `BUG-002`, `BUG-003`, `BUG-005`, `DEBT-006`.

## 3. Acceptance Criteria Verification & Next Step
- [x] Audited all 7 source files in `crates/nexus-editor/src/` and `formats.rs` honesty tiers.
- [x] Confirmed zero inflated claims — only UTF-8 `txt`/`md`/`csv`/`tsv` marked `FullRoundTrip`; binary Office/PDF marked `ReadOnly`.
- [x] Read-only audit: zero source modifications.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-08` — Functional Audit: Organization, Workflows, Plugins, Sync, Crypto & Security** (`READY`, awaiting explicit approval).
