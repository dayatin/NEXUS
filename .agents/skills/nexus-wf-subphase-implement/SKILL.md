---
name: nexus-wf-subphase-implement
description: >-
  Use when executing an approved single NEXUS subphase end-to-end under the strict approval protocol.
---

# nexus wf subphase implement

## Procedure

1. Verify explicit user approval, scope, exclusions, acceptance criteria, and token ceiling before editing.
2. Implement only within approved files/modules; preserve existing behavior and avoid unrelated refactors.
3. Run all required formatters, linters, tests, and build checks; fix real failures immediately.
4. Update `ROADMAP.md`, `TODO.md`, append-only `CHANGELOG.md`, and affected master registers (`docs/{PROJECT_STATUS,GAP_ANALYSIS,REQUIREMENT_TRACEABILITY,IMPLEMENTATION_REGISTER,TEST_EVIDENCE,KNOWN_LIMITATIONS}.md`) with honest uppercase status (`IMPLEMENTED`).
5. Present evidence, limitations, and commit info; stop and wait for explicit approval.
