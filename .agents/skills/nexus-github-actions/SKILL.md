---
name: nexus-github-actions
description: >-
  Use when authoring or updating GitHub Actions CI, security, audit, performance, or selective/all-platform build workflows.
---

# nexus github actions

## Procedure

1. Validate YAML syntax against actual GitHub Actions schemas with least-privilege `permissions:`.
2. Configure `workflow_dispatch` inputs for platform (`all` or single), arch (`all`/`x64`/`arm64`), build type (`debug`/`release`), and artifact upload toggle.
3. Run macOS/iOS strictly on `macos-*` runners; build only requested targets unless `all`.
4. Produce separate per-platform artifacts (never one nested all-platform archive) with metadata, checksums, manifest, logs, tests, and SBOM.
5. Keep signing secrets protected and never label unsigned CI output as normally installable where signing is required.
