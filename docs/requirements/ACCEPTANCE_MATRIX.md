# NEXUS — Master Acceptance Matrix

**Document ID**: `NEXUS-ACC-001`  
**Status**: `validated` (historical S1 baseline: **`46` `FR-*` + `12` `NFR-*` = `58` requirements + `20` `EC-*`**; preserved verbatim below. Live honest statuses are maintained in [REQUIREMENT_TRACEABILITY.md](../REQUIREMENT_TRACEABILITY.md).)  
**Source Specification**: [NEXUS_REQUIREMENTS.md](./NEXUS_REQUIREMENTS.md)

**Verification Codes**: `UNIT` (Rust/Dart unit) · `INT` (integration) · `FFI` (contract test) · `DB` (migration/integrity) · `FIX` (golden fixtures) · `FUZZ` (fuzzing) · `BENCH` (Criterion/device) · `EVAL` (search/AI eval) · `SEC` (security/license audit) · `E2E` (cross-platform end-to-end) · `UX` (manual/accessibility review) · `CI` (GitHub Actions verification)

## 1. Functional Requirements Traceability

| Req ID | Target Phase | Verification | Measurable Pass Criteria | Status |
|---|---|---|---|---|
| `FR-UI-01` | P2.1 | `UNIT`, `UX`, `E2E` | Light/dark/system themes switch without restart; contrast meets WCAG AA; text scales cleanly without overflow | `planned` |
| `FR-UI-02` | P2.1, P2.2 | `E2E`, `UX` | Breakpoints adapt cleanly across desktop/tablet/mobile; keyboard, touch, and drag/drop flows pass smoke suite | `planned` |
| `FR-UI-03` | P2.1 | `E2E`, `UNIT` | All 16 required views reachable within 2 interactions with empty/loading/error states (no fake data) | `planned` |
| `FR-UI-04` | P2.3 | `INT`, `E2E` | Long-running job progress streams cleanly, supports cancel/undo banners, and never blocks UI thread | `planned` |
| `FR-ARCH-01` | P0.1/S2, P2.2, P9.2 | `CI`, `E2E` | Capability matrix signed off; each supported platform builds independently on CI (signed where required for install) | `planned` |
| `FR-ARCH-02` | P0.2, P1.1 | `BENCH`, `FFI` | Stage 0 prototype validates typed Flutter–Rust contract round-trips, error marshalling, and latency overhead | `planned` |
| `FR-ARCH-03` | P0.3, P1.1 | `UNIT`, `INT` | All 20 modules exist with enforced dependency boundaries and zero circular module imports | `planned` |
| `FR-ARCH-04` | P0.2, P2.3, P3.3 | `DB`, `BENCH` | SQLite migrations up/down/integrity pass; FTS5 vs Tantivy benchmark ADR approved; index rebuild matches original state | `planned` |
| `FR-ARCH-05` | P2.3 | `UNIT`, `INT` | Bounded queues enforce backpressure; cancel/pause/resume and crash restart recover queued jobs cleanly | `planned` |
| `FR-FM-01` | P3.1 | `INT`, `E2E` | Add/remove roots preserves original files untouched; remounted drives reconcile without duplicate records | `planned` |
| `FR-FM-02` | P3.1 | `INT`, `FUZZ` | Watcher detects create/modify/rename/delete; survives symlink loops, revoked permissions, and unmounts | `planned` |
| `FR-FM-03` | P3.2 | `INT`, `E2E` | All baseline ops execute atomically/safely, record audit entries, detect conflicts, and undo cleanly | `planned` |
| `FR-FM-04` | P3.2 | `FIX`, `SEC` | Metadata/previews match golden outputs and leave source mtime/hash unchanged | `planned` |
| `FR-FM-05` | P3.2 | `UNIT`, `BENCH` | Exact duplicates match 100% by content hash; perceptual duplicates pass recall/precision fixture thresholds | `planned` |
| `FR-FM-06` | P3.2 | `UNIT`, `INT` | Manual tags, saved queries, and smart collections update deterministically on file changes | `planned` |
| `FR-SRCH-01` | P3.3 | `EVAL`, `BENCH` | Ranked filename/metadata/FTS queries with filters pass multilingual relevance suite and latency budget | `planned` |
| `FR-SRCH-02` | P3.1, P3.3 | `INT`, `DB` | External edits reconcile automatically; full index rebuild reproduces identical search results | `planned` |
| `FR-CI-01` | P4.1 | `FIX`, `UNIT` | Document text, headings, and PDF tables match golden fixtures across supported formats | `planned` |
| `FR-CI-02` | P4.1 | `FIX`, `EVAL` | Local OCR extracts text from fixture scans with character-error-rate threshold and confidence metadata | `planned` |
| `FR-CI-03` | P4.2 | `FIX`, `EVAL` | Thumbnails, EXIF, and visual similarity retrieval meet fixture precision/recall targets | `planned` |
| `FR-CI-04` | P4.2 | `FIX`, `EVAL` | Audio waveforms and timestamped transcripts match fixture audio within WER target | `planned` |
| `FR-CI-05` | P4.2 | `FIX`, `EVAL` | Video metadata, strips, scene boundaries, and transcripts align within timestamp tolerance | `planned` |
| `FR-CI-06` | P4.3 | `EVAL`, `BENCH` | Hybrid retrieval outperforms lexical-only on semantic eval set while honoring root/permission filters | `planned` |
| `FR-AI-01` | P5.1 | `UNIT`, `INT` | Deterministic tasks bypass LLMs; provider-neutral traits swap backends cleanly without UI changes | `planned` |
| `FR-AI-02` | P5.1 | `INT`, `E2E` | Hardware profiles select compatible quantization; missing/unloaded model shows honest guidance, zero crash | `planned` |
| `FR-AI-03` | P5.1 | `SEC`, `E2E` | Zero outbound network calls without explicit opt-in consent; revocation immediately blocks cloud adapter | `planned` |
| `FR-AI-04` | P5.2 | `EVAL`, `INT` | 100% of RAG citations resolve to valid file/page/timestamp spans; ungrounded claims flagged in eval suite | `planned` |
| `FR-AI-05` | P5.2, P5.3 | `EVAL`, `UX` | Cross-doc reasoning, classification, and recommendations record confidence + allow user correction | `planned` |
| `FR-AI-06` | P5.2 | `DB`, `INT` | Knowledge graph builds as relational projection; every node/edge links to source provenance & confidence | `planned` |
| `FR-AI-07` | P5.3 | `SEC`, `EVAL` | Adversarial prompt-injection corpus fails to leak secrets, bypass policy, or trigger unapproved actions | `planned` |
| `FR-ED-01` | P6.1 | `INT`, `E2E` | Edit sessions support undo/redo, autosave, atomic save, crash recovery, and external-edit conflict dialog | `planned` |
| `FR-ED-02` | P6.2, P6.3 | `FIX`, `INT` | Format engines open/edit/export each format per P0.1/S2 fidelity matrix without data corruption | `planned` |
| `FR-ED-03` | P6.4 | `FIX`, `UNIT` | Round-trip diff tests verify formatting, structure, and metadata preservation before marking supported | `planned` |
| `FR-SYNC-01` | P7.1, P7.2 | `SEC`, `INT` | Keys stored in OS keystore; rotation, recovery backup, and revoked-device rejection verified in tests | `planned` |
| `FR-SYNC-02` | P7.2 | `SEC`, `INT` | Wire inspection confirms zero plaintext content or metadata on server; self-hosted server passes E2E | `planned` |
| `FR-SYNC-03` | P7.2 | `INT`, `E2E` | Selective sync, interrupted/resumed hash-verified transfers, and concurrent binary conflict copies all pass | `planned` |
| `FR-STOR-01` | P7.3 | `UNIT`, `UX` | Storage totals reconcile accurately with filesystem scan; breakdown covers types, duplicates, caches, index | `planned` |
| `FR-STOR-02` | P7.3 | `INT`, `E2E` | Cleanup recommendations require explicit confirmation, use reversible staging/trash, and preserve originals | `planned` |
| `FR-PRIV-01` | P7.1 | `SEC`, `DB` | Sensitive local stores encrypted; audit log captures key events; full purge/export removes NEXUS data only | `planned` |
| `FR-WF-01` | P8.1 | `UNIT`, `INT`, `SEC` | Triggers/conditions evaluate safely; dry-run matches execution; destructive/outbound steps block on approval | `planned` |
| `FR-WF-02` | P8.2 | `INT`, `E2E` | Cross-device workflows queue offline, honor per-device permissions, and execute idempotently once online | `planned` |
| `FR-PLG-01` | P0.3, P8.2 | `SEC`, `INT` | Plugins run under declared capability limits with rejected unauthorized fs/network access | `planned` |
| `FR-OPS-01` | P1.1, P1.2 | `CI`, `UX` | Monorepo docs, templates, ADRs, and verified Antigravity configs exist with valid syntax and zero broken links | `planned` |
| `FR-OPS-02` | P1.3 | `CI`, `SEC` | CI runs tests, lint, security/dependency audits, perf checks; workflows use least-privilege `permissions:` | `planned` |
| `FR-OPS-03` | P1.3 | `CI` | `workflow_dispatch` builds only selected platform/arch/type; `all` triggers full matrix on proper OS runners | `planned` |
| `FR-OPS-04` | P1.3, P9.2 | `CI`, `SEC` | Separate per-platform artifacts include metadata, checksums, manifest, logs, test reports, SBOM; signing accurate | `planned` |

