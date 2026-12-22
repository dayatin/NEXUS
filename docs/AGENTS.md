# NEXUS — Documentation & Governance Rules (`docs/`)

Applies to requirements, ADRs, architecture specs, Stage 0 reports, and engineering registries.

- Use exact traceability IDs (`FR-*`, `NFR-*`, `EC-*`, `OQ-*`, `ADR-*`) and keep cross-links valid (relative Markdown links; zero broken paths).
- Mark every numeric target honestly as either `Evidence-Backed` (citing measured artifact) or `Provisional`/`Pending` — never present assumptions as benchmarks.
- ADRs must include: `Status`, `Date`, `Traces To`, `Evidence`, `Context`, `Decision`, `Consequences`, `Alternatives Rejected`, and `Revisit Triggers`.
- Never leave untagged `TBD` placeholders; tag any deferred item with its owning phase/subphase.
- `CHANGELOG.md` is strictly **append-only** — never overwrite or duplicate historical entries.
- State unsigned CI build limitations honestly where OS signing/notarization is required (macOS, iOS, Windows).
