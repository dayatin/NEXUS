---
name: nexus-document-editing
description: >-
  Use when implementing document extraction, OCR, or editing engines for PDF, DOCX, ODT, Markdown, TXT, CSV, or XLSX.
---

# nexus document editing

## Procedure

1. Read `docs/requirements/FORMAT_MATRIX.md` and `ADR-005`.
2. Ban AGPL MuPDF without explicit override; never execute macros, PDF JS, or DDE formulas.
3. Implement edit sessions with undo/redo, autosave, crash recovery, and external-edit conflict checks (`EC-11/12`).
4. Run golden round-trip diff tests verifying formatting/metadata preservation before raising any format tier (`FR-ED-03`).
5. Surface honest warnings for unsupported features or read-only formats.
