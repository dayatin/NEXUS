import 'dart:convert';
import 'package:flutter/foundation.dart';
import '../contracts/nexus_contracts.dart';
import '../contracts/nexus_repository.dart';
import '../contracts/nexus_service_dtos.dart';
import 'frb_generated/api.dart' as frb;
import 'frb_generated/frb_generated.dart';
import 'rust_bridge_json_codec.dart';

/// Live native `NexusEngineRepository` backed by generated `flutter_rust_bridge` 2.13.0 bindings.
class RustBridgeEngineRepository implements NexusEngineRepository {
  const RustBridgeEngineRepository();

  @override
  bool get isEngineLinked => true;

  Future<T> _guard<T>(Future<T> Function() body) async {
    try {
      return await body();
    } on NexusError {
      rethrow;
    } catch (e) {
      throw decodeBridgeError(e);
    }
  }

  @override
  Future<ContractInfo> getContractInfo() =>
      _guard(() async => decodeContractInfoJson(await frb.getContractInfoJson()));

  @override
  Future<List<RootDto>> listRoots() =>
      _guard(() async => decodeRootsJson(await frb.listRootsJson()));

  @override
  Future<RootDto> addRoot(String rootId, String label, String path) =>
      _guard(() async => decodeRootJson(await frb.addRootJson(
            rootId: rootId,
            label: label,
            path: path,
          )));

  @override
  Future<bool> removeRoot(String rootId) =>
      _guard(() async => frb.removeRoot(rootId: rootId));

  @override
  Future<DirPageDto> listDirectory(String rootId, String relDir, PageRequest page) =>
      _guard(() async => decodeDirPageJson(await frb.listDirectoryJson(
            rootId: rootId,
            relDir: relDir,
            limit: page.limit,
            offset: page.offset,
          )));

  @override
  Future<IndexSummaryDto> indexRoot(
    String rootId, {
    bool computeHashes = true,
    String? opId,
  }) =>
      _guard(() async => decodeIndexSummaryJson(await frb.indexRootJson(
            rootId: rootId,
            computeHashes: computeHashes,
            opId: opId,
          )));

  static const NexusError _fileOpBridgePending = NexusError(
    code: NexusErrorCode.modelUnavailable,
    message:
        'Safe file operation bridge endpoints are pending FRB codegen refresh (DEBT-007).',
    retryable: false,
  );

  @override
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel) async =>
      throw _fileOpBridgePending;

  @override
  Future<FileOpDto> copyFile(String rootId, String fromRel, String toRel) async =>
      throw _fileOpBridgePending;

  @override
  Future<FileOpDto> moveFile(String rootId, String fromRel, String toRel) async =>
      throw _fileOpBridgePending;

  @override
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request) =>
      _guard(() async => decodeSearchHitsJson(await frb.searchFilesJson(
            reqJson: jsonEncode(request.toJson()),
          )));

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Paginated search_files_page bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<StorageSummaryDto> getStorageSummary() =>
      _guard(() async => decodeStorageSummaryJson(await frb.storageSummaryJson()));

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  }) =>
      _guard(() async => decodeCleanupRecsJson(await frb.cleanupRecommendationsJson(
            minLargeBytes: BigInt.from(minLargeBytes),
            staleBeforeMs: staleBeforeMs,
            limit: limit,
          )));

  @override
  Future<SyncStatusDto> getSyncStatus() =>
      _guard(() async => decodeSyncStatusJson(await frb.syncStatusJson()));

  @override
  Future<RagAnswerDto> askRag(String question) async => throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'No local LLM runtime installed or active cloud consent grant configured (ENV-05 / DEBT-018).',
        retryable: false,
      );

  @override
  Future<List<RelatedFileDto>> getKgRelatedFiles(
    int fileId, {
    double minConfidence = 0.5,
    int limit = 25,
  }) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Knowledge graph bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<RecommendationDto>> getRecommendations(
    int fileId, {
    double minKgConfidence = 0.5,
    int limit = 25,
  }) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Recommendations bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<OrganizationPlanItemDto>> planTagOrganization(int fileId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tag organization plan bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<void> approveTagSuggestion(
    int fileId,
    String tag,
    double confidence,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tag approval bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<void> rejectTagSuggestion(
    int fileId,
    String tag, {
    String? reason,
  }) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tag rejection bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<FormatSupportDto>> getSupportedEditFormats() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Editor format registry bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<EditSessionDto> openEditSession(String sessionId, int fileId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<EditSessionDto> applyEditText(
    String sessionId,
    String newText,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<EditSessionDto> undoEdit(String sessionId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<EditSessionDto> redoEdit(String sessionId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<EditSessionDto> saveEditSession(
    String sessionId,
    String rootId,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<String> saveEditConflictCopy(
    String sessionId,
    String rootId,
    String stamp,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Conflict copy bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<bool> closeEditSession(String sessionId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Edit session bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<FormatFidelityDto>> getFormatFidelityReport() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Format fidelity bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<RecoveryDraftDto>> listRecoveryDrafts(String recoveryDir) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Crash recovery bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<RecoveryResultDto> recoverEditSession(
    String rootId,
    String recoveryDir,
    String sessionId,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Crash recovery bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<bool> discardRecoveryDraft(
    String recoveryDir,
    String sessionId,
  ) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Crash recovery bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<CollectionDto>> listCollections() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Collections bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<void> createCollection(CollectionDto collection) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Collections bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<bool> deleteCollection(String id) async => throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Collections bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<String>> listTagsForFile(int fileId) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tags bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<void> attachTag(int fileId, String tagName) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tags bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<bool> detachTag(int fileId, String tagName) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Tags bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Duplicates bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Audit log bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Workflows bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  }) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Workflow dry-run bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<SecurityPostureDto> getSecurityPosture() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Security posture bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<List<ConsentGrantDto>> listConsentGrants() async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Consent grants bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );

  @override
  Future<int> revokeConsent(String provider, String scope) async =>
      throw const NexusError(
        code: NexusErrorCode.modelUnavailable,
        message:
            'Consent revocation bridge endpoint pending FRB codegen refresh (DEBT-007).',
        retryable: false,
      );
}

/// Initializes the native Rust bridge library if bundled; otherwise falls back honestly
/// to `UnlinkedEngineRepository` (zero crashes, zero fabricated data).
Future<NexusEngineRepository> createNexusRepositoryImpl() async {
  try {
    await RustLib.init();
    return const RustBridgeEngineRepository();
  } catch (e) {
    debugPrint('NEXUS native bridge unavailable; running unlinked honestly: $e');
    return const UnlinkedEngineRepository();
  }
}
