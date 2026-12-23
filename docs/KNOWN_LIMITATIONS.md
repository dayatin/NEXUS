# NEXUS — Known Limitations, Native Backend Gaps & Environment Blockers

**Baseline Commit:** `6073bae` · **Last Updated:** 2026-12-22 (`S0-P0.3-04`)  
**Rule:** Honest, current disclosure of every technical, platform, dependency, licensing, signing, and environment limitation.

---

## 1. Critical Product Integration Limitations
1. **Flutter UI is not linked to the Rust engine (`BUG-001`, `BUG-002`, `BUG-004`).** `apps/nexus_app/lib/main.dart:10` uses `const UnlinkedEngineRepository()`. `crates/nexus-api/src/lib.rs` exports only `registered_modules()` and `get_contract_info()`. `flutter_rust_bridge.yaml` points to a missing `crate::api` module and wrong `io_directory`.
2. **`14 / 16` views are static honest cards (`BUG-005`).** Only `Home` and `Settings` (in-memory theme switcher only) render custom views; the remaining 14 render `NexusEmptyState(planned)`.
3. **Search index content loss on sync/rebuild (`BUG-008`).** `sync_outbox_batch` and `rebuild_from_store` index empty `""` body text; `index_storage_root` resets `volume_uuid`/`sync_enabled` on re-index.

## 2. Missing Native & Runtime Backends (`BUG-003`, `DEBT-017`–`020`)

| Domain | Missing Component | Current Behavior | Open Decision / License Constraint |
|---|---|---|---|
| PDF / Office | PDF text/tables, DOCX/ODT/XLSX parsers & editors | `UnavailableBackend` / `ReadOnly` | `OQ-04`; **AGPL MuPDF banned** (`NFR-LIC-01`) |
| OCR | Local scanned-PDF/image OCR | `UnavailableBackend` | `ENV-05` (`tesseract` missing) |
| Archives | Real ZIP/TAR/7z reader/extractor | Metadata guard only (`EC-09`) | SPDX-clean archive crate needed |
| Media | Image/audio/video decoders, EXIF/ID3, thumbnails, STT, exporters | Math/guards only; `UnavailableMediaBackend`/`Exporter` | `ENV-05` (`ffmpeg`); **GPL `libx264`/`libx265` & `libfdk_aac` banned** |
| Embeddings / LLM / Rerank | Local inference runtime & model packs | `UnavailableEmbeddingProvider` / `LlmRunner` / `Reranker` | **`OQ-08` unselected** |
| Cloud AI | HTTP/TLS provider adapters & SQLite-persisted `consent_grants` | Default-OFF `InMemoryConsentGate` only | `DEBT-018` |
| Knowledge Graph | Automatic entity/relation extractor | Manual/projected SQLite graph only | `DEBT-018` |
| Storage & Crypto | SQLite encryption-at-rest, OS keystores (DPAPI/Keychain/Android/libsecret) | Plain bundled SQLite; keys in-memory/API | `DEBT-017`, `DEBT-020` |
| Sync | Self-hosted relay server, HTTP/TLS transport, pull-side resumable loop | `InMemoryRelay` push only | `DEBT-020` |
| Plugins | Sandboxed execution runtime (e.g., WASM) | Ed25519 manifest + `CapabilityBroker` only | `DEBT-020` |
| Filesystem / Jobs | OS volume enumeration, Trash/restore, undo runner, paginated `list_dir`, SQLite job queue, OS thermal/battery probes | Recursive `discover_root`, rename/copy/move, in-memory scheduler | `BUG-007`, `DEBT-020` |
| Text/CSV encodings | UTF-16 / Latin-1 legacy encodings | UTF-8 only (`FullRoundTrip`) | `DEBT-019` |

