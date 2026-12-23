import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import '../contracts/nexus_contracts.dart';
import '../contracts/nexus_preview_dto.dart';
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
  Future<List<VolumeDto>> listVolumes() =>
      _guard(() async => decodeVolumesJson(await frb.listVolumesJson()));

  @override
  Future<List<RootDto>> listRoots() =>
      _guard(() async => decodeRootsJson(await frb.listRootsJson()));

  @override
  Future<List<RootDto>> refreshRootAvailability() => _guard(
        () async => decodeRootsJson(await frb.refreshRootAvailabilityJson()),
      );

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

  @override
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel) =>
      _guard(() async => decodeFileOpJson(await frb.renameFileJson(
            rootId: rootId,
            fromRel: fromRel,
            toRel: toRel,
          )));

  @override
  Future<FileOpDto> copyFile(String rootId, String fromRel, String toRel) =>
      _guard(() async => decodeFileOpJson(await frb.copyFileJson(
            rootId: rootId,
            fromRel: fromRel,
            toRel: toRel,
          )));

  @override
  Future<FileOpDto> moveFile(String rootId, String fromRel, String toRel) =>
      _guard(() async => decodeFileOpJson(await frb.moveFileJson(
            rootId: rootId,
            fromRel: fromRel,
            toRel: toRel,
          )));

  @override
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request) =>
      _guard(() async => decodeSearchHitsJson(await frb.searchFilesJson(
            reqJson: jsonEncode(request.toJson()),
          )));

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) =>
      _guard(() async => decodeSearchPageJson(await frb.searchFilesPageJson(
            reqJson: jsonEncode(request.toJson()),
          )));

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) =>
      _guard(() async => decodeSearchPageJson(await frb.scopedSearchJson(
            queryJson: jsonEncode(query.toJson()),
          )));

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
  Future<RagAnswerDto> askRag(String question) => _guard(() async {
        await frb.askRagHonest(question: question);
        throw const NexusError(
          code: NexusErrorCode.modelUnavailable,
          message:
              'No local LLM runtime installed or active cloud consent grant configured (ENV-05 / DEBT-018).',
          retryable: false,
        );
      });

  @override
  Future<List<RelatedFileDto>> getKgRelatedFiles(
    int fileId, {
    double minConfidence = 0.5,
    int limit = 25,
  }) =>
      _guard(() async => decodeRelatedFilesJson(await frb.kgRelatedFilesJson(
            fileId: BigInt.from(fileId),
            minConfidence: minConfidence,
            limit: limit,
          )));

  @override
  Future<List<RecommendationDto>> getRecommendations(
    int fileId, {
    double minKgConfidence = 0.5,
    int limit = 25,
  }) =>
      _guard(() async => decodeRecommendationsJson(
            await frb.recommendRelatedFilesJson(
              fileId: BigInt.from(fileId),
              minKgConfidence: minKgConfidence,
              limit: limit,
            ),
          ));

  @override
  Future<List<OrganizationPlanItemDto>> planTagOrganization(int fileId) =>
      _guard(() async => decodeOrganizationPlanJson(
            await frb.planTagOrganizationJson(fileId: BigInt.from(fileId)),
          ));

  @override
  Future<void> approveTagSuggestion(
    int fileId,
    String tag,
    double confidence,
  ) =>
      _guard(() => frb.approveTagSuggestion(
            fileId: BigInt.from(fileId),
            tag: tag,
            confidence: confidence,
          ));

  @override
  Future<void> rejectTagSuggestion(
    int fileId,
    String tag, {
    String? reason,
  }) =>
      _guard(() => frb.rejectTagSuggestion(
            fileId: BigInt.from(fileId),
            tag: tag,
            reason: reason,
          ));

  @override
  Future<List<FormatSupportDto>> getSupportedEditFormats() => _guard(
      () async => decodeFormatSupportsJson(await frb.supportedEditFormatsJson()));

  @override
  Future<EditSessionDto> openEditSession(String sessionId, int fileId) =>
      _guard(() async => decodeEditSessionJson(await frb.openEditSessionJson(
            sessionId: sessionId,
            fileId: BigInt.from(fileId),
          )));

  @override
  Future<EditSessionDto> applyEditText(String sessionId, String newText) =>
      _guard(() async => decodeEditSessionJson(await frb.applyEditTextJson(
            sessionId: sessionId,
            newText: newText,
          )));

  @override
  Future<EditSessionDto> undoEdit(String sessionId) => _guard(
      () async => decodeEditSessionJson(await frb.undoEditJson(sessionId: sessionId)));

  @override
  Future<EditSessionDto> redoEdit(String sessionId) => _guard(
      () async => decodeEditSessionJson(await frb.redoEditJson(sessionId: sessionId)));

  @override
  Future<EditSessionDto> saveEditSession(String sessionId, String rootId) =>
      _guard(() async => decodeEditSessionJson(await frb.saveEditSessionJson(
            sessionId: sessionId,
            rootId: rootId,
          )));

  @override
  Future<String> saveEditConflictCopy(
    String sessionId,
    String rootId,
    String stamp,
  ) =>
      _guard(() => frb.saveEditConflictCopy(
            sessionId: sessionId,
            rootId: rootId,
            stamp: stamp,
          ));

  @override
  Future<bool> closeEditSession(String sessionId) =>
      _guard(() => frb.closeEditSession(sessionId: sessionId));

  @override
  Future<List<FormatFidelityDto>> getFormatFidelityReport() => _guard(() async =>
      decodeFormatFidelitiesJson(await frb.formatFidelityReportJson()));

  @override
  Future<List<RecoveryDraftDto>> listRecoveryDrafts(String recoveryDir) =>
      _guard(() async => decodeRecoveryDraftsJson(
            await frb.listRecoveryDraftsJson(recoveryDir: recoveryDir),
          ));

  @override
  Future<RecoveryResultDto> recoverEditSession(
    String rootId,
    String recoveryDir,
    String sessionId,
  ) =>
      _guard(() async => decodeRecoveryResultJson(
            await frb.recoverEditSessionJson(
              rootId: rootId,
              recoveryDir: recoveryDir,
              sessionId: sessionId,
            ),
          ));

  @override
  Future<bool> discardRecoveryDraft(String recoveryDir, String sessionId) =>
      _guard(() => frb.discardRecoveryDraft(
            recoveryDir: recoveryDir,
            sessionId: sessionId,
          ));

  @override
  Future<List<CollectionDto>> listCollections() => _guard(
      () async => decodeCollectionsJson(await frb.listCollectionsJson()));

  @override
  Future<void> createCollection(CollectionDto collection) => _guard(() =>
      frb.createCollectionJson(collectionJson: jsonEncode(collection.toJson())));

  @override
  Future<bool> deleteCollection(String id) =>
      _guard(() => frb.deleteCollection(id: id));

  @override
  Future<List<String>> listTagsForFile(int fileId) => _guard(() async =>
      decodeStringListJson(
          await frb.listTagsForFileJson(fileId: BigInt.from(fileId))));

  @override
  Future<void> attachTag(int fileId, String tagName) =>
      _guard(() => frb.attachTag(fileId: BigInt.from(fileId), tagName: tagName));

  @override
  Future<bool> detachTag(int fileId, String tagName) =>
      _guard(() => frb.detachTag(fileId: BigInt.from(fileId), tagName: tagName));

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() => _guard(
      () async => decodeDuplicateGroupsJson(await frb.findDuplicatesJson()));

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) => _guard(
      () async => decodeAuditLogJson(await frb.listAuditLogJson(limit: limit)));

  @override
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions() =>
      _guard(() async => decodeWorkflowActionsJson(
            await frb.listAllowlistedWorkflowActionsJson(),
          ));

  @override
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  }) =>
      _guard(() async => decodeWorkflowPreviewsJson(
            await frb.previewWorkflowTagRuleJson(
              ruleId: ruleId,
              name: name,
              fileId: BigInt.from(fileId),
              extFilter: extFilter,
              tag: tag,
              sourceIsUntrustedContent: sourceIsUntrustedContent,
            ),
          ));

  @override
  Future<SecurityPostureDto> getSecurityPosture() => _guard(
      () async => decodeSecurityPostureJson(await frb.securityPostureJson()));

  @override
  Future<List<ConsentGrantDto>> listConsentGrants() => _guard(
      () async => decodeConsentGrantsJson(await frb.listConsentGrantsJson()));

  @override
  Future<int> revokeConsent(String provider, String scope) =>
      _guard(() => frb.revokeConsent(provider: provider, scope: scope));

  @override
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 4194304}) =>
      _guard(() async => decodeFilePreviewJson(await frb.previewFileJson(
            fileId: BigInt.from(fileId),
            maxBytes: BigInt.from(maxBytes),
          )));

  @override
  Future<String> resolveFilePath(int fileId) =>
      _guard(() => frb.resolveFilePath(fileId: BigInt.from(fileId)));

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) =>
      _guard(() async => decodeThumbnailJson(
            await frb.getOrGenerateThumbnailJson(
              fileId: BigInt.from(fileId),
              maxPx: maxPx,
            ),
          ));

  @override
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  }) =>
      _guard(() async => decodeMediaTimelineJson(
            await frb.listMediaTimelineJson(
              rootIdsJson: jsonEncode(rootIds),
              mediaType: mediaType,
            ),
          ));

  @override
  Future<MediaIntelligenceDto> getMediaIntelligence(int fileId) =>
      _guard(() async => decodeMediaIntelligenceJson(
            await frb.getMediaIntelligenceJson(fileId: BigInt.from(fileId)),
          ));

  @override
  Future<List<DuplicateClusterDto>> listDuplicateClusters({
    bool includeVisual = true,
    int hammingThreshold = 8,
  }) =>
      _guard(() async => decodeDuplicateClustersJson(
            await frb.listDuplicateClustersJson(
              includeVisual: includeVisual,
              hammingThreshold: hammingThreshold,
            ),
          ));

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) =>
      _guard(() async => decodeCleanupResultJson(
            await frb.executeApprovedCleanupJson(
              fileIdsJson: jsonEncode(
                fileIds.map((id) => id.toString()).toList(growable: false),
              ),
              mode: mode.wireValue,
              approvalToken: approvalToken,
            ),
          ));

  @override
  Future<LocalAiHealthDto> checkLocalAiHealth() => _guard(
        () async =>
            decodeLocalAiHealthJson(await frb.checkLocalAiHealthJson()),
      );

  @override
  Future<RagAnswerDto> askLibraryRag({
    required String prompt,
    List<String> rootIds = const [],
    String? model,
  }) =>
      _guard(() async => decodeRagAnswerJson(
            await frb.askLibraryRagJson(
              prompt: prompt,
              rootIdsJson: jsonEncode(rootIds),
              model: model,
            ),
          ));

  @override
  Future<KnowledgeGraphSubgraphDto> getKnowledgeGraphSubgraph({
    String? centerFileId,
    int maxNodes = 40,
  }) =>
      _guard(() async => decodeKnowledgeGraphSubgraphJson(
            await frb.getKnowledgeGraphSubgraphJson(
              centerFileId: centerFileId,
              maxNodes: maxNodes,
            ),
          ));

  @override
  Future<List<SmartLensBucketDto>> listSmartLenses({
    int maxItemsPerLens = 50,
  }) =>
      _guard(() async => decodeSmartLensesJson(
            await frb.listSmartLensesJson(maxItemsPerLens: maxItemsPerLens),
          ));

  @override
  Future<ParsedVirtualViewDto> parseNlVirtualView(String prompt) => _guard(
        () async => decodeParsedVirtualViewJson(
          await frb.parseNlVirtualViewJson(prompt: prompt),
        ),
      );

  @override
  Future<CollectionDto> saveNlVirtualView({
    required String name,
    required String prompt,
  }) =>
      _guard(() async => decodeCollectionJson(
            await frb.saveNlVirtualViewJson(name: name, prompt: prompt),
          ));

  @override
  Future<MultimodalIndexStatusDto> checkMultimodalTools({
    String? whisperModelPath,
  }) =>
      _guard(() async => decodeMultimodalIndexStatusJson(
            await frb.checkMultimodalToolsJson(
              whisperModelPath: whisperModelPath,
            ),
          ));

  @override
  Future<MultimodalIndexResultDto> indexFileMultimodal({
    required int fileId,
    String? language,
    String? whisperModelPath,
  }) =>
      _guard(() async => decodeMultimodalIndexResultJson(
            await frb.indexFileMultimodalJson(
              fileId: BigInt.from(fileId),
              language: language,
              whisperModelPath: whisperModelPath,
            ),
          ));

  @override
  Future<List<ExpiryFindingDto>> scanExpiryRadar({
    int maxFiles = 200,
    int limit = 20,
  }) =>
      _guard(() async => decodeExpiryFindingsJson(
            await frb.scanExpiryRadarJson(
              maxFiles: BigInt.from(maxFiles),
              limit: BigInt.from(limit),
            ),
          ));

  @override
  Future<List<ExpiryFindingDto>> listExpiryFindings({int limit = 20}) =>
      _guard(() async => decodeExpiryFindingsJson(
            await frb.listExpiryFindingsJson(limit: BigInt.from(limit)),
          ));

  @override
  Future<McpStatusDto> getMcpStatus({List<String> allowedRoots = const []}) =>
      _guard(() async => decodeMcpStatusJson(
            await frb.getMcpStatusJson(
              allowedRootsJson: jsonEncode(allowedRoots),
            ),
          ));

  @override
  Future<McpStatusDto> setMcpEnabled({
    required bool enabled,
    List<String> allowedRoots = const [],
  }) =>
      _guard(() async => decodeMcpStatusJson(
            await frb.setMcpEnabledJson(
              enabled: enabled,
              allowedRootsJson: jsonEncode(allowedRoots),
            ),
          ));

  @override
  Future<List<ModelPackDto>> listModelPacks() =>
      _guard(() async => decodeModelPacksJson(await frb.listModelPacksJson()));

  @override
  Future<MultimodalIndexStatusSummaryDto> getMultimodalIndexStatus() =>
      _guard(() async => decodeMultimodalIndexStatusSummaryJson(
            await frb.getMultimodalIndexStatusJson(),
          ));

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) =>
      _guard(() async => decodeFolderSummariesJson(
            await frb.listFolderSummariesJson(
              rootIdsJson: jsonEncode(rootIds),
              mediaOnly: mediaOnly,
              sort: sort,
            ),
          ));

  @override
  Future<FileOpDto> createFolder({
    required String rootId,
    required String relPath,
  }) =>
      _guard(() async => decodeFileOpJson(
            await frb.createFolderJson(rootId: rootId, relPath: relPath),
          ));

  @override
  Future<bool> setFavourite(int fileId, bool favourite) => _guard(
        () => frb.setFavourite(fileId: BigInt.from(fileId), favourite: favourite),
      );

  @override
  Future<List<FileRef>> listFavourites({
    List<String> rootIds = const [],
    int limit = 200,
    int offset = 0,
  }) =>
      _guard(() async => decodeFileRefsJson(
            await frb.listFavouritesJson(
              rootIdsJson: jsonEncode(rootIds),
              limit: limit,
              offset: offset,
            ),
          ));

  @override
  Future<List<BinItemDto>> listBinItems() =>
      _guard(() async => decodeBinItemsJson(await frb.listBinItemsJson()));

  @override
  Future<FileOpDto> restoreBinItem(String binId) => _guard(
        () async => decodeFileOpJson(await frb.restoreBinItemJson(binId: binId)),
      );

  @override
  Future<EmptyBinResultDto> emptyBin(String approvalToken) => _guard(
        () async => decodeEmptyBinResultJson(
          await frb.emptyBinJson(approvalToken: approvalToken),
        ),
      );

  @override
  Future<HiddenFolderDto> hideFolder(String rootId, String relPath) => _guard(
        () async => decodeHiddenFolderJson(
          await frb.hideFolderJson(rootId: rootId, relPath: relPath),
        ),
      );

  @override
  Future<bool> unhideFolder(String rootId, String relPath) => _guard(
        () async => frb.unhideFolderJson(rootId: rootId, relPath: relPath),
      );

  @override
  Future<List<HiddenFolderDto>> listHiddenFolders() => _guard(
        () async => decodeHiddenFoldersJson(await frb.listHiddenFoldersJson()),
      );

  @override
  Future<LockedFolderDto> lockFolder(
    String rootId,
    String relPath,
    String pin,
  ) =>
      _guard(
        () async => decodeLockedFolderJson(
          await frb.lockFolderJson(rootId: rootId, relPath: relPath, pin: pin),
        ),
      );

  @override
  Future<bool> unlockFolderSession(
    String rootId,
    String relPath,
    String pin,
  ) =>
      _guard(
        () async => frb.unlockFolderSessionJson(
          rootId: rootId,
          relPath: relPath,
          pin: pin,
        ),
      );

  @override
  Future<bool> relockFolder(String rootId, String relPath) => _guard(
        () async => frb.relockFolderJson(rootId: rootId, relPath: relPath),
      );

  @override
  Future<bool> removeFolderLock(
    String rootId,
    String relPath,
    String pin,
  ) =>
      _guard(
        () async => frb.removeFolderLockJson(
          rootId: rootId,
          relPath: relPath,
          pin: pin,
        ),
      );

  @override
  Future<List<LockedFolderDto>> listLockedFolders() => _guard(
        () async => decodeLockedFoldersJson(await frb.listLockedFoldersJson()),
      );

  @override
  Future<MediaAnnotationResultDto> persistMediaAnnotations(
    int fileId, {
    required String ocrText,
    required List<String> labels,
  }) =>
      _guard(
        () async => decodeMediaAnnotationResultJson(
          await frb.persistMediaAnnotationsJson(
            fileId: BigInt.from(fileId),
            ocrText: ocrText,
            labelsJson: jsonEncode(labels),
          ),
        ),
      );

  @override
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary() => _guard(
        () async => decodeSmartCleanupSummaryJson(
          await frb.getSmartCleanupSummaryJson(),
        ),
      );
}

