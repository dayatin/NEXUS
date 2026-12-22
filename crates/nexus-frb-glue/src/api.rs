//! Panic-contained `flutter_rust_bridge` 2.13.0 entry points wrapping `nexus-api::EngineSession`.
//!
//! All payloads cross the bridge using the canonical `serde` JSON contracts tested in
//! `apps/nexus_app/test/contracts_test.dart`, keeping generated bindings compact and
//! identical across Windows, Linux, macOS, Android, iOS, and Web/WASM.

use nexus_api::{
    BrowseRequest, CollectionDto, EngineSession, PageRequest, SearchRequestDto, get_contract_info,
    registered_modules,
};
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

static ENGINE: OnceLock<Mutex<Option<EngineSession>>> = OnceLock::new();

fn engine_slot() -> &'static Mutex<Option<EngineSession>> {
    ENGINE.get_or_init(|| Mutex::new(None))
}

fn err_json(err: NexusError) -> String {
    serde_json::to_string(&err).unwrap_or_else(|_| {
        r#"{"code":"internal","message":"serialization error","retryable":false,"request_id":null}"#
            .to_owned()
    })
}

fn panic_err() -> String {
    err_json(NexusError::new(
        NexusErrorCode::Internal,
        "contained panic inside nexus-frb-glue",
        false,
    ))
}

fn not_open_err() -> String {
    err_json(NexusError::new(
        NexusErrorCode::InvalidArgument,
        "engine session is not open; call open_engine first",
        false,
    ))
}

fn to_json_res<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::Internal,
            format!("serialization error: {e}"),
            false,
        ))
    })
}

fn with_engine<R>(f: impl FnOnce(&mut EngineSession) -> Result<R, String>) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut guard = engine_slot().lock().map_err(|_| {
            err_json(NexusError::new(
                NexusErrorCode::Internal,
                "engine mutex poisoned",
                false,
            ))
        })?;
        let engine = guard.as_mut().ok_or_else(not_open_err)?;
        f(engine)
    }))
    .unwrap_or_else(|_| Err(panic_err()))
}

/// Panic-contained JSON handshake exposing [`nexus_api::get_contract_info`].
pub fn get_contract_info_json() -> String {
    catch_unwind(AssertUnwindSafe(|| {
        serde_json::to_string(&get_contract_info()).unwrap_or_else(|_| "{}".to_owned())
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}

/// Panic-contained JSON listing of all 20 registered DAG modules and layers.
pub fn list_modules_json() -> String {
    catch_unwind(AssertUnwindSafe(|| {
        let items: Vec<serde_json::Value> = registered_modules()
            .into_iter()
            .map(|m| serde_json::json!({ "name": m.name, "layer": m.layer }))
            .collect();
        serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_owned())
    }))
    .unwrap_or_else(|_| "[]".to_owned())
}

/// Open a persistent SQLite WAL engine session (and optional Tantivy search directory).
pub fn open_engine(db_path: String, search_dir: Option<String>) -> Result<String, String> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut session = EngineSession::open(Path::new(&db_path)).map_err(err_json)?;
        if let Some(dir) = search_dir {
            session.open_search_dir(Path::new(&dir)).map_err(err_json)?;
        }
        let info = to_json_res(&session.contract_info())?;
        let mut guard = engine_slot().lock().map_err(|_| {
            err_json(NexusError::new(
                NexusErrorCode::Internal,
                "engine mutex poisoned",
                false,
            ))
        })?;
        *guard = Some(session);
        Ok(info)
    }))
    .unwrap_or_else(|_| Err(panic_err()))
}

/// Close and release the active engine session cleanly.
pub fn close_engine() -> Result<(), String> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut guard = engine_slot().lock().map_err(|_| {
            err_json(NexusError::new(
                NexusErrorCode::Internal,
                "engine mutex poisoned",
                false,
            ))
        })?;
        *guard = None;
        Ok(())
    }))
    .unwrap_or_else(|_| Err(panic_err()))
}

/// Run SQLite `PRAGMA integrity_check;`.
pub fn integrity_check() -> Result<bool, String> {
    with_engine(|e| e.integrity_check().map_err(err_json))
}

/// List registered storage roots as JSON (`Vec<RootDto>`).
pub fn list_roots_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_roots().map_err(err_json)?))
}

/// Register a local directory as a storage root without modifying user originals.
pub fn add_root_json(root_id: String, label: String, path: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.add_root(&root_id, &label, Path::new(&path))
                .map_err(err_json)?,
        )
    })
}

