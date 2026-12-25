//! Panic-contained `flutter_rust_bridge` 2.13.0 entry points wrapping `nexus-api::EngineSession`.
//!
//! All payloads cross the bridge using the canonical `serde` JSON contracts tested in
//! `apps/nexus_app/test/contracts_test.dart`, keeping generated bindings compact and
//! identical across Windows, Linux, macOS, Android, iOS, and Web/WASM.

use nexus_api::{
    BrowseRequest, CollectionDto, EngineSession, PageRequest, ScopedSearchQuery, SearchRequestDto,
    get_contract_info, registered_modules,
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

/// List detected local and removable storage volumes as JSON (`Vec<VolumeDto>`).
pub fn list_volumes_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_volumes()))
}

/// List registered storage roots as JSON (`Vec<RootDto>`).
pub fn list_roots_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_roots().map_err(err_json)?))
}

/// Re-probe every registered storage root on disk and update `online`/`offline_drive`/`missing` availability (`Subphase 16.1.1`).
pub fn refresh_root_availability_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.refresh_root_availability().map_err(err_json)?))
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

/// Multi-root, modality, size, and modified-date scoped search (`Subphase 2.1.1`).
pub fn scoped_search_json(query_json: String) -> Result<String, String> {
    let req: ScopedSearchQuery = serde_json::from_str(&query_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid ScopedSearchQuery JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| {
        to_json_res(
            &e.scoped_search_multimodal(&req, &CancelToken::new())
                .map_err(err_json)?,
        )
    })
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

/// Look up or plan a cached local thumbnail for an indexed file (`Subphase 3.1.1`).
pub fn get_or_generate_thumbnail_json(file_id: u64, max_px: u32) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.get_or_generate_thumbnail(file_id, max_px)
                .map_err(err_json)?,
        )
    })
}

/// Group indexed media chronologically by `YYYY-MM` with image dimensions (`Subphase 3.2.1`).
pub fn list_media_timeline_json(
    root_ids_json: String,
    media_type: String,
) -> Result<String, String> {
    let root_ids: Vec<String> = serde_json::from_str(&root_ids_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid root_ids JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| {
        to_json_res(
            &e.list_media_timeline(&root_ids, &media_type)
                .map_err(err_json)?,
        )
    })
}

/// Inspect audio/video header, PCM16 WAV waveform peaks, and scene boundaries (`Subphase 3.2.2`).
pub fn get_media_intelligence_json(file_id: u64) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.get_media_intelligence(file_id).map_err(err_json)?))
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

/// Zero-move toggle for the canonical `favourite` SQLite tag (`Subphase 8.1.1`).
pub fn set_favourite(file_id: u64, favourite: bool) -> Result<bool, String> {
    with_engine(|e| e.set_favourite(file_id, favourite).map_err(err_json))
}

/// List active files tagged `favourite` as JSON (`Subphase 8.1.1`).
pub fn list_favourites_json(
    root_ids_json: String,
    limit: u32,
    offset: u32,
) -> Result<String, String> {
    let root_ids: Vec<String> = if root_ids_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(&root_ids_json).map_err(|e| {
            err_json(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("invalid root_ids JSON: {e}"),
                false,
            ))
        })?
    };
    with_engine(|e| {
        to_json_res(
            &e.list_favourites(&root_ids, limit as usize, offset as usize)
                .map_err(err_json)?,
        )
    })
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

/// Return unified exact (SHA-256) and visual (`dHash`) duplicate clusters as JSON (`Subphase 4.1.1`).
pub fn list_duplicate_clusters_json(
    include_visual: bool,
    hamming_threshold: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.list_duplicate_clusters(include_visual, hamming_threshold)
                .map_err(err_json)?,
        )
    })
}

/// Parse a plain-English virtual view query into structured filters as JSON (`Subphase 6.1.2`).
pub fn parse_nl_virtual_view_json(prompt: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.parse_nl_virtual_view(&prompt)))
}

/// Parse and persist a natural-language virtual view into SQLite `collections` as JSON (`Subphase 6.1.2`).
pub fn save_nl_virtual_view_json(name: String, prompt: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.save_nl_virtual_view(&name, &prompt).map_err(err_json)?))
}

/// Return live ambient Smart Lenses buckets as JSON (`Subphase 6.1.1`).
pub fn list_smart_lenses_json(max_items_per_lens: u32) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.list_smart_lenses(max_items_per_lens as usize)
                .map_err(err_json)?,
        )
    })
}

/// Return a bounded knowledge graph subgraph (`nodes`, `edges`) as JSON (`Subphase 5.2.1`).
pub fn get_knowledge_graph_subgraph_json(
    center_file_id: Option<String>,
    max_nodes: u32,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.get_knowledge_graph_subgraph(center_file_id.as_deref(), max_nodes as usize)
                .map_err(err_json)?,
        )
    })
}

