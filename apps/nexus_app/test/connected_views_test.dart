import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/navigation/nexus_destinations.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/core/theme/theme_controller.dart';
import 'package:nexus_app/features/views/connected_views.dart';
import 'package:nexus_app/main.dart';

/// Test-only in-memory implementation of [NexusEngineRepository].
/// Never shipped in `lib/`.
class _FakeLinkedRepository implements NexusEngineRepository {
  _FakeLinkedRepository({
    this.roots = const [],
    this.pagesByKey = const {},
    this.searchHits = const [],
    this.storageSummary = const StorageSummaryDto(
      totalActiveFiles: 0,
      totalBytes: 0,
      offlineOrMissingFiles: 0,
      reclaimableDuplicateBytes: 0,
    ),
    this.cleanupRecs = const [],
    this.syncStatus = const SyncStatusDto(
      configured: false,
      connected: false,
      statusMessage: 'Relay not configured.',
    ),
    this.kgRelated = const [],
    this.recommendations = const [],
    this.tagPlan = const [],
  });

  List<RootDto> roots;
  Map<String, DirPageDto> pagesByKey;
  List<SearchHitDto> searchHits;
  StorageSummaryDto storageSummary;
  List<CleanupRecDto> cleanupRecs;
  SyncStatusDto syncStatus;
  List<RelatedFileDto> kgRelated;
  List<RecommendationDto> recommendations;
  List<OrganizationPlanItemDto> tagPlan;
  final List<String> approvedTags = <String>[];
  final List<String> rejectedTags = <String>[];
  NexusError? failOnceWith;
  int listRootsCalls = 0;
  int searchCalls = 0;
  int indexCalls = 0;
  SearchRequestDto? lastSearch;
  final List<String> fileOpsLog = <String>[];

  @override
  bool get isEngineLinked => true;

  void _maybeFailOnce() {
    if (failOnceWith != null) {
      final err = failOnceWith!;
      failOnceWith = null;
      throw err;
    }
  }

  @override
  Future<ContractInfo> getContractInfo() async => const ContractInfo(
        apiVersion: 1,
        minUiVersion: 1,
        engineVersion: '0.1.0-test',
        moduleCount: 20,
        capabilities: [
          PlatformCap.contractHandshake,
          PlatformCap.nativeFilesystem,
        ],
      );

  @override
  Future<List<VolumeDto>> listVolumes() async => const [];

  @override
  Future<List<RootDto>> listRoots() async {
    listRootsCalls++;
    _maybeFailOnce();
    return roots;
  }

  @override
  Future<List<RootDto>> refreshRootAvailability() async => listRoots();

  @override
  Future<RootDto> addRoot(String rootId, String label, String path) async {
    final added = RootDto(
      id: rootId,
      label: label,
      canonicalUri: path,
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1000,
    );
    roots = [...roots, added];
    return added;
  }

  @override
  Future<bool> removeRoot(String rootId) async {
    final before = roots.length;
    roots = roots.where((r) => r.id != rootId).toList();
    return roots.length != before;
  }

  @override
  Future<FileOpDto> renameFile(String rootId, String fromRel, String toRel) async {
    _maybeFailOnce();
    fileOpsLog.add('rename:$fromRel->$toRel');
    return FileOpDto(kind: 'rename', fromRel: fromRel, toRel: toRel, sizeBytes: 12);
  }

  @override
  Future<FileOpDto> copyFile(String rootId, String fromRel, String toRel) async {
    _maybeFailOnce();
    fileOpsLog.add('copy:$fromRel->$toRel');
    return FileOpDto(kind: 'copy', fromRel: fromRel, toRel: toRel, sizeBytes: 12);
  }

  @override
  Future<FileOpDto> moveFile(String rootId, String fromRel, String toRel) async {
    _maybeFailOnce();
    fileOpsLog.add('move:$fromRel->$toRel');
    return FileOpDto(kind: 'move', fromRel: fromRel, toRel: toRel, sizeBytes: 12);
  }

  @override
  Future<DirPageDto> listDirectory(
    String rootId,
    String relDir,
    PageRequest page,
  ) async {
    _maybeFailOnce();
    return pagesByKey['$rootId|$relDir|${page.offset}'] ??
        const DirPageDto(entries: [], total: 0, skipped: 0);
  }

  @override
  Future<IndexSummaryDto> indexRoot(
    String rootId, {
    bool computeHashes = true,
    String? opId,
  }) async {
    indexCalls++;
    return IndexSummaryDto(
      rootId: rootId,
      indexed: 3,
      unchanged: 1,
      removed: 0,
      skipped: 1,
      cancelled: false,
      truncated: false,
    );
  }

