---
name: nexus-security-review
description: >-
  Use when conducting independent security, privacy, cryptography, dependency license, or threat-model reviews for NEXUS changes.
---

# nexus security review

## Procedure

1. Read `docs/architecture/SECURITY_PRIVACY_SYNC_SPEC.md` and `docs/requirements/ACCEPTANCE_MATRIX.md`.
2. Audit path handling, archive extraction (`EC-09/10`), prompt-injection boundaries (`EC-16`), and consent gates (`FR-AI-03`).
3. Verify E2E encryption uses client-controlled keys, AAD, and explicit binary conflict copies (no binary CRDT).
4. Inspect dependency SPDX licenses and CVEs (`cargo-deny` / `cargo-audit` where available).
5. Classify findings by severity; block sign-off on any unresolved critical issue.