/// Probe loopback-only Ollama (`127.0.0.1:11434/api/tags`) health and installed models as JSON (`Subphase 5.1.1`).
pub fn check_local_ai_health_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.check_local_ai_health()))
}

/// Run grounded hybrid RAG via `rrf_fuse`, `FR-AI-07` XML-nonce firewall, and loopback Ollama (`Subphase 5.1.1`).
pub fn ask_library_rag_json(
    prompt: String,
    root_ids_json: String,
    model: Option<String>,
) -> Result<String, String> {
    let root_ids: Vec<String> = serde_json::from_str(&root_ids_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid root_ids JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| {
        to_json_res(
            &e.ask_library_rag(prompt, root_ids, model)
                .map_err(err_json)?,
        )
    })
}

/// Summarize indexed folders with cover thumbnails, item counts, sizes, and sort order (`Subphase 7.2.1`).
pub fn list_folder_summaries_json(
    root_ids_json: String,
    media_only: bool,
    sort: String,
) -> Result<String, String> {
    let root_ids: Vec<String> = serde_json::from_str(&root_ids_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid root_ids JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| {
        to_json_res(
            &e.list_folder_summaries(&root_ids, media_only, &sort)
                .map_err(err_json)?,
        )
    })
}

/// Safely create a new folder inside `root_id` (root-contained, no overwrite, audited) (`Subphase 7.2.1`).
pub fn create_folder_json(root_id: String, rel_path: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.create_folder(&root_id, &rel_path).map_err(err_json)?))
}

/// Return persisted timestamped transcript locators (`start_ms`, `end_ms`, `excerpt`) for a media file (`Subphase 6.2.3`).
pub fn list_media_locators_json(file_id: u64) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_media_locators(file_id).map_err(err_json)?))
}

/// List opt-in local multimodal AI model packs with honest install/checksum status (`Subphase 6.2.1` expanded).
pub fn list_model_packs_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_model_packs()))
}

/// Return multi-shard `NXV1` vector counts, calibrated `min_score` thresholds & CLI status (`Subphase 6.2.1` expanded).
pub fn get_multimodal_index_status_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.get_multimodal_index_status().map_err(err_json)?))
}

/// Return consent-gated local MCP server status and copyable configuration snippet (`Subphase 6.3.2`).
pub fn get_mcp_status_json(allowed_roots_json: String) -> Result<String, String> {
    let roots: Vec<String> = serde_json::from_str(&allowed_roots_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid allowed_roots JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| to_json_res(&e.mcp_status(roots).map_err(err_json)?))
}

/// Enable or disable the default-OFF local MCP server via SQLite `consent_grants` (`Subphase 6.3.2`).
pub fn set_mcp_enabled_json(enabled: bool, allowed_roots_json: String) -> Result<String, String> {
    let roots: Vec<String> = serde_json::from_str(&allowed_roots_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid allowed_roots JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| to_json_res(&e.set_mcp_enabled(enabled, roots).map_err(err_json)?))
}

/// Dispatch a single read-only JSON-RPC 2.0 MCP request gated by consent and root allowlist (`Subphase 6.3.2`).
pub fn handle_mcp_jsonrpc_json(
    allowed_roots_json: String,
    request_json: String,
) -> Result<String, String> {
    let roots: Vec<String> = serde_json::from_str(&allowed_roots_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid allowed_roots JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| Ok(nexus_api::handle_mcp_jsonrpc(e, &roots, &request_json)))
}

/// Scan indexed documents for expiry/renewal/action dates and persist findings in SQLite (`Subphase 6.2.2`).
pub fn scan_expiry_radar_json(max_files: usize, limit: usize) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.scan_expiry_radar(max_files, limit).map_err(err_json)?))
}

/// List persisted upcoming document expiry/action findings (`Subphase 6.2.2`).
pub fn list_expiry_findings_json(limit: usize) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_expiry_findings(limit).map_err(err_json)?))
}

/// Check local `tesseract` / `whisper-cli` availability and default resource policy state (`Subphase 6.2.1`).
pub fn check_multimodal_tools_json(whisper_model_path: Option<String>) -> Result<String, String> {
    with_engine(|e| {
        let model = whisper_model_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(std::path::Path::new);
        to_json_res(&e.check_multimodal_tools_default(model))
    })
}

/// Run policy-governed local OCR (image) or speech transcription (audio/video) on an indexed file (`Subphase 6.2.1`).
pub fn index_file_multimodal_json(
    file_id: u64,
    language: Option<String>,
    whisper_model_path: Option<String>,
) -> Result<String, String> {
    with_engine(|e| {
        let model = whisper_model_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(std::path::Path::new);
        to_json_res(
            &e.index_file_multimodal_default(file_id, language.as_deref(), model)
                .map_err(err_json)?,
        )
    })
}