## 3. Cross-Platform, Packaging & Signing Limitations
- **Windows:** Release builds bundle VC++ CRT DLLs and Inno Setup installer (`6073bae` fixed flattened `data/` dir, local launch verified; **live GitHub Actions re-run still pending**, `DEBT-005`). **Unsigned** — SmartScreen warns `"Unknown publisher"`. Debug CI builds (`-NOT-PORTABLE`) require Visual Studio Debug CRT DLLs and will **not** launch on normal PCs.
- **macOS:** Unsigned `.app` triggers Gatekeeper (requires Developer ID + notarization for normal distribution).
- **iOS:** `--no-codesign` CI archive is **NOT installable on stock iOS devices** without Apple Developer signing/provisioning.
- **Android:** CI release APK uses Flutter's debug keystore (sideloadable for smoke testing only; production keystore required for Play Store). Scoped storage (SAF/MediaStore) limits arbitrary filesystem access.
- **Linux:** Requires GTK 3 runtime; Flatpak runs portal-scoped; `inotify` watch limits apply.
- **Web / PWA:** Browser sandbox (File System Access API / OPFS); no live OS watcher, no heavy video transcode; must be served over HTTP(S), not `file://`. No Rust WASM engine linked yet.

## 4. Host Environment Blockers (`ENV-01`–`ENV-07`, Windows 11 Audit Host)
| ID | Blocker | Impact | Workaround |
|---|---|---|---|
| `ENV-01` | `I:` has `15.79 GB` free; `C:\nexus-bench` is `8.1 GB` (`C:` `53.28 GB` free); `RAM_FREE` `1.85 GB` / `15.85 GB` | Cannot store large fixtures/caches on `I:`; parallel builds pressure RAM | Keep `CARGO_TARGET_DIR=C:\nexus-bench\target` (set persistently, `DEBT-015`) |
| `ENV-02` | Visual Studio C++ Build Tools (`cl.exe`) missing | Blocks local Windows Flutter build & MSVC `cdylib` | Use `windows-latest` CI until installed |
| `ENV-03` | Android `cmdline-tools` / full SDK missing (`adb` & JDK 17 present) | Blocks local Android APK builds | Use `ubuntu-latest` CI until installed |
| `ENV-04` | `gh` CLI missing | Blocks CLI Actions/branch-protection audit | Use GitHub web UI until installed |
| `ENV-05` | `cmake`, `ninja`, `ffmpeg`, `ffprobe`, `tesseract`, `pdftoppm`, `libreoffice` missing | Blocks local native build/media/OCR tests | Provision SPDX-clean packages in Stages 4–6 |
| — | `flutter_rust_bridge_codegen` missing | Blocks Stage 2 `P2.1` binding generation | Install pinned `=2.13.0` |
| — | `iscc` (Inno Setup 6), `docker`, `ollama`, `cargo-fuzz`, `cargo-nextest` missing | Local installer/relay/LLM/fuzzing unavailable | Use CI runners or install per stage |

## 5. Supply-Chain & Governance Limitations
- All `24/24` GitHub Actions `uses:` refs are tag-pinned rather than 40-char SHA-pinned (`SEC-003`).
- `dtolnay/rust-toolchain@stable` floats (`DEBT-013`).
- `release.yml` has no signing secrets, no CI/security gate, and no `concurrency` guard (`DEBT-014`).
- `cargo-llvm-cov` coverage and history-wide secret scanning (`gitleaks`/`trufflehog`) have not been run yet.
- `apps/nexus_app/pubspec.yaml` (`1.0.0+1`) drifts from `Cargo.toml`/`nexus.iss` (`0.1.0`) (`DEBT-001`).


---

## 6. Stage 11 Current Status Delta (`S11-P11.2-01`, 2026-12-22 — Historical Stage 0 Snapshot Above Preserved)

