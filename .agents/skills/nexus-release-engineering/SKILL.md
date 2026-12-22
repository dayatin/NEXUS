---
name: nexus-release-engineering
description: >-
  Use when preparing versioned NEXUS releases, changelogs, installers, signing checks, checksums, SBOMs, or GitHub Releases.
---

# nexus release engineering

## Procedure

1. Confirm all required CI, security, audit, perf, and `ACCEPTANCE_MATRIX.md` gates passed with zero critical defects.
2. Verify version, commit SHA, build metadata, checksums, manifest, test reports, and SBOM accompany every platform artifact.
3. Verify signing/notarization status honestly for Windows, macOS, Android, and iOS; warn explicitly if unsigned.
4. Append release notes to `CHANGELOG.md` without altering historical entries.
5. Wait for explicit user approval before publishing any tag or GitHub Release.
