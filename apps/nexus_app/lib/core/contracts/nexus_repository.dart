import 'nexus_contracts.dart';
import 'nexus_preview_dto.dart';
import 'nexus_service_dtos.dart';

/// UI-facing repository boundary isolating Flutter from bridge implementation details.
abstract interface class NexusEngineRepository {
  /// Returns the engine handshake contract and honestly supported capabilities.
  Future<ContractInfo> getContractInfo();

  /// Whether a native/WASM Rust engine binary is actively linked in this session.
  bool get isEngineLinked;

  Future<List<VolumeDto>> listVolumes();
  Future<List<RootDto>> listRoots();
  Future<List<RootDto>> refreshRootAvailability();
  Future<RootDto> addRoot(String rootId, String label, String path);
  Future<bool> removeRoot(String rootId);
  Future<DirPageDto> listDirectory(String rootId, String relDir, PageRequest page);
  Future<IndexSummaryDto> indexRoot(String rootId, {bool computeHashes = true, String? opId});
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel);
  Future<FileOpDto> copyFile(String rootId, String fromRel, String toRel);
  Future<FileOpDto> moveFile(String rootId, String fromRel, String toRel);
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request);
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request);
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query);
  Future<StorageSummaryDto> getStorageSummary();
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  });
  Future<SyncStatusDto> getSyncStatus();
  Future<RagAnswerDto> askRag(String question);
  Future<LocalAiHealthDto> checkLocalAiHealth();
  Future<RagAnswerDto> askLibraryRag({
    required String prompt,
    List<String> rootIds = const [],
    String? model,
  });
  Future<List<RelatedFileDto>> getKgRelatedFiles(
    int fileId, {
    double minConfidence = 0.5,
    int limit = 25,
  });
  Future<KnowledgeGraphSubgraphDto> getKnowledgeGraphSubgraph({
    String? centerFileId,
    int maxNodes = 40,
  });
  Future<List<SmartLensBucketDto>> listSmartLenses({
    int maxItemsPerLens = 50,
  });
  Future<ParsedVirtualViewDto> parseNlVirtualView(String prompt);
  Future<CollectionDto> saveNlVirtualView({
    required String name,
    required String prompt,
  });
  Future<MultimodalIndexStatusDto> checkMultimodalTools({
    String? whisperModelPath,
  });
  Future<MultimodalIndexResultDto> indexFileMultimodal({
    required int fileId,
    String? language,
    String? whisperModelPath,
  });
  Future<List<ExpiryFindingDto>> scanExpiryRadar({
    int maxFiles = 200,
    int limit = 20,
  });
  Future<List<ExpiryFindingDto>> listExpiryFindings({int limit = 20});
  Future<McpStatusDto> getMcpStatus({List<String> allowedRoots = const []});
  Future<McpStatusDto> setMcpEnabled({
    required bool enabled,
    List<String> allowedRoots = const [],
  });
  Future<List<ModelPackDto>> listModelPacks();
  Future<MultimodalIndexStatusSummaryDto> getMultimodalIndexStatus();
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  });
  Future<FileOpDto> createFolder({
    required String rootId,
    required String relPath,
  });
  Future<bool> setFavourite(int fileId, bool favourite);
  Future<List<FileRef>> listFavourites({
    List<String> rootIds = const [],
    int limit = 200,
    int offset = 0,
  });
  Future<List<BinItemDto>> listBinItems();
  Future<FileOpDto> restoreBinItem(String binId);
  Future<EmptyBinResultDto> emptyBin(String approvalToken);
  Future<List<RecommendationDto>> getRecommendations(
    int fileId, {
    double minKgConfidence = 0.5,
    int limit = 25,
  });
  Future<List<OrganizationPlanItemDto>> planTagOrganization(int fileId);
  Future<void> approveTagSuggestion(int fileId, String tag, double confidence);
  Future<void> rejectTagSuggestion(int fileId, String tag, {String? reason});
  Future<List<FormatSupportDto>> getSupportedEditFormats();
  Future<EditSessionDto> openEditSession(String sessionId, int fileId);
  Future<EditSessionDto> applyEditText(String sessionId, String newText);
  Future<EditSessionDto> undoEdit(String sessionId);
  Future<EditSessionDto> redoEdit(String sessionId);
  Future<EditSessionDto> saveEditSession(String sessionId, String rootId);
  Future<String> saveEditConflictCopy(
    String sessionId,
    String rootId,
    String stamp,
  );
  Future<bool> closeEditSession(String sessionId);
  Future<List<FormatFidelityDto>> getFormatFidelityReport();
  Future<List<RecoveryDraftDto>> listRecoveryDrafts(String recoveryDir);
  Future<RecoveryResultDto> recoverEditSession(
    String rootId,
    String recoveryDir,
    String sessionId,
  );
  Future<bool> discardRecoveryDraft(String recoveryDir, String sessionId);
  Future<List<CollectionDto>> listCollections();
  Future<void> createCollection(CollectionDto collection);
  Future<bool> deleteCollection(String id);
  Future<List<String>> listTagsForFile(int fileId);
  Future<void> attachTag(int fileId, String tagName);
  Future<bool> detachTag(int fileId, String tagName);
  Future<List<DuplicateGroupDto>> findDuplicates();
  Future<List<DuplicateClusterDto>> listDuplicateClusters({
    bool includeVisual = true,
    int hammingThreshold = 8,
  });
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  });
  Future<List<AuditDto>> listAuditLog({int limit = 50});
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions();
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  });
  Future<SecurityPostureDto> getSecurityPosture();
  Future<List<ConsentGrantDto>> listConsentGrants();
  Future<int> revokeConsent(String provider, String scope);
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 4194304});
  Future<String> resolveFilePath(int fileId);
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320});
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  });
  Future<MediaIntelligenceDto> getMediaIntelligence(int fileId);
  Future<HiddenFolderDto> hideFolder(String rootId, String relPath);
  Future<bool> unhideFolder(String rootId, String relPath);
  Future<List<HiddenFolderDto>> listHiddenFolders();
  Future<MediaAnnotationResultDto> persistMediaAnnotations(
    int fileId, {
    required String ocrText,
    required List<String> labels,
  });
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary();
  Future<LockedFolderDto> lockFolder(
    String rootId,
    String relPath,
    String pin,
  );
  Future<bool> unlockFolderSession(
    String rootId,
    String relPath,
    String pin,
  );
  Future<bool> relockFolder(String rootId, String relPath);
  Future<bool> removeFolderLock(
    String rootId,
    String relPath,
    String pin,
  );
  Future<List<LockedFolderDto>> listLockedFolders();
}