The following items from §§1–5 above were **resolved** during Stages 1–10:
- `nexus-api` expanded across `engine.rs`, `slice2.rs`, and `slice3.rs`; `16/16` Flutter views exhaustively wired (`_buildPlannedView` removed; `42/42` Flutter tests + `build web --release` green in `S9-P9.2-02`).
- `BUG-008`, `BUG-009`, `BUG-010`, `BUG-006`, `DEBT-001`, `DEBT-002`, `DEBT-006`, `DEBT-013`, and `DEBT-018` resolved (SQLite-persisted `consent_grants`, Tantivy snippets/facets/offset/cancel, `WatchHealth`, safe volume discovery & pagination).
- Pure-safe ZIP central-directory previews, stored (method-0) Office XML editing, PCM16 WAV non-destructive export, `DiskRelay` local E2E relay, and `VaultEnvelope` / `OsKeystore` trait added.
- macOS `user-selected.read-write` entitlement, Android `allowBackup="false"`/`fullBackupContent="false"`, and Web `no-referrer`/`theme-color` applied (`S9-P9.1-01/02`).

Items **still honestly open** before GA production release:
- `DEBT-007` (FRB `2.13.0` codegen refresh & MSVC `cdylib` native linking)
- `BUG-003` / `ENV-05` (native PDF, DEFLATE Office, OCR, STT, LLM/embedding, video transcode runtimes)
- `DEBT-017` (SQLite at-rest encryption), `DEBT-020` (WAN TLS/QUIC relay server, WASM plugin sandbox, background daemon)
- `ENV-02`/`ENV-03`/`ENV-04`, `SEC-003`, code signing/notarization/Play keystore, `release.yml` double-archiving (`S11_DISTRIBUTION_AUDIT.md`), nightly `cargo-fuzz`, full ARB localization, OS drag-and-drop plugin, and manual screen-reader testing.

---

## 7. Stages 11–16 Transformation Status Delta (2026-12-23 — Historical Snapshots Above Preserved)

Resolved in Stages 11–16 (`69 / 69` tracked subphases validated in `docs/TRANSFORMATION_STATUS.md`):
- `DEBT-007` refreshed and kept green through **98** FRB `2.13.0` `pub fn` exports; Windows MSVC release `nexus_frb_glue.dll` rebuilt (`11,633,152` B, SHA-256 `5CA841DBF0776048DF6CE79783A08DE79A723CB62E8459F87F60F3C529E1FFC7`).
- Android declutter (mobile-gated `Ollama`/`MCP`/`Tesseract`), zero-dep pure-Rust EXIF parser + SQLite v3 `media_metadata` (`5.00 ms` / 2,000 rows), offline ML Kit OCR/image labeling (`default-OFF`), zero-GPL Android 4-keyframe video storyboards, approval-gated **Free Up Space** cleanup, zero-move Argon2id PIN/biometric folder locking (SQLite v4, `21` tables), and `refresh_root_availability_json` reconnect UX.
- Static/mock/unsafe audit clean (`0` `TODO`/`FIXME`/`todo!()`/`unimplemented!()`/core `unsafe {}`/mock data), `cargo deny check` green, `182/182` Rust + `147/147` Flutter tests passed.

Still honestly open / requiring external hardware or CI runners:
- **Android APK compilation & real-device testing** for ML Kit OCR/image labeling (`13.1.1`), `MediaMetadataRetriever` 4-frame storyboards (`14.1.1`), and `BiometricPrompt` (`15.2.1`) — must be verified via GitHub Actions `Platform Build Matrix` and physical Android hardware.
- **Desktop video multi-frame grabbers** (`14.1.1`) return `available: false` honestly until license-clean OS adapters are added.
- **Real WhatsApp / USB OTG plug-unplug validation** (`13.2.1`, `16.1.1`) requires real user devices/drives.
- **Blur analysis** (`15.1.1`) operates on decoded pixel buffers only; compressed image blur scoring is not fabricated when no pixel decoder is invoked.
- **GitHub Actions CLI status**: `gh.exe` is installed at `C:\Program Files\GitHub CLI\gh.exe` but not authenticated locally.
- **Production GA items**: SQLite at-rest encryption (`DEBT-017`), WAN TLS/QUIC sync relay server, WASM plugin sandbox, code signing/notarization/Play keystore, nightly `cargo-fuzz`, and full ARB localization.