const MethodChannel _platformChannel =
    MethodChannel('dev.nexus.nexus_app/platform');

/// Resolve a private per-user directory for NEXUS canonical SQLite DB & Tantivy index.
///
/// Zero new plugins required; keeps user original files untouched.
Future<Directory> _resolveAppDataDir() async {
  if (Platform.isAndroid) {
    try {
      final androidFilesDir =
          await _platformChannel.invokeMethod<String>('getAppDataDir');
      if (androidFilesDir != null && androidFilesDir.isNotEmpty) {
        final dir = Directory('$androidFilesDir/NEXUS');
        await dir.create(recursive: true);
        return dir;
      }
    } catch (e) {
      debugPrint('Android getAppDataDir fallback: $e');
    }
  }
  String? base;
  final env = Platform.environment;
  if (Platform.isWindows) {
    base = env['LOCALAPPDATA'] ?? env['APPDATA'];
  } else if (Platform.isMacOS) {
    final home = env['HOME'];
    if (home != null && home.isNotEmpty) {
      base = '$home/Library/Application Support';
    }
  } else if (Platform.isLinux) {
    final xdg = env['XDG_DATA_HOME'];
    final home = env['HOME'];
    if (xdg != null && xdg.isNotEmpty) {
      base = xdg;
    } else if (home != null && home.isNotEmpty) {
      base = '$home/.local/share';
    }
  }
  final root = (base != null && base.isNotEmpty)
      ? '$base${Platform.pathSeparator}NEXUS'
      : '${Directory.systemTemp.path}${Platform.pathSeparator}nexus_data';
  final dir = Directory(root);
  await dir.create(recursive: true);
  return dir;
}

