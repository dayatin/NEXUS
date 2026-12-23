//! Isolated bridge leaf shim forwarding `flutter_rust_bridge` 2.13.0 calls to `nexus_api`.
//!
//! All 20 core workspace crates remain strictly free of bridge/FFI dependencies and
//! preserve `unsafe_code = "forbid"`. Generated `frb_generated.rs` lives exclusively
//! inside this leaf crate.

pub mod api;
#[allow(missing_docs, clippy::all)]
mod frb_generated;

use nexus_api::{get_contract_info, registered_modules};
use nexus_kernel::{NexusError, NexusErrorCode};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Panic-contained JSON handshake exposing [`nexus_api::get_contract_info`].
pub fn get_contract_info_json() -> String {
    catch_unwind(AssertUnwindSafe(|| {
        serde_json::to_string(&get_contract_info()).unwrap_or_else(|e| {
            serde_json::to_string(&NexusError::new(
                NexusErrorCode::Internal,
                format!("serialization error: {e}"),
                false,
            ))
            .unwrap_or_else(|_| "{}".to_owned())
        })
    }))
    .unwrap_or_else(|_| {
        serde_json::to_string(&NexusError::new(
            NexusErrorCode::Internal,
            "contained panic inside nexus-frb-glue",
            false,
        ))
        .unwrap_or_else(|_| "{}".to_owned())
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_shim_exposes_honest_contract_and_20_modules() {
        let raw = get_contract_info_json();
        let val: serde_json::Value = serde_json::from_str(&raw).expect("valid json");
        assert_eq!(val["api_version"], 1);
        assert_eq!(val["module_count"], 20);
        assert_eq!(
            val["capabilities"],
            serde_json::json!([
                "contract_handshake",
                "native_filesystem",
                "live_watcher",
                "tantivy_search"
            ])
        );

        let mods_raw = list_modules_json();
        let mods: Vec<serde_json::Value> = serde_json::from_str(&mods_raw).expect("valid json");
        assert_eq!(mods.len(), 20);
    }

    #[test]
    fn leaf_shim_json_roundtrip_covers_new_stage3_to_8_endpoints() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("nexus-frb-glue-rt-{nanos}"));
        let root_dir = base.join("ws");
        let recovery_dir = base.join("recovery");
        std::fs::create_dir_all(&root_dir).unwrap();
        std::fs::create_dir_all(&recovery_dir).unwrap();
        std::fs::write(
            root_dir.join("note.md"),
            "# Solar Plan\n\nInitial budget draft.\n",
        )
        .unwrap();

        let db = base.join("db.sqlite").to_string_lossy().into_owned();
        let idx = base.join("idx").to_string_lossy().into_owned();
        api::open_engine(db, Some(idx)).expect("open engine");
        let vols_raw = api::list_volumes_json().expect("list volumes");
        let vols: Vec<serde_json::Value> = serde_json::from_str(&vols_raw).expect("volumes json");
        assert!(
            !vols.is_empty(),
            "at least one local volume should be visible"
        );
        api::add_root_json(
            "r1".to_owned(),
            "WS".to_owned(),
            root_dir.to_string_lossy().into_owned(),
        )
        .expect("add root");
        api::index_root_json("r1".to_owned(), true, None).expect("index");
        api::sync_search_outbox_json(50).expect("sync outbox");

        let page_raw = api::search_files_page_json(
            r#"{"text":"note","fuzzy":false,"limit":10,"offset":0}"#.to_owned(),
        )
        .expect("search page");
        let page: serde_json::Value = serde_json::from_str(&page_raw).unwrap();
        assert_eq!(page["total_hits"], 1);
        let file_id = page["hits"][0]["file_id"].as_u64().unwrap();

        // Rename, tags, collections, edit session, fidelity, workflow dry-run, security posture
        let op_raw =
            api::rename_file_json("r1".to_owned(), "note.md".to_owned(), "solar.md".to_owned())
                .expect("rename");
        assert!(op_raw.contains("solar.md"));

        api::attach_tag(file_id, "energy".to_owned()).expect("attach tag");
        let tags_raw = api::list_tags_for_file_json(file_id).expect("list tags");
        assert!(tags_raw.contains("energy"));
        assert!(api::detach_tag(file_id, "energy".to_owned()).expect("detach tag"));

        api::create_collection_json(
            r#"{"id":"c1","name":"Manual","kind":"manual","rule_json":null,"created_at_ms":0}"#
                .to_owned(),
        )
        .expect("create collection");
        assert!(api::list_collections_json().unwrap().contains("Manual"));
        assert!(api::delete_collection("c1".to_owned()).unwrap());

        let plan_raw = api::plan_tag_organization_json(file_id).expect("plan");
        assert!(plan_raw.contains("\"dry_run\":true"));

        let fid_raw = api::format_fidelity_report_json().expect("fidelity");
        assert!(fid_raw.contains("\"format_id\":\"txt\""));

        let actions_raw = api::list_allowlisted_workflow_actions_json().expect("actions");
        assert!(actions_raw.contains("attach_rule_tag"));

        let wf_raw = api::preview_workflow_tag_rule_json(
            "wf1".to_owned(),
            "Tag Rule".to_owned(),
            file_id,
            Some("md".to_owned()),
            "trusted".to_owned(),
            true,
        )
        .expect("wf preview");
        assert!(wf_raw.contains("blocked_untrusted"));

        let posture_raw = api::security_posture_json().expect("posture");
        let posture: serde_json::Value = serde_json::from_str(&posture_raw).unwrap();
        assert_eq!(posture["sqlite_at_rest_encrypted"], false);
        assert_eq!(posture["offline_first_enforced"], true);

        let grants_raw = api::list_consent_grants_json().expect("grants");
        assert_eq!(grants_raw, "[]");
        assert_eq!(
            api::revoke_consent("openai".to_owned(), "cloud".to_owned()).unwrap(),
            0
        );

        let drafts_raw =
            api::list_recovery_drafts_json(recovery_dir.to_string_lossy().into_owned())
                .expect("drafts");
        assert_eq!(drafts_raw, "[]");

        assert!(api::ask_rag_honest("test".to_owned()).is_err());
        api::close_engine().expect("close engine");
        let _ = std::fs::remove_dir_all(&base);
    }
}
