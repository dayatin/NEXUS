import 'nexus_contracts.dart';
import 'nexus_service_dtos.dart';

/// UI-facing repository boundary isolating Flutter from bridge implementation details.
abstract interface class NexusEngineRepository {
  /// Returns the engine handshake contract and honestly supported capabilities.
  Future<ContractInfo> getContractInfo();

  /// Whether a native/WASM Rust engine binary is actively linked in this session.
  bool get isEngineLinked;

  Future<List<RootDto>> listRoots();
  Future<DirPageDto> listDirectory(String rootId, String relDir, PageRequest page);
  Future<IndexSummaryDto> indexRoot(String rootId, {bool computeHashes = true, String? opId});
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request);
  Future<StorageSummaryDto> getStorageSummary();
  Future<List<CleanupRecDto>> getCleanupRecommendations({
    int minLargeBytes = 1048576,
    int staleBeforeMs = 0,
    int limit = 50,
  });
  Future<SyncStatusDto> getSyncStatus();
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
  Future<List<RootDto>> listRoots() async => throw _unlinkedError;

  @override
  Future<DirPageDto> listDirectory(String rootId, String relDir, PageRequest page) async =>
      throw _unlinkedError;

  @override
  Future<IndexSummaryDto> indexRoot(String rootId, {bool computeHashes = true, String? opId}) async =>
      throw _unlinkedError;

  @override
  Future<List<SearchHitDto>> searchFiles(SearchRequestDto request) async => throw _unlinkedError;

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
}