/// Honest pre-link repository used before `flutter_rust_bridge` 2.13.0 native linking (`S2-P2.1-02`).
///
/// Surfaces exact contract handshake metadata and honest errors without fabricating files, search hits, or AI outputs.
class UnlinkedEngineRepository implements NexusEngineRepository {
  const UnlinkedEngineRepository();

  static const NexusError _unlinkedError = NexusError(
    code: NexusErrorCode.internal,
    message: 'Rust engine is not linked in this build yet (pending S2-P2.1-02 FRB 2.13.0 codegen).',
    retryable: false,
  );

  @override
  bool get isEngineLinked => false;

  @override
  Future<ContractInfo> getContractInfo() async {
    return const ContractInfo(
      apiVersion: 1,
      minUiVersion: 1,
      engineVersion: '0.1.0-unlinked',
      moduleCount: 20,
      capabilities: [PlatformCap.contractHandshake],
    );
  }

  @override
  Future<List<VolumeDto>> listVolumes() async => throw _unlinkedError;

  @override
  Future<List<RootDto>> listRoots() async => throw _unlinkedError;

  @override
  Future<List<RootDto>> refreshRootAvailability() async => throw _unlinkedError;

  @override
  Future<RootDto> addRoot(String rootId, String label, String path) async =>
      throw _unlinkedError;

  @override
  Future<bool> removeRoot(String rootId) async => throw _unlinkedError;

  @override
  Future<DirPageDto> listDirectory(String rootId, String relDir, PageRequest page) async =>
      throw _unlinkedError;

  @override
  Future<IndexSummaryDto> indexRoot(String rootId, {bool computeHashes = true, String? opId}) async =>
      throw _unlinkedError;

