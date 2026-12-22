//! Isolated bridge leaf shim forwarding `flutter_rust_bridge` 2.13.0 calls to `nexus_api`.
//!
//! All 20 core workspace crates remain strictly free of bridge/FFI dependencies and
//! preserve `unsafe_code = "forbid"`. When `flutter_rust_bridge_codegen` (2.13.0) and
//! native SDKs (`ENV-02`/`ENV-03`) are installed, generated `frb_generated.rs` lands
//! exclusively inside this leaf crate.

pub mod api;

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
}