  @override
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request) async {
    searchCalls++;
    lastSearch = request;
    _maybeFailOnce();
    return searchHits;
  }

  SearchPageDto? searchPageOverride;

  @override
  Future<SearchPageDto> searchFilesPage(SearchRequestDto request) async {
    searchCalls++;
    lastSearch = request;
    _maybeFailOnce();
    if (searchPageOverride != null) return searchPageOverride!;
    return SearchPageDto(
      hits: searchHits
          .map(
            (h) => RichSearchHitDto(
              fileId: h.fileId,
              displayName: 'hit_${h.fileId}.md',
              relPath: 'docs/hit_${h.fileId}.md',
              rootId: 'r1',
              ext: 'md',
              snippet: 'Matched excerpt for ${request.text}',
              score: h.score,
            ),
          )
          .toList(growable: false),
      totalHits: searchHits.length,
      facets: searchHits.isEmpty
          ? const SearchFacetsDto()
          : SearchFacetsDto(
              byExt: [FacetBucketDto(value: 'md', count: searchHits.length)],
              byRoot: [FacetBucketDto(value: 'r1', count: searchHits.length)],
            ),
    );
  }

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) =>
      searchFilesPage(
        SearchRequestDto(
          text: query.query,
          rootId: query.rootIds.isNotEmpty ? query.rootIds.first : null,
          minSizeBytes: query.minBytes,
          limit: query.limit,
          offset: query.offset,
        ),
      );

  @override
  Future<StorageSummaryDto> getStorageSummary() async {
    _maybeFailOnce();
    return storageSummary;
  }

  @override
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  }) async =>
      cleanupRecs;

  @override
  Future<SyncStatusDto> getSyncStatus() async {
    _maybeFailOnce();
    return syncStatus;
  }

  RagAnswerDto? ragAnswer;
  double? lastKgMinConfidence;

  @override
  Future<RagAnswerDto> askRag(String question) async {
    _maybeFailOnce();
    if (ragAnswer != null) return ragAnswer!;
    throw const NexusError(
      code: NexusErrorCode.modelUnavailable,
      message: 'No local LLM model installed.',
      retryable: false,
    );
  }

  @override
  Future<List<RelatedFileDto>> getKgRelatedFiles(
    int fileId, {
    double minConfidence = 0.5,
    int limit = 25,
  }) async {
    lastKgMinConfidence = minConfidence;
    _maybeFailOnce();
    return kgRelated;
  }

  @override
  Future<List<RecommendationDto>> getRecommendations(
    int fileId, {
    double minKgConfidence = 0.5,
    int limit = 25,
  }) async {
    _maybeFailOnce();
    return recommendations;
  }

  @override
  Future<List<OrganizationPlanItemDto>> planTagOrganization(int fileId) async {
    _maybeFailOnce();
    return tagPlan;
  }

  @override
  Future<void> approveTagSuggestion(
    int fileId,
    String tag,
    double confidence,
  ) async {
    approvedTags.add('$fileId:$tag');
  }

  @override
  Future<void> rejectTagSuggestion(
    int fileId,
    String tag, {
    String? reason,
  }) async {
    rejectedTags.add('$fileId:$tag');
  }

  EditSessionDto? activeSession;
  NexusError? openSessionError;
  NexusError? saveSessionError;
  String? lastConflictCopy;
  List<FormatSupportDto> supportedFormats = const [
    FormatSupportDto(formatId: 'md', currentTier: 'full_round_trip'),
    FormatSupportDto(formatId: 'pdf', currentTier: 'read_only'),
  ];

  @override
  Future<List<FormatSupportDto>> getSupportedEditFormats() async =>
      supportedFormats;

  @override
  Future<EditSessionDto> openEditSession(String sessionId, int fileId) async {
    if (openSessionError != null) throw openSessionError!;
    return activeSession = EditSessionDto(
      sessionId: sessionId,
      relPath: 'notes.md',
      state: 'active',
      isDirty: false,
      canUndo: false,
      canRedo: false,
      content: 'Hello',
    );
  }

  @override
  Future<EditSessionDto> applyEditText(
    String sessionId,
    String newText,
  ) async =>
      activeSession = EditSessionDto(
        sessionId: sessionId,
        relPath: activeSession!.relPath,
        state: 'active',
        isDirty: true,
        canUndo: true,
        canRedo: false,
        content: newText,
      );

  @override
  Future<EditSessionDto> undoEdit(String sessionId) async =>
      activeSession = EditSessionDto(
        sessionId: sessionId,
        relPath: activeSession!.relPath,
        state: 'active',
        isDirty: false,
        canUndo: false,
        canRedo: true,
        content: 'Hello',
      );

  @override
  Future<EditSessionDto> redoEdit(String sessionId) async =>
      activeSession = EditSessionDto(
        sessionId: sessionId,
        relPath: activeSession!.relPath,
        state: 'active',
        isDirty: true,
        canUndo: true,
        canRedo: false,
        content: 'Hello world',
      );

  @override
  Future<EditSessionDto> saveEditSession(
    String sessionId,
    String rootId,
  ) async {
    if (saveSessionError != null) {
      final err = saveSessionError!;
      saveSessionError = null;
      throw err;
    }
    return activeSession = EditSessionDto(
      sessionId: sessionId,
      relPath: activeSession!.relPath,
      state: 'saved',
      isDirty: false,
      canUndo: activeSession!.canUndo,
      canRedo: activeSession!.canRedo,
      content: activeSession!.content,
    );
  }

  @override
  Future<String> saveEditConflictCopy(
    String sessionId,
    String rootId,
    String stamp,
  ) async =>
      lastConflictCopy = 'notes (conflict $stamp).md';

  @override
  Future<bool> closeEditSession(String sessionId) async {
    final existed = activeSession != null;
    activeSession = null;
    return existed;
  }

  List<FormatFidelityDto> fidelityReport = const [
    FormatFidelityDto(
      formatId: 'md',
      currentTier: 'full_round_trip',
      targetTier: 'full_round_trip',
      note: 'UTF-8 BOM and line endings verified.',
    ),
    FormatFidelityDto(
      formatId: 'pdf',
      currentTier: 'read_only',
      targetTier: 'annotate',
      note: 'AGPL MuPDF banned; PDFium pending.',
    ),
  ];
  List<RecoveryDraftDto> recoveryDrafts = const [];
  final List<String> discardedDrafts = <String>[];

  @override
  Future<List<FormatFidelityDto>> getFormatFidelityReport() async =>
      fidelityReport;

  @override
  Future<List<RecoveryDraftDto>> listRecoveryDrafts(String recoveryDir) async =>
      recoveryDrafts;

  @override
  Future<RecoveryResultDto> recoverEditSession(
    String rootId,
    String recoveryDir,
    String sessionId,
  ) async =>
      RecoveryResultDto(
        session: EditSessionDto(
          sessionId: sessionId,
          relPath: 'notes.md',
          state: 'recovered',
          isDirty: true,
          canUndo: false,
          canRedo: false,
          content: 'Recovered content',
        ),
        externalChangedSinceOpen: true,
      );

  @override
  Future<bool> discardRecoveryDraft(
    String recoveryDir,
    String sessionId,
  ) async {
    discardedDrafts.add(sessionId);
    recoveryDrafts = recoveryDrafts
        .where((d) => d.sessionId != sessionId)
        .toList(growable: false);
    return true;
  }

  @override
  Future<List<CollectionDto>> listCollections() async => const [];

  @override
  Future<void> createCollection(CollectionDto collection) async {}

  @override
  Future<bool> deleteCollection(String id) async => false;

  @override
  Future<List<String>> listTagsForFile(int fileId) async => const [];

  @override
  Future<void> attachTag(int fileId, String tagName) async {}

  @override
  Future<bool> detachTag(int fileId, String tagName) async => false;

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() async => const [];

  @override
  Future<List<DuplicateClusterDto>> listDuplicateClusters({
    bool includeVisual = true,
    int hammingThreshold = 8,
  }) async =>
      const [];

  @override
  Future<CleanupResultDto> executeApprovedCleanup({
    required List<int> fileIds,
    CleanupMode mode = CleanupMode.recycleBin,
    required String approvalToken,
  }) async =>
      CleanupResultDto(
        mode: mode.wireValue,
        removedFileIds: fileIds,
        reclaimedBytes: 0,
      );

  @override
  Future<LocalAiHealthDto> checkLocalAiHealth() async => const LocalAiHealthDto(
        endpoint: 'http://127.0.0.1:11434',
        available: false,
        statusMessage: 'Ollama offline in test fake.',
      );

  @override
  Future<RagAnswerDto> askLibraryRag({
    required String prompt,
    List<String> rootIds = const [],
    String? model,
  }) =>
      askRag(prompt);

  @override
  Future<KnowledgeGraphSubgraphDto> getKnowledgeGraphSubgraph({
    String? centerFileId,
    int maxNodes = 40,
  }) async =>
      const KnowledgeGraphSubgraphDto();

  @override
  Future<List<SmartLensBucketDto>> listSmartLenses({
    int maxItemsPerLens = 50,
  }) async =>
      const [];

  @override
  Future<ParsedVirtualViewDto> parseNlVirtualView(String prompt) async =>
      ParsedVirtualViewDto(
        originalPrompt: prompt,
        query: prompt.toLowerCase(),
        summary: prompt,
      );

  @override
  Future<CollectionDto> saveNlVirtualView({
    required String name,
    required String prompt,
  }) async =>
      CollectionDto(id: 'sv-fake', name: name, kind: 'smart');

  @override
  Future<MultimodalIndexStatusDto> checkMultimodalTools({
    String? whisperModelPath,
  }) async =>
      const MultimodalIndexStatusDto(
        tesseractAvailable: false,
        whisperAvailable: false,
        policyDecision: 'normal',
        maxWorkers: 2,
      );

  @override
  Future<MultimodalIndexResultDto> indexFileMultimodal({
    required int fileId,
    String? language,
    String? whisperModelPath,
  }) async =>
      MultimodalIndexResultDto(
        fileId: fileId,
        modality: 'transcript',
        chunksIndexed: 0,
        engineUsed: 'whisper-cli',
        status: 'empty',
      );

  @override
  Future<List<ExpiryFindingDto>> scanExpiryRadar({
    int maxFiles = 200,
    int limit = 20,
  }) async =>
      const [];

  @override
  Future<List<ExpiryFindingDto>> listExpiryFindings({int limit = 20}) async =>
      const [];

  @override
  Future<McpStatusDto> getMcpStatus({
    List<String> allowedRoots = const [],
  }) async =>
      McpStatusDto(
        enabled: false,
        bindAddr: '127.0.0.1:47470',
        allowedRoots: allowedRoots,
        configSnippetJson: '{}',
        tools: const [
          'nexus_list_roots',
          'nexus_search',
          'nexus_read_preview',
          'nexus_graph_neighbors',
        ],
      );

  @override
  Future<McpStatusDto> setMcpEnabled({
    required bool enabled,
    List<String> allowedRoots = const [],
  }) async =>
      McpStatusDto(
        enabled: enabled,
        bindAddr: '127.0.0.1:47470',
        allowedRoots: allowedRoots,
        configSnippetJson: '{}',
        tools: const [
          'nexus_list_roots',
          'nexus_search',
          'nexus_read_preview',
          'nexus_graph_neighbors',
        ],
      );

  @override
  Future<List<ModelPackDto>> listModelPacks() async => const [];

  @override
  Future<MultimodalIndexStatusSummaryDto> getMultimodalIndexStatus() async =>
      const MultimodalIndexStatusSummaryDto(
        vectorsDir: '',
        textVectors: 0,
        visualVectors: 0,
        audioVectors: 0,
        textMinScore: 0.28,
        visualMinScore: 0.22,
        audioMinScore: 0.24,
        tesseractAvailable: false,
        whisperAvailable: false,
      );

  @override
  Future<List<FolderSummaryDto>> listFolderSummaries({
    List<String> rootIds = const [],
    bool mediaOnly = false,
    String sort = 'recent',
  }) async =>
      const [];

  @override
  Future<FileOpDto> createFolder({
    required String rootId,
    required String relPath,
  }) async =>
      FileOpDto(kind: 'create_folder', fromRel: relPath, toRel: relPath, sizeBytes: 0);

  @override
  Future<bool> setFavourite(int fileId, bool favourite) async => favourite;

  @override
  Future<List<FileRef>> listFavourites({
    List<String> rootIds = const [],
    int limit = 200,
    int offset = 0,
  }) async =>
      const [];

  @override
  Future<List<BinItemDto>> listBinItems() async => const [];

  @override
  Future<FileOpDto> restoreBinItem(String binId) async =>
      FileOpDto(kind: 'bin_restore', fromRel: binId, toRel: binId, sizeBytes: 0);

  @override
  Future<EmptyBinResultDto> emptyBin(String approvalToken) async =>
      const EmptyBinResultDto(deletedCount: 0, reclaimedBytes: 0);

  @override
  Future<HiddenFolderDto> hideFolder(String rootId, String relPath) async =>
      HiddenFolderDto(
        rootId: rootId,
        relPath: relPath,
        reason: 'user_hidden',
      );

  @override
  Future<bool> unhideFolder(String rootId, String relPath) async => false;

  @override
  Future<List<HiddenFolderDto>> listHiddenFolders() async => const [];

  @override
  Future<LockedFolderDto> lockFolder(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      LockedFolderDto(rootId: rootId, relPath: relPath);

  @override
  Future<bool> unlockFolderSession(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      true;

  @override
  Future<bool> relockFolder(String rootId, String relPath) async => true;

  @override
  Future<bool> removeFolderLock(
    String rootId,
    String relPath,
    String pin,
  ) async =>
      true;

  @override
  Future<List<LockedFolderDto>> listLockedFolders() async => const [];

  @override
  Future<MediaAnnotationResultDto> persistMediaAnnotations(
    int fileId, {
    required String ocrText,
    required List<String> labels,
  }) async =>
      MediaAnnotationResultDto(fileId: fileId);

  @override
  Future<SmartCleanupSummaryDto> getSmartCleanupSummary() async =>
      const SmartCleanupSummaryDto();

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async => const [];

  @override
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions() async =>
      const [];

  @override
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  }) async =>
      const [];

  SecurityPostureDto securityPosture = const SecurityPostureDto(
    sqliteAtRestEncrypted: false,
    osKeystoreAvailable: false,
    activeConsentGrants: 0,
    offlineFirstEnforced: true,
    untrustedFirewallActive: true,
    e2eSyncConfigured: false,
    summaryNote: 'SQLite encryption and OS keystore pending.',
  );
  List<ConsentGrantDto> consentGrants = const [];
  final List<String> revokedConsents = <String>[];

  @override
  Future<SecurityPostureDto> getSecurityPosture() async => securityPosture;

  @override
  Future<List<ConsentGrantDto>> listConsentGrants() async => consentGrants;

  @override
  Future<int> revokeConsent(String provider, String scope) async {
    revokedConsents.add('$provider:$scope');
    consentGrants = consentGrants
        .map(
          (g) => g.provider == provider && g.scope == scope
              ? ConsentGrantDto(
                  id: g.id,
                  provider: g.provider,
                  scope: g.scope,
                  grantedAtMs: g.grantedAtMs,
                  revokedAtMs: 1734860005000,
                )
              : g,
        )
        .toList(growable: false);
    return 1;
  }

  @override
  Future<FilePreviewDto> previewFile(
    int fileId, {
    int maxBytes = 4194304,
  }) async =>
      TextFilePreviewDto(
        fileId: fileId,
        mime: 'text/plain',
        text: 'Preview body for #$fileId',
        headings: const [],
        hasWarnings: false,
        untrusted: true,
      );

  @override
  Future<String> resolveFilePath(int fileId) async => 'C:/fake/file_$fileId.txt';

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async =>
      ThumbnailDto(
        fileId: fileId,
        cacheKey: '000000000000000000000001',
        cachePath: 'C:/fake/thumbs/000000000000000000000001.png',
        sourcePath: 'C:/fake/file_$fileId.txt',
        kind: 'unavailable',
        ext: 'txt',
        maxPx: maxPx,
      );

  @override
  Future<List<MediaTimelineBucketDto>> listMediaTimeline({
    List<String> rootIds = const [],
    String mediaType = 'images',
  }) async =>
      const [];

  @override
  Future<MediaIntelligenceDto> getMediaIntelligence(int fileId) async =>
      MediaIntelligenceDto(
        fileId: fileId,
        ext: 'wav',
        mediaKind: 'audio',
      );
}