/// Remove a storage root record (never deletes files on disk).
pub fn remove_root(root_id: String) -> Result<bool, String> {
    with_engine(|e| e.remove_root(&root_id).map_err(err_json))
}

/// Incrementally index a registered storage root, flush `search_outbox` to Tantivy,
/// and ingest factual file metadata into the SQLite Knowledge Graph (bounded).
pub fn index_root_json(
    root_id: String,
    compute_hashes: bool,
    op_id: Option<String>,
) -> Result<String, String> {
    with_engine(|e| {
        let summary = e
            .index_root(&root_id, compute_hashes, op_id.as_deref())
            .map_err(err_json)?;
        // Immediately drain the SQLite outbox into Tantivy so Search and library views
        // (Documents/Images/Videos/Audio) reflect newly indexed files right away.
        for _ in 0..200 {
            let sync = e.sync_search_outbox(500).map_err(err_json)?;
            if sync.processed == 0 {
                break;
            }
        }
        // Auto-ingest factual folder/format/tag metadata into the Knowledge Graph (bounded at 500).
        if let Ok(files) = e.browse_files(&BrowseRequest {
            root_id: Some(root_id.clone()),
            ext: None,
            tag: None,
            name_contains: None,
            min_size_bytes: None,
            sort: Default::default(),
            page: PageRequest {
                limit: 500,
                offset: 0,
            },
        }) {
            for f in files {
                let _ = e.kg_ingest_file(f.id.0);
            }
        }
        to_json_res(&summary)
    })
}

/// List immediate entries of a root-relative directory (safe & paginated).
pub fn list_directory_json(
    root_id: String,
    rel_dir: String,
    limit: u32,
    offset: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.list_directory(
                &root_id,
                &rel_dir,
                PageRequest {
                    limit: limit as usize,
                    offset: offset as usize,
                },
            )
            .map_err(err_json)?,
        )
    })
}

/// Browse indexed files matching a JSON `BrowseRequest`.
pub fn browse_files_json(req_json: String) -> Result<String, String> {
    let req: BrowseRequest = serde_json::from_str(&req_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid BrowseRequest JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| to_json_res(&e.browse_files(&req).map_err(err_json)?))
}

/// Drain pending `search_outbox` entries into Tantivy.
pub fn sync_search_outbox_json(batch_limit: u32) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.sync_search_outbox(batch_limit as usize)
                .map_err(err_json)?,
        )
    })
}

/// Search indexed files using a JSON `SearchRequestDto`.
pub fn search_files_json(req_json: String) -> Result<String, String> {
    let req: SearchRequestDto = serde_json::from_str(&req_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid SearchRequestDto JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| to_json_res(&e.search_files(&req).map_err(err_json)?))
}

/// Exact untokenized lookup by root-relative path.
pub fn exact_path_lookup(rel_path: String) -> Result<Option<u64>, String> {
    with_engine(|e| e.exact_path_lookup(&rel_path).map_err(err_json))
}

/// Extract bounded UTF-8 text preview (honestly returns `ModelUnavailable` for binary formats).
pub fn extract_text_preview_json(file_id: u64, max_bytes: u64) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.extract_text_preview(file_id, max_bytes)
                .map_err(err_json)?,
        )
    })
}

/// Unified safe file preview JSON (`FilePreviewDto`: text/PDF/Office/image/AV/ZIP).
pub fn preview_file_json(file_id: u64, max_bytes: u64) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.preview_file(file_id, max_bytes).map_err(err_json)?))
}

/// Resolve root-contained canonical path of an indexed file for read-only native image preview.
pub fn resolve_file_path(file_id: u64) -> Result<String, String> {
    with_engine(|e| e.resolve_file_abs_path(file_id).map_err(err_json))
}

/// Return exact SHA-256 duplicate groups JSON.
pub fn find_duplicates_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.find_duplicates().map_err(err_json)?))
}

/// Return read-only Storage Intelligence summary JSON.
pub fn storage_summary_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.storage_summary().map_err(err_json)?))
}

/// Return read-only, approval-gated cleanup recommendations JSON.
pub fn cleanup_recommendations_json(
    min_large_bytes: u64,
    stale_before_ms: i64,
    limit: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.cleanup_recommendations(min_large_bytes, stale_before_ms, limit as usize)
                .map_err(err_json)?,
        )
    })
}

