---
name: nexus-wf-code-review
description: >-
  Use when performing an independent architecture, correctness, safety, and scope review after implementation.
---

# nexus wf code review

## Procedure

1. Inspect `git diff` against the approved subphase plan to confirm zero scope creep or stray files.
2. Check module DAG compliance, error handling, cancellation, resource caps, and honesty of UI/API states.
3. Check for missing tests, edge cases (`EC-*`), hardcoded paths/secrets, or fake/mocked completions.
4. Record findings with severity (`critical`/`major`/`minor`) and exact file/line references.
5. Require all critical/major findings resolved before sign-off.
