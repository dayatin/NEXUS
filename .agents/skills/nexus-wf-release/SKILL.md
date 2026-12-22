---
name: nexus-wf-release
description: >-
  Use when running the final Stage 11 or milestone release readiness and publishing checklist.
---

# nexus wf release

## Procedure

1. Confirm phase/stage integration gates, security audit, license/SBOM audit, and perf gates are all green.
2. Verify selective & `all` GitHub Actions platform matrix artifacts, checksums, manifests, and signing honesty.
3. Update `CHANGELOG.md`, release documentation, and `docs/{PROJECT_STATUS,KNOWN_LIMITATIONS,TEST_EVIDENCE}.md` with verified capabilities and known limitations.
4. Obtain explicit user approval prior to tagging or publishing a GitHub Release.
5. Record post-release verification status as `APPROVED` / released only after live checks pass.
