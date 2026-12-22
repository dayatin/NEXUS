# NEXUS — Stage 2 Bridge Architecture, Symbol Export & `nexus-api` Surface Plan

**Document ID:** `NEXUS-S2-PLAN-001`  
**Subphase:** `S2-P2.1-01` (`IMPLEMENTED` — design gate awaiting approval before `S2-P2.1-02`)  
**Traces To:** `FR-ARCH-02`, `BUG-001`, `BUG-002`, `BUG-004`, `BUG-006`, `DEBT-007`, [ADR-002](../adr/ADR-002-flutter-rust-bridge-contract.md), [API_BRIDGE_CONTRACTS.md](API_BRIDGE_CONTRACTS.md)

---

## 1. Architecture Validation & `flutter_rust_bridge.yaml` Fixes (`BUG-004`)

### Target Boundary
```text
Flutter Widgets  ──▶  NexusEngineRepository (Dart interface)
                            │
                            ▼
                lib/core/bridge/frb_generated/  (FRB 2.13.0 Dart client)
                            │  (C-ABI / WASM boundary)
                            ▼
            crates/nexus-frb-glue/src/api.rs   (isolated leaf shim, catch_unwind)
                            │
                            ▼
            crates/nexus-api/src/{engine,services}.rs  (Layer 5 pure-Rust facade)
                            │
                            ▼
                 20 core crates (unsafe_code = "forbid")
```

### Required Config Fixes (Executed in `S2-P2.1-02`, NOT yet edited)
1. Create `crates/nexus-frb-glue/src/api.rs` and expose `pub mod api;` in `crates/nexus-frb-glue/src/lib.rs`.
2. Add `flutter_rust_bridge = "=2.13.0"` to `crates/nexus-frb-glue/Cargo.toml` and `flutter_rust_bridge: 2.13.0` to `apps/nexus_app/pubspec.yaml` (strictly pinned stable `2.x`, **never** `2.14.0-beta.2`).
3. Fix `apps/nexus_app/flutter_rust_bridge.yaml` `io_directory` (stop pointing to nonexistent `../../crates/nexus-frb-glue/target/release/`; load bundled library next to executable on desktop/mobile and respect `CARGO_TARGET_DIR` during dev).
4. Add `contentHash` field to Dart `FileRef` (`BUG-006`) to eliminate lossy `'content_hash': null` round-tripping.

## 2. Solving the MinGW PE 65,535-Symbol `cdylib` Limit (`DEBT-007`)

Earlier test (`BRIDGE_SETUP_NOTES.md`) hit `ld.lld: error: too many exported symbols (got 76399, max 65535)` on debug MinGW `cdylib`.

| Strategy | Platform / Profile | How It Works | Verdict |
|---|---|---|---|
| **A — Explicit `.def` / version script** | Windows `gnullvm`, Linux `.so` | Pass linker flag restricting exports strictly to FRB C-ABI symbols (`frbgen_*`, `wire_*`, `store_dart_post_cobject`, `nexus_frb_*`) — cuts `76,399` → `< 200` exports | **Primary local dev fix** |
| **B — MSVC `cdylib` target** | Windows CI (`windows-latest`) & MSVC local | `x86_64-pc-windows-msvc` exports only `#[no_mangle]`/`pub extern "C"` symbols | **Primary release fix** |
| **C — `rlib` for unit tests** | All `cargo test` runs | Keep `crate-type = ["rlib", "cdylib"]` gated behind a `frb` Cargo feature so normal workspace tests never require FRB runtime | **Keep for fast dev/tests** |

## 3. Phased `nexus-api` Service Surface Plan (`BUG-002` — Pure Rust, Zero Mock Data)

Central stateful handle: **`EngineSession`** inside `crates/nexus-api/` holding `NexusStore` (SQLite WAL), `Option<NexusSearchIndex>` (Tantivy), `JobScheduler`, active `RootWatcher` map, `CancelToken` map, and `data_dir` path.