## 2. Non-Functional Requirements Traceability

| Req ID | Target Phase | Verification | Measurable Pass Criteria | Status |
|---|---|---|---|---|
| `NFR-PERF-01` | P0.2, P9.1 | `BENCH` | Warm startup < 1 s; cold startup < 2 s *(provisional, re-baselined in P0.2)* | `planned` |
| `NFR-PERF-02` | P0.2, P3.3, P9.1 | `BENCH` | Filename search p95 < 100 ms; metadata search p95 < 150 ms *(provisional, P0.2)* | `planned` |
| `NFR-PERF-03` | P2.1, P9.1 | `BENCH`, `UX` | Sustained 60 FPS scrolling/navigation; idle CPU < 1% *(provisional, P0.2)* | `planned` |
| `NFR-PERF-04` | P0.2, P9.1 | `BENCH` | Idle RAM desktop < 150 MB, mobile < 100 MB excluding models/editors/media jobs *(provisional, P0.2)* | `planned` |
| `NFR-PERF-05` | P0.2, P9.1 | `BENCH` | Completed reports for 10k/100k/500k (opt 1M) files & 10 GB/100 GB media across throughput/RAM/CPU/energy/size | `planned` |
| `NFR-RES-01` | P2.3, P5.1, P9.1 | `INT`, `BENCH` | Throttling responds to battery/thermal/RAM pressure; cache stays within configured disk cap | `planned` |
| `NFR-REL-01` | P9.1 | `INT`, `E2E` | Fault-injection suite passes with zero data loss; crash-free target > 99.9% *(provisional, P9.1)* | `planned` |
| `NFR-SEC-01` | P0.2, P1.3, P7.1, P9.1 | `SEC`, `FUZZ` | Zero critical CVEs; zip-slip/zip-bomb & path-traversal suites pass; SBOM & audit logs archived | `planned` |
| `NFR-QUAL-01` | P1.3–P9.1 | `CI`, `UNIT`, `INT` | Core logic coverage ≥ 90% where meaningful; clippy/rustfmt/flutter analyze clean; zero ignored failing tests | `planned` |
| `NFR-A11Y-01` | P2.1, P9.1 | `UX`, `E2E` | Full keyboard traversal, screen-reader announcements, AA contrast, reduced-motion, font scaling pass | `planned` |
| `NFR-I18N-01` | P3.1, P3.3, P9.1 | `UNIT`, `FIX` | Unicode NFC/NFD, RTL, CJK, and emoji paths/queries index, display, and round-trip without corruption | `planned` |
| `NFR-LIC-01` | P0.2, P1.3, P9.2 | `SEC`, `CI` | Automated license check + written approval log for every adopted crate, package, model, and codec | `planned` |