/// Return honest editor format support tiers JSON.
pub fn supported_edit_formats_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.supported_edit_formats()))
}

/// Open a UTF-8 edit session for an indexed `txt`/`md`/`csv`/`tsv` file.
pub fn open_edit_session_json(session_id: String, file_id: u64) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.open_edit_session(&session_id, file_id)
                .map_err(err_json)?,
        )
    })
}

/// Apply new UTF-8 buffer text to an active edit session.
pub fn apply_edit_text_json(session_id: String, new_text: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.apply_edit_text(&session_id, &new_text)
                .map_err(err_json)?,
        )
    })
}

/// Undo the last edit in an active session.
pub fn undo_edit_json(session_id: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.undo_edit(&session_id).map_err(err_json)?))
}

/// Redo an undone edit in an active session.
pub fn redo_edit_json(session_id: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.redo_edit(&session_id).map_err(err_json)?))
}

/// Save an active edit session atomically (enforces `EC-11` conflict checks).
pub fn save_edit_session_json(session_id: String, root_id: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.save_edit_session(&session_id, &root_id)
                .map_err(err_json)?,
        )
    })
}

/// Return honest sync status JSON.
pub fn sync_status_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.sync_status()))
}

/// Signal cooperative cancellation for an operation ID.
pub fn cancel_op(op_id: String) -> Result<bool, String> {
    with_engine(|e| Ok(e.cancel_op(&op_id)))
}

/// Return recent append-only audit log entries JSON.
pub fn list_audit_log_json(limit: u32) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_audit_log(limit as usize).map_err(err_json)?))
}

/// Return scheduler diagnostics JSON.
pub fn diagnostics_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.diagnostics()))
}

/// Safely rename a file inside `root_id` (no overwrite) and return `FileOpDto` JSON.
pub fn rename_file_json(
    root_id: String,
    from_rel: String,
    to_rel: String,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.rename_file(&root_id, &from_rel, &to_rel)
                .map_err(err_json)?,
        )
    })
}

/// Safely copy a file inside `root_id` (no overwrite) and return `FileOpDto` JSON.
pub fn copy_file_json(root_id: String, from_rel: String, to_rel: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.copy_file(&root_id, &from_rel, &to_rel)
                .map_err(err_json)?,
        )
    })
}

/// Safely move a file inside `root_id` (no overwrite) and return `FileOpDto` JSON.
pub fn move_file_json(root_id: String, from_rel: String, to_rel: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.move_file(&root_id, &from_rel, &to_rel)
                .map_err(err_json)?,
        )
    })
}

/// Execute paginated, faceted, snippet-hydrated search returning `SearchPageDto` JSON.
pub fn search_files_page_json(req_json: String) -> Result<String, String> {
    let req: SearchRequestDto = serde_json::from_str(&req_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid SearchRequestDto JSON: {e}"),
            false,
        ))
    })?;
    let cancel = CancelToken::new();
    with_engine(|e| to_json_res(&e.search_files_page(&req, &cancel).map_err(err_json)?))
}

/// Honestly refuse RAG queries until a real local LLM or consented cloud adapter is linked.
pub fn ask_rag_honest(question: String) -> Result<String, String> {
    with_engine(|e| e.ask_rag_honest(&question).map_err(err_json))
}

/// Query related indexed files from the SQLite knowledge graph as JSON.
pub fn kg_related_files_json(
    file_id: u64,
    min_confidence: f64,
    limit: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.kg_related_files(file_id, min_confidence, limit as usize)
                .map_err(err_json)?,
        )
    })
}

/// Return explainable cross-document recommendations as JSON.
pub fn recommend_related_files_json(
    file_id: u64,
    min_kg_confidence: f64,
    limit: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.recommend_related_files(file_id, min_kg_confidence, limit as usize)
                .map_err(err_json)?,
        )
    })
}

/// Generate a read-only, approval-gated tag organization plan as JSON (`dry_run = true`).
pub fn plan_tag_organization_json(file_id: u64) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.plan_tag_organization(file_id).map_err(err_json)?))
}

/// Explicitly approve a suggested tag (`source = "ai_suggested"`) and audit-log it.
pub fn approve_tag_suggestion(file_id: u64, tag: String, confidence: f64) -> Result<(), String> {
    with_engine(|e| {
        e.approve_tag_suggestion(file_id, &tag, confidence)
            .map_err(err_json)
    })
}