/// Execute approval-gated cleanup (`recycle_bin` default or `permanent_delete` explicit opt-in) as JSON (`Subphase 4.1.3`).
pub fn execute_approved_cleanup_json(
    file_ids_json: String,
    mode: String,
    approval_token: String,
) -> Result<String, String> {
    let file_ids: Vec<String> = serde_json::from_str(&file_ids_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid file_ids JSON: {e}"),
            false,
        ))
    })?;
    let parsed_mode = match mode.trim().to_ascii_lowercase().as_str() {
        "" | "recycle_bin" => nexus_api::CleanupMode::RecycleBin,
        "permanent_delete" => nexus_api::CleanupMode::PermanentDelete,
        other => {
            return Err(err_json(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("unsupported cleanup mode: '{other}'"),
                false,
            )));
        }
    };
    with_engine(|e| {
        to_json_res(
            &e.execute_approved_cleanup(file_ids, parsed_mode, approval_token)
                .map_err(err_json)?,
        )
    })
}

/// List recoverable items inside the NEXUS Recycle Bin as JSON (`Subphase 8.1.2`).
pub fn list_bin_items_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_bin_items().map_err(err_json)?))
}

/// Restore a Recycle Bin item to its original root-contained path as JSON (`Subphase 8.1.2`).
pub fn restore_bin_item_json(bin_id: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.restore_bin_item(&bin_id).map_err(err_json)?))
}

/// Permanently empty the NEXUS Recycle Bin (requires `APPROVE-EMPTY-BIN:` token) as JSON (`Subphase 8.1.2`).
pub fn empty_bin_json(approval_token: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.empty_bin(&approval_token).map_err(err_json)?))
}

/// Hide a folder from Gallery & Folders views without moving or altering originals (`Subphase 11.2.1`).
pub fn hide_folder_json(root_id: String, rel_path: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.hide_folder(&root_id, &rel_path).map_err(err_json)?))
}

/// Unhide a previously user-hidden folder (`Subphase 11.2.1`).
pub fn unhide_folder_json(root_id: String, rel_path: String) -> Result<bool, String> {
    with_engine(|e| e.unhide_folder(&root_id, &rel_path).map_err(err_json))
}

/// List all user-hidden and `.nomedia`-excluded folders as JSON (`Subphase 11.2.1`).
pub fn list_hidden_folders_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_hidden_folders().map_err(err_json)?))
}

/// Lock a folder behind a salted Argon2id PIN without moving or altering originals (`Subphase 15.2.1`).
pub fn lock_folder_json(root_id: String, rel_path: String, pin: String) -> Result<String, String> {
    with_engine(|e| to_json_res(&e.lock_folder(&root_id, &rel_path, &pin).map_err(err_json)?))
}

/// Verify a PIN and unlock a locked folder for the current in-memory session (`Subphase 15.2.1`).
pub fn unlock_folder_session_json(
    root_id: String,
    rel_path: String,
    pin: String,
) -> Result<bool, String> {
    with_engine(|e| {
        e.unlock_folder_session(&root_id, &rel_path, &pin)
            .map_err(err_json)
    })
}

/// Relock a session-unlocked folder immediately (`Subphase 15.2.1`).
pub fn relock_folder_json(root_id: String, rel_path: String) -> Result<bool, String> {
    with_engine(|e| e.relock_folder(&root_id, &rel_path).map_err(err_json))
}

/// Permanently remove a folder lock after verifying its PIN (`Subphase 15.2.1`).
pub fn remove_folder_lock_json(
    root_id: String,
    rel_path: String,
    pin: String,
) -> Result<bool, String> {
    with_engine(|e| {
        e.remove_folder_lock(&root_id, &rel_path, &pin)
            .map_err(err_json)
    })
}

/// List all PIN-locked folders and their current session unlock state as JSON (`Subphase 15.2.1`).
pub fn list_locked_folders_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.list_locked_folders().map_err(err_json)?))
}

/// Persist untrusted on-device OCR text and ML labels for a photo into SQLite + Tantivy (`Subphase 13.1.2`).
pub fn persist_media_annotations_json(
    file_id: u64,
    ocr_text: String,
    labels_json: String,
) -> Result<String, String> {
    let labels: Vec<String> = serde_json::from_str(&labels_json).map_err(|e| {
        err_json(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid labels JSON: {e}"),
            false,
        ))
    })?;
    with_engine(|e| {
        to_json_res(
            &e.persist_media_annotations(file_id, &ocr_text, &labels)
                .map_err(err_json)?,
        )
    })
}

/// Return real Smart Cleanup buckets (`>500 MB` videos, screenshots, exact duplicates — `Subphase 15.1.1`).
pub fn get_smart_cleanup_summary_json() -> Result<String, String> {
    with_engine(|e| to_json_res(&e.get_smart_cleanup_summary().map_err(err_json)?))
}
