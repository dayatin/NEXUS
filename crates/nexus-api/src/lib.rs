//! NEXUS Layer 5 typed facade (`nexus_api`).
//!
//! All Flutter/UI calls route exclusively through this crate via `flutter_rust_bridge` (P1.1/S2).

pub mod engine;
pub mod mcp_server;
pub mod slice2;
pub mod slice3;

pub use mcp_server::{
    DEFAULT_MCP_BIND_ADDR, MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE, MCP_READ_ONLY_TOOLS,
    McpStatusDto, build_mcp_config_snippet, handle_mcp_jsonrpc, validate_loopback_bind_addr,
};

pub use engine::{
    AuditDto, BrowseRequest, DiagnosticsDto, DirEntryDto, DirPageDto, EngineSession, FileOpDto,
    FolderSummaryDto, HiddenFolderDto, IndexSummaryDto, LockedFolderDto, MAX_PAGE_LIMIT,
    PageRequest, RootDto, RootPermissionDto, VolumeDto,
};
pub use slice2::{
    ArchiveEntryDto, CollectionDto, DuplicateGroupDto, FAVOURITE_TAG, FacetBucketDto,
    FilePreviewDto, MediaAnnotationResultDto, MediaIntelligenceDto, MediaTimelineBucketDto,
    MediaTimelineItemDto, OutboxSyncDto, PreviewChunkDto, RichSearchHitDto, SceneBoundaryDto,
    ScopedSearchQuery, SearchFacetsDto, SearchHitDto, SearchPageDto, SearchRequestDto,
    TextPreviewDto, ThumbnailDto,
};
pub use slice3::{
    AudioIndexResultDto, BinItemDto, CleanupFailureDto, CleanupMode, CleanupRecDto,
    CleanupResultDto, ConsentGrantDto, DuplicateClusterDto, EditSessionDto, EmptyBinResultDto,
    ExpiryFindingDto, ExtensionUsageDto, FormatFidelityDto, FormatSupportDto, GraphEdgeDto,
    GraphNodeDto, HybridHitDto, KnowledgeGraphSubgraphDto, LARGE_VIDEO_THRESHOLD_BYTES,
    LocalAiHealthDto, MediaLocatorDto, ModelPackDto, MultimodalIndexResultDto,
    MultimodalIndexStatusDto, MultimodalIndexStatusSummaryDto, OrganizationPlanItemDto,
    ParsedVirtualViewDto, RagAnswerWireDto, RagCitationWireDto, RecommendationDto,
    RecoveryDraftDto, RecoveryResultDto, RelatedFileDto, RootUsageDto, SecurityPostureDto,
    SmartCleanupItemDto, SmartCleanupSummaryDto, SmartLensBucketDto, StorageSummaryDto,
    SyncStatusDto, TabularPreviewDto, TagSuggestionDto, TextMetaDto, VideoRecipeCheckDto,
    VisualIndexResultDto, WavExportRequestDto, WorkflowActionInfoDto, WorkflowPreviewDto,
};

use nexus_kernel::API_VERSION;
use serde::{Deserialize, Serialize};

/// Canonical module identity for the bridge facade.
pub const MODULE_NAME: &str = "api";

/// Architectural DAG layer (Layer 5 = bridge facade).
pub const MODULE_LAYER: u8 = 5;

/// Capability flags reported honestly to the UI (unsupported features are disabled, never mocked).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformCap {
    /// Core typed API handshake & error taxonomy available.
    ContractHandshake,
    /// Native filesystem root access available.
    NativeFilesystem,
    /// Live OS filesystem watcher available.
    LiveWatcher,
    /// Tantivy full-text secondary index available.
    TantivySearch,
    /// Local AI inference runtime available.
    LocalAi,
}

/// Handshake payload returned on session initialization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractInfo {
    /// Typed bridge API contract version.
    pub api_version: u32,
    /// Minimum compatible UI contract version.
    pub min_ui_version: u32,
    /// Rust engine crate version.
    pub engine_version: String,
    /// Exact count of registered modular-monolith modules.
    pub module_count: usize,
    /// Capabilities actually active in this build.
    pub capabilities: Vec<PlatformCap>,
}

/// Descriptor for a registered workspace module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModuleDescriptor {
    /// Module name matching `SYSTEM_ARCHITECTURE.md`.
    pub name: &'static str,
    /// DAG layer (`0`..=`5`).
    pub layer: u8,
}

/// Return all 20 registered modular-monolith modules.
pub fn registered_modules() -> [ModuleDescriptor; 20] {
    [
        ModuleDescriptor {
            name: "kernel",
            layer: 0,
        },
        ModuleDescriptor {
            name: "domain",
            layer: 0,
        },
        ModuleDescriptor {
            name: "events",
            layer: 0,
        },
        ModuleDescriptor {
            name: nexus_crypto::MODULE_NAME,
            layer: nexus_crypto::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_storage::MODULE_NAME,
            layer: nexus_storage::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_jobs::MODULE_NAME,
            layer: nexus_jobs::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_filesystem::MODULE_NAME,
            layer: nexus_filesystem::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_metadata::MODULE_NAME,
            layer: nexus_metadata::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_indexer::MODULE_NAME,
            layer: nexus_indexer::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_search::MODULE_NAME,
            layer: nexus_search::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_documents::MODULE_NAME,
            layer: nexus_documents::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_media::MODULE_NAME,
            layer: nexus_media::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_semantic::MODULE_NAME,
            layer: nexus_semantic::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_ai::MODULE_NAME,
            layer: nexus_ai::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_knowledge::MODULE_NAME,
            layer: nexus_knowledge::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_editor::MODULE_NAME,
            layer: nexus_editor::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_sync::MODULE_NAME,
            layer: nexus_sync::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_workflows::MODULE_NAME,
            layer: nexus_workflows::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: nexus_plugins::MODULE_NAME,
            layer: nexus_plugins::MODULE_LAYER,
        },
        ModuleDescriptor {
            name: MODULE_NAME,
            layer: MODULE_LAYER,
        },
    ]
}

/// Return current contract handshake information reflecting implemented engine capabilities.
///
/// Honest status: `LocalAi` remains excluded until native model runtimes (`ENV-02`/`ENV-05`) are linked.
pub fn get_contract_info() -> ContractInfo {
    ContractInfo {
        api_version: API_VERSION,
        min_ui_version: API_VERSION,
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        module_count: registered_modules().len(),
        capabilities: vec![
            PlatformCap::ContractHandshake,
            PlatformCap::NativeFilesystem,
            PlatformCap::LiveWatcher,
            PlatformCap::TantivySearch,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_info_registers_all_20_modules_honestly() {
        let info = get_contract_info();
        assert_eq!(info.api_version, 1);
        assert_eq!(info.module_count, 20);
        assert_eq!(
            info.capabilities,
            vec![
                PlatformCap::ContractHandshake,
                PlatformCap::NativeFilesystem,
                PlatformCap::LiveWatcher,
                PlatformCap::TantivySearch,
            ]
        );
    }

    #[test]
    fn contract_info_json_matches_dart_mirror_schema() {
        let info = get_contract_info();
        let val: serde_json::Value = serde_json::to_value(&info).expect("serialize");
        assert_eq!(val["api_version"], 1);
        assert_eq!(val["min_ui_version"], 1);
        assert_eq!(val["engine_version"], env!("CARGO_PKG_VERSION"));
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
    }
}
