---
name: nexus-wf-security-audit
description: >-
  Use when running a scheduled or pre-release security, privacy, crypto, prompt-injection, and license audit.
---

# nexus wf security audit

## Procedure

1. Verify zero secrets, keys, `.env`, or DB files tracked in Git history/working tree.
2. Inspect dependency SPDX licenses and RustSec/CVE advisories (`cargo-deny`, `cargo-audit`).
3. Review untrusted parsers, archive extraction, path containment, cloud consent gates, and E2E sync crypto.
4. Verify no AGPL/GPL/`nonfree` contamination exists without explicit approval.
5. Publish findings + remediation status and block release on any critical issue.
