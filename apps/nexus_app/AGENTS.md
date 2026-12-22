# NEXUS — Flutter / Dart & Adaptive UI Rules (`apps/nexus_app/`)

Applies to the multi-platform Flutter app across Windows, Linux, macOS, Android, iOS, and Web/PWA.

- Use Material 3 (`useMaterial3: true`), live `light`/`dark`/`system` themes, and semantic design tokens (`docs/architecture/ADAPTIVE_UI_DESIGN_SPEC.md`).
- Support all three responsive breakpoints: compact (`< 600 dp`), medium (`600–1024 dp`), and expanded (`> 1024 dp`), ensuring all 16 views remain reachable within ≤ 2 interactions.
- Accessibility is mandatory: WCAG AA contrast, keyboard traversal/focus rings, `Semantics` labels, reduced-motion respect, RTL mirroring, and overflow-free scaling up to 200% text size.
- Virtualize large lists/grids (`ListView.builder` / `SliverGrid`), decode thumbnails off-UI thread, and keep scrolling at 60 FPS.
- **No direct Rust/FFI imports in widgets**: route engine calls through `NexusEngineRepository` and typed DTOs in `lib/core/contracts/` matching `nexus-api` `serde` JSON 1:1.
- Surface honest states (`empty`, `loading`, `error`, `offline`, `unsupported-on-platform`, `model-unavailable`) — never populate fake files, fabricated analytics, or mocked AI responses.
- Verify `flutter analyze`, `flutter test` (unit + widget/overflow tests), and supported build targets before closing a UI subphase.
