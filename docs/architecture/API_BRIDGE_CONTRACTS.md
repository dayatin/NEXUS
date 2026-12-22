# NEXUS — Typed Flutter–Rust API & Bridge Contracts

**Document ID**: `NEXUS-API-001`  
**Status**: `validated` (Stage 0 → P0.3/S1 approved)  
**Traces To**: `FR-ARCH-02`, `FR-UI-03/04`, [ADR-002](../adr/ADR-002-flutter-rust-bridge-contract.md)

## 1. Contract Governance Rules
1. **Facade Only**: Flutter calls ONLY the `nexus_api` module via `flutter_rust_bridge` stable `2.x` generated bindings (wrapped in Dart repository interfaces).
2. **ABI & Schema Versioning**: Every session starts with `get_contract_info() -> ContractInfo { api_version: u32, min_ui_version: u32, engine_version: String, capabilities: Vec<PlatformCap> }`. UI disables unsupported capabilities honestly rather than mocking them.
3. **No Uncaught Panics**: Rust catches boundary panics and converts them to `NexusError` (`code`, `message`, `retryable`, `detail_code`, `request_id`).
4. **Bounded Pagination & Streaming**: List calls require `PageRequest { limit: u32 (max 500), cursor: Option<String> }` → `PageResponse<T>`. Long-running operations return `JobHandle { job_id: String }` and emit progress via typed streams; **zero UI-blocking calls**.
5. **Explicit Cancellation**: Search, indexing, OCR, AI, export, and sync operations accept `CancelToken` (mapped to `AtomicBool`/cancellation token in Rust).
6. **Binary Payloads**: Thumbnails, waveform peaks, and preview frames transfer as typed `Uint8List` / bounded byte slices (never base64-encoded inside JSON!).
7. **Consent & Untrusted Data Tags**: Cloud AI calls require a valid `ConsentGrantId` minted only by explicit user action (`FR-AI-03`). Retrieved text chunks carry `untrusted: true` provenance flags.

## 2. Unified Error Taxonomy (`NexusErrorCode`)
| Code | Meaning | Retryable | UI Handling |
|---|---|---|---|
| `InvalidArgument` | Bad input / malformed path / limit exceeded | No | Inline validation message |
| `PermissionDenied` | OS denied / revoked / missing consent grant | Conditional | Prompt OS permission or consent flow |
| `NotFound` | File/root/model/job missing or drive disconnected | Conditional | Show missing-drive/file state + reconcile action |
| `Conflict` | External edit, sync conflict, or name collision | User decision | Present diff / conflict-copy dialog |
| `Cancelled` | User or policy cancelled operation | No | Silent dismiss or "Cancelled" toast |
| `DiskFull` / `ResourceLimit` | Storage cap, RAM, thermal, or battery throttle | Conditional | Pause/throttle banner + storage settings link |
| `CorruptData` | Malformed file, archive bomb, or DB mismatch | No | Quarantine/skip file; offer DB/index rebuild |
| `ModelUnavailable` | Local AI model not installed or incompatible | Conditional | Guide user to model registry (`EC-19`) |
| `NetworkUnavailable` | Offline during opt-in cloud/sync request | Yes | Queue offline; core continues unaffected |
| `Internal` | Unexpected engine failure / contained panic | No | Error dialog + diagnostics export |

## 3. Core Service Surface (`nexus_api`)

| Service Group | Representative Typed Calls | Streaming / Async | Linked Requirements |
|---|---|---|---|
| **System & Diagnostics** | `get_contract_info`, `get_resource_snapshot`, `set_resource_budget`, `export_diagnostics`, `run_integrity_check` | `watch_resource_snapshot()` | `NFR-RES-01`, `FR-OPS-01` |
| **Roots & File Ops** | `list_roots`, `add_root`, `remove_root`, `list_directory(page)`, `stat_file`, `rename/copy/move/trash/restore`, `find_duplicates`, `manage_tags`, `eval_smart_collection` | `watch_fs_events()`, `watch_jobs()` | `FR-FM-01..06`, `FR-UI-03` |
| **Search & Hybrid** | `search_files(query, filters, mode: Exact\|Fts\|Semantic\|Hybrid, page)`, `rebuild_search_index`, `get_search_stats` | `stream_progressive_search()` | `FR-SRCH-01/02`, `FR-CI-06` |
| **Previews & Intelligence** | `get_thumbnail(file_id, size) -> Vec<u8>`, `get_metadata`, `extract_document_structure`, `get_audio_waveform`, `get_video_scenes`, `get_transcript` | `enqueue_intelligence_job()` | `FR-FM-04`, `FR-CI-01..05` |
| **AI & Knowledge** | `list_models`, `install/remove_model`, `set_cloud_consent`, `ask_rag(query, scope, cancel)`, `get_knowledge_subgraph(node_id, depth)`, `classify_suggestions` | `stream_rag_tokens()` + `citations[]` | `FR-AI-01..07` |
| **Editors** | `open_edit_session(file_id)`, `apply_edit_command`, `undo/redo`, `autosave_session`, `save_session(expected_hash)`, `export_file`, `list_recovery_drafts` | `watch_external_changes()` | `FR-ED-01..03` |
| **Security & Sync** | `get_device_identity`, `rotate_keys`, `revoke_device`, `configure_sync_server`, `set_selective_sync`, `list_conflicts`, `resolve_conflict`, `get_privacy_audit_log`, `purge_nexus_data` | `watch_sync_progress()` | `FR-SYNC-01..03`, `FR-PRIV-01` |
| **Storage & Workflows** | `get_storage_breakdown`, `list_cleanup_recommendations`, `apply_cleanup(approved_ids)`, `save_workflow`, `dry_run_workflow`, `approve_workflow_run`, `list_plugins` | `watch_workflow_runs()` | `FR-STOR-01/02`, `FR-WF-01/02`, `FR-PLG-01` |

## 4. Key Shared DTO Contracts
- **`FileRef`**: `{ id: FileId, root_id: RootId, rel_path: String, display_name: String, ext: String, mime: String, size_bytes: u64, mtime_ms: i64, content_hash: Option<[u8; 32]>, availability: Online|OfflineDrive|Missing, tags: Vec<String> }`
- **`Citation`**: `{ file_id: FileId, display_name: String, locator: Page(u32)|LineRange(u32,u32)|TimestampMs(u64,u64)|Region(f32,f32,f32,f32), excerpt: String, span_hash: [u8; 16], confidence: f32 }`
- **`JobStatus`**: `{ job_id: String, kind: String, state: Queued|Running|Paused|Completed|Failed|Cancelled, progress: f32, processed: u64, total: Option<u64>, throttle_reason: Option<String>, error: Option<NexusError> }`

## 5. P1.1 Bridge Contract Test Checklist
Every new `nexus_api` endpoint introduced in Stage 1+ must ship with:
1. Round-trip serialization test including Unicode/NFC/NFD/CJK/RTL/emoji (`EC-01`).
2. Error-mapping test verifying Rust `NexusError` codes surface accurately in Dart.
3. Cancellation test ensuring in-flight jobs stop cleanly and release resources.
4. Memory/leak check for binary buffer endpoints (thumbnails/waveforms).
5. Capability-gating test for unsupported Web/mobile features (returns `Unsupported`/honest UI state, never fake success).
