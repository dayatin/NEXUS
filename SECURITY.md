# Security Policy

## Supported Versions
NEXUS is currently **pre-1.0 (Stage 1 foundation)**. Security fixes apply to the latest `main` branch only.

| Version / Branch | Supported |
|---|---|
| `main` (pre-1.0 development) | Yes |
| Tagged releases | None published yet |

## Reporting a Vulnerability
**Please DO NOT report security vulnerabilities in public GitHub issues, discussions, or pull requests.**

Once this repository is hosted on GitHub (Stage 1 → P1.3), report vulnerabilities privately via **GitHub Private Vulnerability Reporting** (`Security` → `Report a vulnerability`), or contact the repository maintainer directly. Include:
- Affected component/crate/platform and commit SHA
- Reproduction steps or proof-of-concept (no real user secrets)
- Impact assessment and any suggested mitigation

We aim to acknowledge reports within 72 hours and coordinate remediation before public disclosure.

## Security & Privacy Commitments
- **No unauthorized cloud upload**: core features operate offline; cloud AI & sync require explicit `consent_grants`.
- **Client-side E2E sync encryption**: content blobs and metadata are encrypted on client devices; binary files never rely on unsafe CRDT merging.
- **Untrusted input isolation**: parsers enforce memory/page/pixel/decompression caps (`EC-08/09`), root path containment (`EC-10`), and prompt-injection separation (`FR-AI-07`).
- **Supply-chain hygiene**: automated dependency/license audits (`cargo-deny`, `cargo-audit`) and per-platform SBOMs are scheduled in Stage 1 → P1.3.