Future<void> _ensureMobilePermissions() async {
  if (!Platform.isAndroid) return;
  try {
    await _platformChannel.invokeMethod<bool>('ensureStoragePermissions');
  } catch (e) {
    debugPrint('Android storage permission request skipped: $e');
  }
}

/// Initializes the native Rust bridge library and opens the persistent SQLite/Tantivy session.
///
/// Falls back honestly to `UnlinkedEngineRepository` if the native DLL is absent or fails to open.
Future<NexusEngineRepository> createNexusRepositoryImpl() async {
  try {
    await RustLib.init();
    final dataDir = await _resolveAppDataDir();
    final sep = Platform.pathSeparator;
    final dbDir = Directory('${dataDir.path}${sep}db');
    final searchDir = Directory('${dataDir.path}${sep}tantivy');
    await dbDir.create(recursive: true);
    await searchDir.create(recursive: true);
    final dbPath = '${dbDir.path}${sep}nexus.sqlite';
    await frb.openEngine(dbPath: dbPath, searchDir: searchDir.path);
    // Request Android media permissions without blocking first-frame startup.
    _ensureMobilePermissions();
    return const RustBridgeEngineRepository();
  } catch (e) {
    debugPrint('NEXUS native bridge unavailable; running unlinked honestly: $e');
    return const UnlinkedEngineRepository();
  }
}