Future<void> _navigateTo(WidgetTester tester, NexusDestination dest) async {
  // Use the Quick Jump palette now that the sidebar is consolidated into 6 spaces.
  await tester.tap(find.byTooltip('Quick jump (Ctrl/Cmd+K)'));
  await tester.pumpAndSettle();
  await tester.enterText(
    find.descendant(
      of: find.byType(Dialog),
      matching: find.byType(TextField),
    ),
    dest.label,
  );
  await tester.pumpAndSettle();
  await tester.tap(
    find.descendant(
      of: find.byType(Dialog),
      matching: find.widgetWithText(ListTile, dest.label),
    ).first,
  );
  await tester.pumpAndSettle();
}

void main() {
  test('formatBytes and formatTimestampUtc format cleanly', () {
    expect(formatBytes(0), '0 B');
    expect(formatBytes(512), '512 B');
    expect(formatBytes(2048), '2.0 KiB');
    expect(formatBytes(5 * 1024 * 1024), '5.0 MiB');
    expect(formatTimestampUtc(0), 'Unavailable');
    expect(formatTimestampUtc(DateTime.utc(2026, 12, 22, 9, 5).millisecondsSinceEpoch), '2026-12-22 09:05 UTC');
  });

  testWidgets('Unlinked repository shows honest offline states on Browse/Search/Storage/Sync',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      NexusApp(
        repository: const UnlinkedEngineRepository(),
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.browse);
    expect(find.text('Engine unlinked'), findsOneWidget);
    expect(find.text('No mock data shown'), findsOneWidget);

    await _navigateTo(tester, NexusDestination.search);
    expect(find.text('Engine unlinked'), findsOneWidget);

    await _navigateTo(tester, NexusDestination.storageIntelligence);
    expect(find.text('Engine unlinked'), findsOneWidget);

    await _navigateTo(tester, NexusDestination.sync);
    expect(find.text('Not configured'), findsOneWidget);
    expect(find.text('Disconnected'), findsOneWidget);
  });

  testWidgets('Browse handles error retry, roots, descend, pagination, and index summary',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const root = RootDto(
      id: 'r1',
      label: 'Docs',
      canonicalUri: 'C:/Docs',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1000,
    );
    final firstPageEntries = List.generate(
      50,
      (i) => DirEntryDto(
        relPath: i == 0 ? 'notes' : 'file_$i.txt',
        name: i == 0 ? 'notes' : 'file_$i.txt',
        isDir: i == 0,
        sizeBytes: i * 1024,
        mtimeMs: 2000,
      ),
    );
    final repo = _FakeLinkedRepository(
      roots: const [root],
      pagesByKey: {
        'r1||0': DirPageDto(entries: firstPageEntries, total: 51, skipped: 1),
        'r1||50': const DirPageDto(
          entries: [
            DirEntryDto(
              relPath: 'last.md',
              name: 'last.md',
              isDir: false,
              sizeBytes: 4096,
              mtimeMs: 2000,
            ),
          ],
          total: 51,
          skipped: 0,
        ),
        'r1|notes|0': const DirPageDto(
          entries: [
            DirEntryDto(
              relPath: 'notes/todo.md',
              name: 'todo.md',
              isDir: false,
              sizeBytes: 256,
              mtimeMs: 2000,
            ),
          ],
          total: 1,
          skipped: 0,
        ),
      },
    );

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    // Inject the transient failure right before clicking Library (defaults to Browse)
    // so neither Home nor Spotlight consumes it before Browse mounts.
    repo.failOnceWith = const NexusError(
      code: NexusErrorCode.permissionDenied,
      message: 'Folder access denied by OS.',
      retryable: false,
    );
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Files'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Could not load storage roots'), findsOneWidget);
    expect(find.text('permission_denied'), findsOneWidget);

    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();

    expect(find.text('Docs (online)'), findsOneWidget);
    expect(find.text('1 skipped'), findsOneWidget);
    expect(find.text('Showing 1–50 of 51'), findsOneWidget);

    // Index root updates summary pill honestly.
    await tester.tap(find.text('Index root'));
    await tester.pumpAndSettle();
    expect(repo.indexCalls, 1);
    expect(find.textContaining('Indexed: 3'), findsOneWidget);

    // Paginate to page 2.
    await tester.tap(find.text('Next'));
    await tester.pumpAndSettle();
    expect(find.text('last.md'), findsOneWidget);
    expect(find.text('Showing 51–51 of 51'), findsOneWidget);

    // Go back to page 1 and descend into notes folder.
    await tester.tap(find.text('Previous'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('notes'));
    await tester.pumpAndSettle();
    // Breadcrumb displays root and active segment cleanly.
    expect(find.widgetWithText(TextButton, 'Docs'), findsOneWidget);
    expect(find.widgetWithText(TextButton, 'notes'), findsOneWidget);
    expect(find.text('todo.md'), findsOneWidget);

    // Go back up via Parent directory.
    await tester.tap(find.byTooltip('Parent directory'));
    await tester.pumpAndSettle();
    expect(find.text('Showing 1–50 of 51'), findsOneWidget);

    // Filter + kind chip + sort + page-scoped notice on partial page.
    await tester.tap(find.widgetWithText(ChoiceChip, 'Folders'));
    await tester.pumpAndSettle();
    expect(find.text('Page-scoped filter'), findsOneWidget);
    expect(find.text('notes'), findsOneWidget);
    expect(find.text('file_1.txt'), findsNothing);

    await tester.tap(
      find.descendant(
        of: find.byType(NexusBrowseView),
        matching: find.widgetWithText(ChoiceChip, 'All'),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).first, 'file_49');
    await tester.pumpAndSettle();
    expect(find.text('file_49.txt'), findsOneWidget);

    // Inspect file in side pane on wide desktop.
    await tester.tap(find.text('file_49.txt'));
    await tester.pumpAndSettle();
    expect(find.text('Inspector'), findsOneWidget);
    expect(find.text('Relative Path'), findsOneWidget);
    expect(find.text('txt'), findsOneWidget);
    await tester.tap(find.byTooltip('Close inspector'));
    await tester.pumpAndSettle();
    expect(find.text('Inspector'), findsNothing);

    // Clear filter returns empty-match recovery or full list cleanly.
    await tester.tap(find.byTooltip('Clear filter'));
    await tester.pumpAndSettle();
    expect(find.text('Showing 1–50 of 51'), findsOneWidget);

    // Sort toggle (Size descending) brings largest file_49.txt first after folders.
    await tester.tap(find.text('Sort: Name'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Sort: Size').last);
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Ascending'));
    await tester.pumpAndSettle();
    expect(find.text('file_49.txt'), findsOneWidget);
  });

  testWidgets('Browse opens metadata inspector bottom sheet on compact width',
      (tester) async {
    tester.view.physicalSize = const Size(420, 820);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const root = RootDto(
      id: 'r1',
      label: 'Docs',
      canonicalUri: 'C:/Docs',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1000,
    );
    final repo = _FakeLinkedRepository(
      roots: const [root],
      pagesByKey: {
        'r1||0': const DirPageDto(
          entries: [
            DirEntryDto(
              relPath: 'readme.md',
              name: 'readme.md',
              isDir: false,
              sizeBytes: 2048,
              mtimeMs: 1735689600000,
            ),
          ],
          total: 1,
          skipped: 0,
        ),
      },
    );

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    // Open slide-out drawer and select Library (defaults to All / Browse).
    await tester.tap(find.byKey(const ValueKey('gallery-drawer-btn')));
    await tester.pumpAndSettle();
    await tester.tap(
      find.descendant(
        of: find.byType(Drawer),
        matching: find.widgetWithText(ListTile, 'Files'),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('readme.md'), findsOneWidget);

    await tester.tap(find.text('readme.md'));
    await tester.pumpAndSettle();
    expect(find.text('Inspector'), findsOneWidget);
    expect(find.text('md'), findsOneWidget);
    expect(find.text('2.0 KiB (2048 B)'), findsOneWidget);
  });

  testWidgets('Search handles empty results, hits with fuzzy/ext filters, and error retry',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository(
      searchHits: const [
        SearchHitDto(fileId: 42, score: 1.75),
      ],
    );

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.search);
    expect(find.text('Search your indexed files'), findsOneWidget);

    await tester.enterText(find.byType(TextField).first, 'roadmap');
    await tester.tap(find.text('Fuzzy matching'));
    await tester.enterText(find.byType(TextField).last, 'md');
    final searchButton = find.widgetWithText(FilledButton, 'Search');
    await tester.tap(searchButton);
    await tester.pumpAndSettle();

    expect(repo.lastSearch?.fuzzy, isTrue);
    expect(repo.lastSearch?.ext, 'md');
    expect(find.text('hit_42.md'), findsOneWidget);
    expect(find.text('Matched excerpt for roadmap'), findsOneWidget);
    expect(find.textContaining('1.750'), findsOneWidget);
    expect(find.text('.md (1)'), findsOneWidget);
    expect(find.text('r1 (1)'), findsOneWidget);

    // Click root facet chip to apply rootId filter.
    await tester.tap(find.text('r1 (1)'));
    await tester.pumpAndSettle();
    expect(repo.lastSearch?.rootId, 'r1');

    // Empty hits state.
    repo.searchHits = const [];
    await tester.tap(searchButton);
    await tester.pumpAndSettle();
    expect(find.text('No matches found'), findsOneWidget);
    expect(find.text('0 hits'), findsOneWidget);

    // Error + Retry.
    repo.failOnceWith = const NexusError(
      code: NexusErrorCode.internal,
      message: 'Index locked',
      retryable: true,
    );
    await tester.tap(searchButton);
    await tester.pumpAndSettle();
    expect(find.text('Search failed'), findsOneWidget);
    expect(find.text('Index locked'), findsOneWidget);

    repo.searchHits = const [SearchHitDto(fileId: 7, score: 2.0)];
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('hit_7.md'), findsOneWidget);
  });

  testWidgets('Storage Intelligence and Sync show dry-run recommendations and honest status',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository(
      storageSummary: const StorageSummaryDto(
        totalActiveFiles: 120,
        totalBytes: 10 * 1024 * 1024,
        offlineOrMissingFiles: 2,
        reclaimableDuplicateBytes: 2 * 1024 * 1024,
        byRoot: [
          RootUsageDto(
            rootId: 'docs-root',
            fileCount: 80,
            totalBytes: 6 * 1024 * 1024,
          ),
        ],
        byExtension: [
          ExtensionUsageDto(
            ext: 'pdf',
            fileCount: 40,
            totalBytes: 5 * 1024 * 1024,
          ),
        ],
      ),
      cleanupRecs: const [
        CleanupRecDto(
          kind: 'duplicate_copy',
          fileIds: [1, 2, 3],
          estimatedReclaimBytes: 2 * 1024 * 1024,
          reason: 'Identical SHA-256 content across 3 files.',
          requiresApproval: true,
          dryRun: true,
        ),
      ],
      syncStatus: const SyncStatusDto(
        configured: true,
        connected: false,
        statusMessage: 'Relay unreachable — working offline.',
      ),
    );

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.storageIntelligence);
    expect(find.text('120'), findsOneWidget);
    expect(find.text('10.0 MiB'), findsOneWidget);
    expect(find.text('Storage Treemap'), findsOneWidget);
    await tester.drag(find.byType(ListView).last, const Offset(0, -450));
    await tester.pumpAndSettle();
    expect(find.text('Usage by Storage Root'), findsOneWidget);
    expect(find.text('docs-root'), findsOneWidget);
    expect(find.text('Usage by Extension'), findsOneWidget);
    expect(find.text('.pdf'), findsOneWidget);
    await tester.drag(find.byType(ListView).last, const Offset(0, -450));
    await tester.pumpAndSettle();
    expect(find.text('Dry-run only'), findsOneWidget);
    expect(find.text('Requires approval'), findsOneWidget);
    await tester.tap(find.widgetWithText(FilterChip, 'large_file'));
    await tester.pumpAndSettle();
    expect(find.textContaining('No recommendations match filter "large_file"'), findsOneWidget);
    await tester.tap(find.widgetWithText(FilterChip, 'duplicate_copy'));
    await tester.pumpAndSettle();
    expect(find.text('Dry-run only'), findsOneWidget);

    await _navigateTo(tester, NexusDestination.sync);
    expect(find.text('Configured'), findsOneWidget);
    expect(find.text('Disconnected'), findsOneWidget);
    expect(find.text('Relay unreachable — working offline.'), findsOneWidget);
  });

  testWidgets('Sync view renders honest security posture and revokes consent grants',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository()
      ..consentGrants = const [
        ConsentGrantDto(
          id: 'g1',
          provider: 'openai',
          scope: 'cloud_inference',
          grantedAtMs: 1734860000000,
        ),
      ];
    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.sync);
    await tester.drag(find.byType(ListView).last, const Offset(0, -400));
    await tester.pumpAndSettle();

    expect(find.text('Security & Privacy Posture'), findsOneWidget);
    expect(find.text('SQLite unencrypted (DEBT-017)'), findsOneWidget);
    expect(find.text('OS keystore unavailable'), findsOneWidget);
    expect(find.text('EC-16 firewall active'), findsOneWidget);
    expect(find.text('openai · cloud_inference'), findsOneWidget);

    await tester.tap(find.text('Revoke'));
    await tester.pumpAndSettle();
    expect(repo.revokedConsents, ['openai:cloud_inference']);
    expect(find.textContaining('Revoked consent'), findsOneWidget);
  });

  testWidgets('Browse handles safe rename, undo, copy, conflict error, and multi-select batch move',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const root = RootDto(
      id: 'r1',
      label: 'Docs',
      canonicalUri: 'C:/Docs',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1000,
    );
    final repo = _FakeLinkedRepository(
      roots: const [root],
      pagesByKey: {
        'r1||0': const DirPageDto(
          entries: [
            DirEntryDto(
              relPath: 'sub',
              name: 'sub',
              isDir: true,
              sizeBytes: 0,
              mtimeMs: 1000,
            ),
            DirEntryDto(
              relPath: 'a.txt',
              name: 'a.txt',
              isDir: false,
              sizeBytes: 12,
              mtimeMs: 2000,
            ),
            DirEntryDto(
              relPath: 'b.txt',
              name: 'b.txt',
              isDir: false,
              sizeBytes: 24,
              mtimeMs: 2000,
            ),
          ],
          total: 3,
          skipped: 0,
        ),
      },
    );

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.browse);

    // 1. Single-file Rename + Undo reversal.
    await tester.tap(find.text('a.txt'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Rename'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).last, 'a_renamed.txt');
    await tester.tap(find.widgetWithText(FilledButton, 'Rename'));
    await tester.pumpAndSettle();

    expect(repo.fileOpsLog, ['rename:a.txt->a_renamed.txt']);
    expect(find.textContaining('Rename complete'), findsOneWidget);

    await tester.tap(find.text('Undo rename a.txt'));
    await tester.pumpAndSettle();
    expect(repo.fileOpsLog.last, 'rename:a_renamed.txt->a.txt');
    expect(find.textContaining('Undid rename a.txt'), findsOneWidget);

    // 2. Non-destructive Copy does NOT add silent delete to Undo stack.
    await tester.tap(find.text('a.txt'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Copy'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Copy'));
    await tester.pumpAndSettle();
    expect(repo.fileOpsLog.last, 'copy:a.txt->a.txt.copy');
    expect(find.textContaining('non-destructive'), findsOneWidget);
    expect(find.textContaining('Undo copy'), findsNothing);

    // 3. Move conflict surfaces error cleanly.
    repo.failOnceWith = const NexusError(
      code: NexusErrorCode.conflict,
      message: 'Destination already exists.',
      retryable: false,
    );
    await tester.tap(find.text('a.txt'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Move'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).last, 'sub/a.txt');
    await tester.tap(find.widgetWithText(FilledButton, 'Move'));
    await tester.pumpAndSettle();
    expect(find.textContaining('conflict: Destination already exists.'), findsOneWidget);

    // 4. Multi-select visible files -> batch Move -> batch Undo.
    await tester.tap(find.widgetWithText(FilterChip, 'Multi-select'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Select visible'));
    await tester.pumpAndSettle();
    expect(find.text('Multi-select (2)'), findsOneWidget);

    await tester.tap(find.text('Move selected'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).last, 'sub');
    await tester.tap(find.widgetWithText(FilledButton, 'Move all'));
    await tester.pumpAndSettle();
    expect(find.text('Moved 2 item(s) safely.'), findsOneWidget);
    expect(repo.fileOpsLog.contains('move:a.txt->sub/a.txt'), isTrue);
    expect(repo.fileOpsLog.contains('move:b.txt->sub/b.txt'), isTrue);

    await tester.tap(find.text('Undo move 2 item(s)'));
    await tester.pumpAndSettle();
    expect(repo.fileOpsLog.contains('move:sub/a.txt->a.txt'), isTrue);
    expect(repo.fileOpsLog.contains('move:sub/b.txt->b.txt'), isTrue);
  });

  testWidgets('AI Workspace shows honest unavailable, citations, and injection warning',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository();
    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.aiWorkspace);
    expect(find.text('Cloud AI: default OFF'), findsOneWidget);

    await tester.enterText(find.byType(TextField), 'Summarize notes');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Ask'));
    await tester.pumpAndSettle();
    expect(find.text('model_unavailable'), findsOneWidget);

    repo.ragAnswer = const RagAnswerDto(
      answer: 'Summary grounded in source [1].',
      modelId: 'qwen2.5:1.5b',
      outboundNetworkUsed: false,
      citations: [
        RagCitationDto(
          fileId: 12,
          displayName: 'notes.md',
          spanSummary: 'lines 1-4',
          verified: true,
        ),
      ],
      injectionWarnings: ['Detected instruction override phrase in untrusted file.'],
    );
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('Untrusted content warning (FR-AI-07)'), findsOneWidget);
    expect(find.text('Zero network egress'), findsOneWidget);
    expect(find.text('Summary grounded in source [1].'), findsOneWidget);
    expect(find.text('notes.md'), findsOneWidget);
  });

  testWidgets('Knowledge Graph explores related files and empty state',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository(
      kgRelated: const [
        RelatedFileDto(
          fileId: 9,
          sharedEntityCount: 3,
          maxConfidence: 0.95,
        ),
      ],
    );
    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.knowledgeGraph);
    await tester.enterText(find.byType(TextField), '1');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Explore'));
    await tester.pumpAndSettle();

    expect(repo.lastKgMinConfidence, 0.5);
    expect(find.text('File ID #9'), findsOneWidget);
    expect(find.textContaining('3 shared entities'), findsOneWidget);

    repo.kgRelated = const [];
    await tester.tap(find.widgetWithText(FilledButton, 'Explore'));
    await tester.pumpAndSettle();
    expect(find.text('No related files found'), findsOneWidget);
  });

  testWidgets(
      'Knowledge Graph displays explainable recommendations and approval-gated tag plan',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository(
      recommendations: const [
        RecommendationDto(
          fileId: 12,
          score: 3.25,
          reasons: ['Shares 2 graph entities', 'Same format (.md)'],
        ),
      ],
      tagPlan: const [
        OrganizationPlanItemDto(
          fileId: 1,
          tag: 'finance',
          confidence: 0.9,
          reason: 'Filename matched invoice keyword',
          source: 'rule',
          alreadyAttached: false,
          requiresApproval: true,
          dryRun: true,
        ),
        OrganizationPlanItemDto(
          fileId: 1,
          tag: 'notes',
          confidence: 0.6,
          reason: 'Markdown extension',
          source: 'rule',
          alreadyAttached: false,
          requiresApproval: true,
          dryRun: true,
        ),
      ],
    );
    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.knowledgeGraph);
    await tester.enterText(find.byType(TextField), '1');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Explore'));
    await tester.pumpAndSettle();

    expect(find.text('Dry run · approval required'), findsOneWidget);

    await tester.tap(find.text('Recommendations (1)'));
    await tester.pumpAndSettle();
    expect(find.textContaining('File ID #12'), findsOneWidget);
    expect(find.text('Shares 2 graph entities'), findsOneWidget);
    expect(find.text('Same format (.md)'), findsOneWidget);

    await tester.tap(find.text('Tag Plan (2)'));
    await tester.pumpAndSettle();
    expect(find.text('#finance'), findsOneWidget);

    await tester.tap(find.text('Approve').first);
    await tester.pumpAndSettle();
    expect(repo.approvedTags, ['1:finance']);
    expect(find.text('Attached'), findsOneWidget);

    await tester.tap(find.text('Reject').first);
    await tester.pumpAndSettle();
    expect(repo.rejectedTags, ['1:notes']);
    expect(find.text('Rejected'), findsOneWidget);
  });

  testWidgets(
      'Editors handles open, edit, undo/redo, conflict copy, and honest read-only refusal',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository();
    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.light),
      ),
    );
    await tester.pumpAndSettle();

    await _navigateTo(tester, NexusDestination.editors);
    expect(find.text('md (edit)'), findsOneWidget);
    expect(find.text('pdf (read-only)'), findsOneWidget);

    await tester.enterText(find.widgetWithText(TextField, 'Root ID'), 'r1');
    await tester.enterText(find.widgetWithText(TextField, 'File ID'), '1');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Open'));
    await tester.pumpAndSettle();
    expect(find.text('notes.md'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey('editor-buffer')),
      'Hello world',
    );
    await tester.pumpAndSettle();
    expect(find.text('Dirty'), findsOneWidget);

    await tester.tap(find.text('Undo'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Redo'));
    await tester.pumpAndSettle();

    // Simulate EC-11 external conflict on save
    repo.saveSessionError = const NexusError(
      code: NexusErrorCode.conflict,
      message: 'external edit detected',
      retryable: false,
    );
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    expect(find.textContaining('External edit conflict detected'), findsOneWidget);

    await tester.tap(find.text('Save Conflict Copy'));
    await tester.pumpAndSettle();
    expect(repo.lastConflictCopy, isNotNull);
    expect(find.textContaining('Saved conflict copy:'), findsOneWidget);

    // Binary/PDF honest refusal
    repo.openSessionError = const NexusError(
      code: NexusErrorCode.modelUnavailable,
      message: 'PDF editing is read-only',
      retryable: false,
    );
    await tester.tap(find.widgetWithText(FilledButton, 'Open'));
    await tester.pumpAndSettle();
    expect(find.textContaining('PDF editing is read-only'), findsOneWidget);
  });

  testWidgets(
      'Editors split pane shows fidelity notes, recovers/discards drafts, and accepts Browse handoff',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    const root = RootDto(
      id: 'r1',
      label: 'Docs',
      canonicalUri: 'C:/Docs',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1000,
    );
    final repo = _FakeLinkedRepository(
      roots: const [root],
      pagesByKey: const {
        'r1||0': DirPageDto(
          entries: [
            DirEntryDto(
              relPath: 'notes.md',
              name: 'notes.md',
              isDir: false,
              sizeBytes: 120,
              mtimeMs: 2000,
            ),
          ],
          total: 1,
          skipped: 0,
        ),
      },
    )..recoveryDrafts = const [
        RecoveryDraftDto(
          sessionId: 'draft-1',
          relPath: 'notes.md',
          byteLen: 42,
          baseMtimeMs: 1000,
        ),
        RecoveryDraftDto(
          sessionId: 'draft-2',
          relPath: 'old.txt',
          byteLen: 12,
          baseMtimeMs: 1000,
        ),
      ];

    await tester.pumpWidget(
      NexusApp(
        repository: repo,
        themeController: ThemeController(ThemeMode.dark),
      ),
    );
    await tester.pumpAndSettle();

    // Browse -> Open in Editor handoff
    await _navigateTo(tester, NexusDestination.browse);
    await tester.tap(find.text('notes.md'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Open in Editor'));
    await tester.pumpAndSettle();

    expect(
      find.textContaining('Selected from Browse: notes.md'),
      findsOneWidget,
    );
    expect(find.text('Crash Recovery Drafts'), findsOneWidget);
    expect(find.text('Format Fidelity & Limitations'), findsOneWidget);
    await tester.drag(
      find.text('Format Fidelity & Limitations'),
      const Offset(0, -160),
    );
    await tester.pumpAndSettle();
    expect(find.textContaining('AGPL MuPDF banned'), findsOneWidget);

    await tester.tap(find.text('Discard').last);
    await tester.pumpAndSettle();
    expect(repo.discardedDrafts, ['draft-2']);

    await tester.tap(find.text('Recover').first);
    await tester.pumpAndSettle();
    expect(find.textContaining('external disk change detected'), findsOneWidget);
    expect(find.text('Save Conflict Copy'), findsOneWidget);
  });

  testWidgets('Editors shows compact Fidelity & Recovery sheet trigger at 400dp',
      (tester) async {
    tester.view.physicalSize = const Size(400, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _FakeLinkedRepository();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(body: NexusEditorsView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Fidelity & Recovery'), findsOneWidget);
    await tester.tap(find.text('Fidelity & Recovery'));
    await tester.pumpAndSettle();
    expect(find.text('Format Fidelity & Limitations'), findsOneWidget);
  });
}