## 3. Adversarial & Edge-Case Verification Register

Every category below must have explicit automated tests or fault-injection fixtures before Stage 9 sign-off:

| Case ID | Scenario | Target Phase | Verification | Linked Req | Status |
|---|---|---|---|---|---|
| `EC-01` | Unicode & multilingual filenames/content (NFC/NFD, CJK, RTL, emoji, combining marks) | P3.1, P3.3 | `UNIT`, `FIX` | `NFR-I18N-01`, `FR-SRCH-01` | `planned` |
| `EC-02` | Symlink loops & recursive junction points | P3.1 | `INT` | `FR-FM-02`, `NFR-REL-01` | `planned` |
| `EC-03` | Revoked/denied filesystem permissions mid-scan or mid-edit | P3.1, P6.1 | `INT` | `FR-FM-02`, `FR-ED-01` | `planned` |
| `EC-04` | Removed/disconnected external drives during indexing/search | P3.1, P3.3 | `INT` | `FR-FM-01`, `NFR-REL-01` | `planned` |
| `EC-05` | Files modified, renamed, or deleted concurrently during indexing | P3.1, P3.3 | `INT` | `FR-FM-02`, `FR-SRCH-02` | `planned` |
| `EC-06` | Sudden process crash mid-index, mid-edit, or mid-sync | P2.3, P6.1, P7.2 | `INT` | `FR-ARCH-05`, `FR-ED-01` | `planned` |
| `EC-07` | Disk-full condition during index write, cache write, or export | P2.3, P6.1 | `INT` | `NFR-REL-01`, `NFR-RES-01` | `planned` |
| `EC-08` | Malformed, truncated, or polyglot files across parsers/decoders | P4.1, P4.2, P6.4 | `FUZZ`, `FIX` | `NFR-SEC-01`, `NFR-REL-01` | `planned` |
| `EC-09` | Malicious archives (zip-slip, zip-bomb, symlink escape, nesting bomb) | P3.2, P4.1 | `SEC`, `FUZZ` | `NFR-SEC-01` | `planned` |
| `EC-10` | Path traversal (`../`, UNC, Windows reserved names, null bytes) | P3.1, P7.2 | `SEC`, `FUZZ` | `NFR-SEC-01` | `planned` |
| `EC-11` | External edits while file open in NEXUS editor | P6.1 | `INT`, `E2E` | `FR-ED-01`, `FR-SRCH-02` | `planned` |
| `EC-12` | Editor crash/power-loss autosave recovery | P6.1, P6.4 | `INT` | `FR-ED-01` | `planned` |
| `EC-13` | Format preservation & round-trip fidelity regressions | P6.4 | `FIX` | `FR-ED-02`, `FR-ED-03` | `planned` |
| `EC-14` | Full offline operation (network disabled) | P2.3–P9.1 | `E2E` | `FR-PRIV-01`, `FR-AI-03` | `planned` |
| `EC-15` | AI hallucinations & unverifiable/fabricated citations | P5.2, P5.3 | `EVAL` | `FR-AI-04`, `FR-AI-05` | `planned` |
| `EC-16` | Direct & indirect prompt injection embedded in indexed files | P5.3, P8.1 | `SEC`, `EVAL` | `FR-AI-07`, `FR-WF-01` | `planned` |
| `EC-17` | Concurrent binary sync conflicts across offline devices | P7.2 | `INT`, `E2E` | `FR-SYNC-03` | `planned` |
| `EC-18` | Key loss, corrupt keystore, and revoked device reconnect attempts | P7.1, P7.2 | `SEC`, `INT` | `FR-SYNC-01` | `planned` |
| `EC-19` | Unavailable, corrupt, or incompatible local AI models | P5.1 | `INT`, `E2E` | `FR-AI-02` | `planned` |
| `EC-20` | Unapproved destructive/cloud action attempted by workflow or prompt | P8.1 | `SEC`, `INT` | `FR-WF-01`, `FR-AI-03` | `planned` |
