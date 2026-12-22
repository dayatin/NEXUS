---
name: nexus-adaptive-ui
description: >-
  Use when building or reviewing NEXUS Flutter Material 3 screens, responsive layouts, accessibility, localization, or RTL behavior.
---

# nexus adaptive ui

## Procedure

1. Read `apps/nexus_app/AGENTS.md` and `docs/architecture/ADAPTIVE_UI_DESIGN_SPEC.md`.
2. Support `<600 dp`, `600-1024 dp`, and `>1024 dp` breakpoints and all 16 view routes.
3. Verify light/dark/system themes, WCAG AA contrast, keyboard focus, `Semantics`, RTL, and 200% text scaling.
4. Virtualize large lists/grids and include honest empty/loading/error/offline states.
5. Run `flutter analyze` and widget tests checking for layout overflow.