  @override
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel) async =>
      throw _unlinkedError;

  @override
  Future<FileOpDto> copyFile(String rootId, String fromRel, String toRel) async =>
      throw _unlinkedError;

  @override
  Future<FileOpDto> moveFile(String rootId, String fromRel, String toRel) async =>
      throw _unlinkedError;

  @override
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request) async => throw _unlinkedError;

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async =>
      throw _unlinkedError;

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async =>
      throw _unlinkedError;

  @override
  Future<StorageSummaryDto> getStorageSummary() async => throw _unlinkedError;

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  }) async =>
      throw _unlinkedError;

  @override
  Future<SyncStatusDto> getSyncStatus() async => const SyncStatusDto(
        configured: false,
        connected: false,
        statusMessage: 'Rust engine not linked; self-hosted E2E sync relay not configured.',
      );

  @override
  Future<RagAnswerDto> askRag(String question) async => throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message: 'Local AI model not linked in this build. Cloud AI stays OFF by default.',
        retryable: false,
      );

  @override
  Future<LocalAiHealthDto> checkLocalAiHealth() async => const LocalAiHealthDto(
        endpoint: 'http://127.0.0.1:11434',
        available: false,
        statusMessage:
            'Engine unlinked. Install Ollama locally and run: ollama pull llama3.2',
      );

  @override
  Future<RagAnswerDto> askLibraryRag({
    required String prompt,
    List<String> rootIds = const [],
    String? model,
  }) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message: 'Local AI model not linked in this build. Cloud AI stays OFF by default.',
        retryable: false,
      );

  @override
  Future<List<RelatedFileDto>> getKgRelatedFiles(
    int fileId, {
    double minConfidence = 0.5,
    int limit = 25,
  }) async =>
      throw _unlinkedError;

  @override
  Future<KnowledgeGraphSubgraphDto> getKnowledgeGraphSubgraph({
    String? centerFileId,
    int maxNodes = 40,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<SmartLensBucketDto>> listSmartLenses({
    int maxItemsPerLens = 50,
  }) async =>
      throw _unlinkedError;

  @override
  Future<ParsedVirtualViewDto> parseNlVirtualView(String prompt) async =>
      throw _unlinkedError;

  @override
  Future<CollectionDto> saveNlVirtualView({
    required String name,
    required String prompt,
  }) async =>
      throw _unlinkedError;

  @override
  Future<MultimodalIndexStatusDto> checkMultimodalTools({
    String? whisperModelPath,
  }) async =>
      throw _unlinkedError;

  @override
  Future<MultimodalIndexResultDto> indexFileMultimodal({
    required int fileId,
    String? language,
    String? whisperModelPath,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<ExpiryFindingDto>> scanExpiryRadar({
    int maxFiles = 200,
    int limit = 20,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<ExpiryFindingDto>> listExpiryFindings({int limit = 20}) async =>
      throw _unlinkedError;

  @override
  Future<McpStatusDto> getMcpStatus({
    List<String> allowedRoots = const [],
  }) async =>
      throw _unlinkedError;

  @override
  Future<McpStatusDto> setMcpEnabled({
    required bool enabled,
    List<String> allowedRoots = const [],
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<ModelPackDto>> listModelPacks() async => throw _unlinkedError;

  @override
  Future<MultimodalIndexStatusSummaryDto> getMultimodalIndexStatus() async =>
      throw _unlinkedError;

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async =>
      throw _unlinkedError;

  @override
  Future<FileOpDto> createFolder({
    required String rootId,
    required String relPath,
  }) async =>
      throw _unlinkedError;

  @override
  Future<bool> setFavourite(int fileId, bool favourite) async =>
      throw _unlinkedError;

  @override
  Future<List<FileRef>> listFavourites({
    List<String> rootIds = const [],
    int limit = 200,
    int offset = 0,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<BinItemDto>> listBinItems() async => throw _unlinkedError;

  @override
  Future<FileOpDto> restoreBinItem(String binId) async => throw _unlinkedError;

  @override
  Future<EmptyBinResultDto> emptyBin(String approvalToken) async =>
      throw _unlinkedError;

  @override
  Future<HiddenFolderDto> hideFolder(String rootId, String relPath) async =>
      throw _unlinkedError;

  @override
  Future<bool> unhideFolder(String rootId, String relPath) async =>
      throw _unlinkedError;

  @override
  Future<List<HiddenFolderDto>> listHiddenFolders() async =>
      throw _unlinkedError;

  @override
  Future<MediaAnnotationResultDto> persistMediaAnnotations(
    int fileId, {
    required String ocrText,
    required List<String> labels,
  }) async =>
      throw _unlinkedError;

  @override
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary() async =>
      throw _unlinkedError;

  @override
  Future<LockedFolderDto> lockFolder(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      throw _unlinkedError;

  @override
  Future<bool> unlockFolderSession(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      throw _unlinkedError;

  @override
  Future<bool> relockFolder(String rootId, String relPath) async =>
      throw _unlinkedError;

  @override
  Future<bool> removeFolderLock(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      throw _unlinkedError;

  @override
  Future<List<LockedFolderDto>> listLockedFolders() async =>
      throw _unlinkedError;

  @override
  Future<List<RecommendationDto>> getRecommendations(
    int fileId, {
    double minKgConfidence = 0.5,
    int limit = 25,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<OrganizationPlanItemDto>> planTagOrganization(int fileId) async =>
      throw _unlinkedError;

  @override
  Future<void> approveTagSuggestion(
    int fileId,
    String tag,
    double confidence,
  ) async =>
      throw _unlinkedError;

  @override
  Future<void> rejectTagSuggestion(
    int fileId,
    String tag, {
    String? reason,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<FormatSupportDto>> getSupportedEditFormats() async =>
      throw _unlinkedError;

  @override
  Future<EditSessionDto> openEditSession(String sessionId, int fileId) async =>
      throw _unlinkedError;

  @override
  Future<EditSessionDto> applyEditText(
    String sessionId,
    String newText,
  ) async =>
      throw _unlinkedError;

  @override
  Future<EditSessionDto> undoEdit(String sessionId) async =>
      throw _unlinkedError;

  @override
  Future<EditSessionDto> redoEdit(String sessionId) async =>
      throw _unlinkedError;

  @override
  Future<EditSessionDto> saveEditSession(
    String sessionId,
    String rootId,
  ) async =>
      throw _unlinkedError;

  @override
  Future<String> saveEditConflictCopy(
    String sessionId,
    String rootId,
    String stamp,
  ) async =>
      throw _unlinkedError;

  @override
  Future<bool> closeEditSession(String sessionId) async =>
      throw _unlinkedError;

  @override
  Future<List<FormatFidelityDto>> getFormatFidelityReport() async =>
      throw _unlinkedError;

  @override
  Future<List<RecoveryDraftDto>> listRecoveryDrafts(String recoveryDir) async =>
      throw _unlinkedError;

  @override
  Future<RecoveryResultDto> recoverEditSession(
    String rootId,
    String recoveryDir,
    String sessionId,
  ) async =>
      throw _unlinkedError;

  @override
  Future<bool> discardRecoveryDraft(
    String recoveryDir,
    String sessionId,
  ) async =>
      throw _unlinkedError;

  @override
  Future<List<CollectionDto>> listCollections() async => throw _unlinkedError;

  @override
  Future<void> createCollection(CollectionDto collection) async =>
      throw _unlinkedError;

  @override
  Future<bool> deleteCollection(String id) async => throw _unlinkedError;

  @override
  Future<List<String>> listTagsForFile(int fileId) async =>
      throw _unlinkedError;

  @override
  Future<void> attachTag(int fileId, String tagName) async =>
      throw _unlinkedError;

  @override
  Future<bool> detachTag(int fileId, String tagName) async =>
      throw _unlinkedError;

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() async =>
      throw _unlinkedError;

  @override
  Future<List<DuplicateClusterDto>> listDuplicateClusters({
    bool includeVisual = true,
    int hammingThreshold = 8,
  }) async =>
      throw _unlinkedError;

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async =>
      throw _unlinkedError;

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async =>
      throw _unlinkedError;

  @override
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions() async =>
      throw _unlinkedError;

  @override
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  }) async =>
      throw _unlinkedError;

  @override
  Future<SecurityPostureDto> getSecurityPosture() async => throw _unlinkedError;

  @override
  Future<List<ConsentGrantDto>> listConsentGrants() async =>
      throw _unlinkedError;

  @override
  Future<int> revokeConsent(String provider, String scope) async =>
      throw _unlinkedError;

  @override
  Future<FilePreviewDto> previewFile(
    int fileId, {
    int maxBytes = 4194304,
  }) async =>
      throw _unlinkedError;

  @override
  Future<String> resolveFilePath(int fileId) async => throw _unlinkedError;

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      throw _unlinkedError;

  @override
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  }) async =>
      throw _unlinkedError;

  @override
  Future<MediaIntelligenceDto> getMediaIntelligence(int fileId) async =>
      throw _unlinkedError;
}