/// Explicitly reject a suggested tag (zero tag writes; audit-logged).
pub fn reject_tag_suggestion(
    file_id: u64,
    tag: String,
    reason: Option<String>,
) -> Result<(), String> {
    with_engine(|e| {
        e.reject_tag_suggestion(file_id, &tag, reason.as_deref())
            .map_err(err_json)
    })
}

/// Save an active edit session as a non-clobbering sibling conflict copy (`EC-11`).
pub fn save_edit_conflict_copy(
    session_id: String,
    root_id: String,
    stamp: String,
) -> Result<String, String> {
    with_engine(|e| {
        e.save_edit_session_as_conflict_copy(&session_id, &root_id, &stamp)
            .map_err(err_json)
    })
}

/// Close an active in-memory edit session without modifying files on disk.
pub fn close_edit_session(session_id: String) -> Result<bool, String> {
    with_engine(|e| Ok(e.close_edit_session(&session_id)))
}

/// Return detailed honest format-fidelity report JSON.
pub fn format_fidelity_report_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.format_fidelity_report()))
}

/// List checksum-verified `NXRS` crash-recovery drafts as JSON.
pub fn list_recovery_drafts_json(recovery_dir: String) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.list_recovery_drafts(Path::new(&recovery_dir))
                .map_err(err_json)?,
        )
    })
}

/// Restore an `NXRS` crash-recovery draft into active edit sessions as JSON.
pub fn recover_edit_session_json(
    root_id: String,
    recovery_dir: String,
    session_id: String,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.recover_edit_session(&root_id, Path::new(&recovery_dir), &session_id)
                .map_err(err_json)?,
        )
    })
}

/// Remove an `NXRS` crash-recovery draft without touching user originals.
pub fn discard_recovery_draft(recovery_dir: String, session_id: String) -> Result<bool, String> {
    with_engine(|e| {
        e.discard_recovery_draft(Path::new(&recovery_dir), &session_id)
            .map_err(err_json)
    })
}

/// List all stored manual and smart collections as JSON.
pub fn list_collections_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_collections().map_err(err_json)?))
}

/// Create a manual or deterministic rule-based smart collection from JSON.
pub fn create_collection_json(collection_json: String) -> Result<(), String> {
    let dto: CollectionDto = serde_json::from_str(&collection_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid CollectionDto JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| e.create_collection(&dto).map_err(err_json))
}

/// Delete a collection definition by ID without touching user files.
pub fn delete_collection(id: String) -> Result<bool, String> {
    with_engine(|e| e.delete_collection(&id).map_err(err_json))
}

/// List tags attached to an indexed file as JSON.
pub fn list_tags_for_file_json(file_id: u64) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_tags_for_file(file_id).map_err(err_json)?))
}

/// Attach a manual tag to an indexed file.
pub fn attach_tag(file_id: u64, tag_name: String) -> Result<(), String> {
    with_engine(|e| e.attach_tag(file_id, &tag_name).map_err(err_json))
}

/// Detach a tag from an indexed file.
pub fn detach_tag(file_id: u64, tag_name: String) -> Result<bool, String> {
    with_engine(|e| e.detach_tag(file_id, &tag_name).map_err(err_json))
}

/// List strictly allowlisted workflow actions as JSON.
pub fn list_allowlisted_workflow_actions_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_allowlisted_workflow_actions()))
}

/// Preview a tag workflow rule in `dry_run = true` mode with `EC-16` untrusted guard as JSON.
pub fn preview_workflow_tag_rule_json(
    rule_id: String,
    name: String,
    file_id: u64,
    ext_filter: Option<String>,
    tag: String,
    source_is_untrusted_content: bool,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.preview_workflow_tag_rule(
                &rule_id,
                &name,
                file_id,
                ext_filter.as_deref(),
                &tag,
                source_is_untrusted_content,
            )
            .map_err(err_json)?,
        )
    })
}

/// Return honest runtime security and privacy posture snapshot as JSON.
pub fn security_posture_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.security_posture().map_err(err_json)?))
}

/// List persisted cloud consent grants as JSON.
pub fn list_consent_grants_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_consent_grants().map_err(err_json)?))
}

/// Revoke persisted cloud consent grants for `(provider, scope)`.
pub fn revoke_consent(provider: String, scope: String) -> Result<u32, String> {
    with_engine(|e| {
        e.revoke_consent(&provider, &scope)
            .map(|n| n as u32)
            .map_err(err_json)
    })
}
