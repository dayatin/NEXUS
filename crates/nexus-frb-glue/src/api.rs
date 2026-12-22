//! Panic-contained `flutter_rust_bridge` 2.13.0 entry points wrapping `nexus-api::EngineSession`.
//!
//! All payloads cross the bridge using the canonical `serde` JSON contracts tested in
//! `apps/nexus_app/test/contracts_test.dart`, keeping generated bindings compact and
//! identical across Windows, Linux, macOS, Android, iOS, and Web/WASM.

use nexus_api::{
    BrowseRequest, EngineSession, PageRequest, SearchRequestDto, get_contract_info,
    registered_modules,
};
use nexus_kernel::{NexusError, NexusErrorCode};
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

/// Incrementally index a registered storage root.
pub fn index_root_json(
    root_id: String,
    compute_hashes: bool,
    op_id: Option<String>,
) -> Result<String, String> {
    with_engine(|e| {
        to_json_res(
            &e.index_root(&root_id, compute_hashes, op_id.as_deref())
                .map_err(err_json)?,
        )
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