> **Important Unblocker:** All 3 service slices below are **100% pure Rust** and can be implemented and integration-tested **immediately** on this host without waiting for `ENV-02` (MSVC), `ENV-03` (Android SDK), or `flutter_rust_bridge_codegen`!

### Slice `S2-P2.2-01` — System, Roots, Filesystem, Indexer, Jobs & Safe Ops
- `open_engine(data_dir)` / `close_engine()` / `get_contract_info()` / `run_integrity_check()` / `get_resource_snapshot()`
- `list_roots()` / `add_root(label, path)` / `remove_root(root_id)` / `index_root(root_id, options, cancel_id)`
- `list_directory(root_id, rel_path, page)` *(requires `BUG-007` helper or bounded direct `std::fs::read_dir`)* / `stat_file(file_id)`
- `rename_file(file_id, new_name)` / `copy_file(file_id, dest_rel)` / `move_file(file_id, dest_rel)`
- `list_jobs()` / `cancel_op(cancel_id)` / `list_audit_log(page)`
- **Honest errors:** `list_volumes` / `safe_trash` return explicit `NexusError(InvalidArgument/NotFound, "not yet implemented — Stage 3")` or stay excluded from capabilities until `S3-P3.1`/`S3-P3.3`.

### Slice `S2-P2.2-02` — Search, Collections, Tags, Duplicates, Documents & Media
- `search_files(query)` / `exact_path_lookup(rel_path)` / `rebuild_search_index()` / `get_search_stats()`
- `list_collections()` / `create_collection(name, rules)` / `list_tags()` / `tag_file(file_id, tag)` / `untag_file(file_id, tag)` / `find_duplicates()`
- `extract_text_preview(file_id, max_bytes)` *(real UTF-8 TXT/MD/CSV/TSV only)*
- Binary PDF/Office/OCR/image/audio/video/STT return honest `ModelUnavailable` / `Unsupported` until Stage 4 backends land (`BUG-003`).

### Slice `S2-P2.2-03` — AI, Semantic, Knowledge, Editors, Workflows, Plugins, Sync, Storage & Settings
- `list_models()` / `classify_file(file_id)` / `ask_rag(query, scope)` *(honestly returns `ModelUnavailable` when no LLM is registered — zero fake answers!)*
- `kg_neighbors(entity_key)` / `kg_related_files(file_id)` / `recommend_related(file_id)`
- `open_edit_session(file_id)` / `apply_edit(session_id, text)` / `undo_edit` / `redo_edit` / `save_edit_session` / `list_recovery_drafts` / `resolve_conflict` *(UTF-8 `txt`/`md`/`csv`/`tsv` `FullRoundTrip` only)*
- `get_storage_summary()` / `list_large_files()` / `list_cleanup_recommendations()` *(dry-run read-only)*
- `dry_run_workflow(rule)` / `list_plugins()` / `sync_status()` *(honestly reports `unconfigured / InMemoryRelay not active`)*
- `get_settings()` / `update_settings()` / `list_consent_grants()` / `set_consent_grant()` *(default OFF)*

## 4. Toolchain Prerequisite Check for `S2-P2.1-02`
- **Available now:** `rustc/cargo 1.99.1`, `llvm-mingw` (`gcc`/`clang`/`llvm-objdump`), `flutter 3.38.4`.
- **Missing locally:** `flutter_rust_bridge_codegen =2.13.0` (`cargo install` — requires user approval + ~30–60s network/compile), `ENV-02` (VS C++ Build Tools for local Windows desktop Flutter runner), `ENV-03` (Android `cmdline-tools`).
- **Practical split:** `S2-P2.1-02` can **either** install `flutter_rust_bridge_codegen =2.13.0` + generate bindings + verify MinGW `.def` `cdylib` build **now**, **OR** build & test the full pure-Rust `nexus-api` `EngineSession` + `S2-P2.2-01`..`03` first while keeping `S2-P2.1-02` ready for MSVC/`codegen`. Default recommendation: follow roadmap order (`S2-P2.1-02` next) once approved!
