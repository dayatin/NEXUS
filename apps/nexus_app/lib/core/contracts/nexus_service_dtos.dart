/// Typed Dart mirrors of `nexus-api` `EngineSession` DTOs (`engine.rs`, `slice2.rs`, `slice3.rs`).
///
/// JSON field names match Rust `serde` (`snake_case`) 1:1 per `API_BRIDGE_CONTRACTS.md`.
library;

import 'nexus_contracts.dart';

class PageRequest {
  const PageRequest({this.limit = 100, this.offset = 0});

  final int limit;
  final int offset;

  factory PageRequest.fromJson(Map<String, dynamic> json) => PageRequest(
        limit: json['limit'] as int,
        offset: json['offset'] as int,
      );

  Map<String, dynamic> toJson() => {'limit': limit, 'offset': offset};
}

class RootDto {
  const RootDto({
    required this.id,
    required this.label,
    required this.canonicalUri,
    this.volumeUuid,
    required this.availability,
    required this.syncEnabled,
    required this.createdAtMs,
  });

  final String id;
  final String label;
  final String canonicalUri;
  final String? volumeUuid;
  final Availability availability;
  final bool syncEnabled;
  final int createdAtMs;

  factory RootDto.fromJson(Map<String, dynamic> json) => RootDto(
        id: json['id'] as String,
        label: json['label'] as String,
        canonicalUri: json['canonical_uri'] as String,
        volumeUuid: json['volume_uuid'] as String?,
        availability: Availability.fromWire(json['availability'] as String),
        syncEnabled: json['sync_enabled'] as bool,
        createdAtMs: json['created_at_ms'] as int,
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'label': label,
        'canonical_uri': canonicalUri,
        'volume_uuid': volumeUuid,
        'availability': availability.wireValue,
        'sync_enabled': syncEnabled,
        'created_at_ms': createdAtMs,
      };
}

class DirEntryDto {
  const DirEntryDto({
    required this.relPath,
    required this.name,
    required this.isDir,
    required this.sizeBytes,
    required this.mtimeMs,
  });

  final String relPath;
  final String name;
  final bool isDir;
  final int sizeBytes;
  final int mtimeMs;

  factory DirEntryDto.fromJson(Map<String, dynamic> json) => DirEntryDto(
        relPath: json['rel_path'] as String,
        name: json['name'] as String,
        isDir: json['is_dir'] as bool,
        sizeBytes: json['size_bytes'] as int,
        mtimeMs: json['mtime_ms'] as int,
      );

  Map<String, dynamic> toJson() => {
        'rel_path': relPath,
        'name': name,
        'is_dir': isDir,
        'size_bytes': sizeBytes,
        'mtime_ms': mtimeMs,
      };
}

class DirPageDto {
  const DirPageDto({
    required this.entries,
    required this.total,
    required this.skipped,
  });

  final List<DirEntryDto> entries;
  final int total;
  final int skipped;

  factory DirPageDto.fromJson(Map<String, dynamic> json) => DirPageDto(
        entries: (json['entries'] as List<dynamic>)
            .map((e) => DirEntryDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        total: json['total'] as int,
        skipped: json['skipped'] as int,
      );
}

class IndexSummaryDto {
  const IndexSummaryDto({
    required this.rootId,
    required this.indexed,
    required this.unchanged,
    required this.removed,
    required this.skipped,
    required this.cancelled,
    required this.truncated,
  });

  final String rootId;
  final int indexed;
  final int unchanged;
  final int removed;
  final int skipped;
  final bool cancelled;
  final bool truncated;

  factory IndexSummaryDto.fromJson(Map<String, dynamic> json) =>
      IndexSummaryDto(
        rootId: json['root_id'] as String,
        indexed: json['indexed'] as int,
        unchanged: json['unchanged'] as int,
        removed: json['removed'] as int,
        skipped: json['skipped'] as int,
        cancelled: json['cancelled'] as bool,
        truncated: json['truncated'] as bool,
      );
}

class SearchRequestDto {
  const SearchRequestDto({
    required this.text,
    this.rootId,
    this.ext,
    this.tag,
    this.minSizeBytes,
    this.fuzzy = false,
    this.limit = 50,
    this.offset = 0,
  });

  final String text;
  final String? rootId;
  final String? ext;
  final String? tag;
  final int? minSizeBytes;
  final bool fuzzy;
  final int limit;
  final int offset;

  Map<String, dynamic> toJson() => {
        'text': text,
        'root_id': rootId,
        'ext': ext,
        'tag': tag,
        'min_size_bytes': minSizeBytes,
        'fuzzy': fuzzy,
        'limit': limit,
        'offset': offset,
      };
}

class SearchHitDto {
  const SearchHitDto({required this.fileId, required this.score});

  final int fileId;
  final double score;

  factory SearchHitDto.fromJson(Map<String, dynamic> json) => SearchHitDto(
        fileId: json['file_id'] as int,
        score: (json['score'] as num).toDouble(),
      );
}

class FacetBucketDto {
  const FacetBucketDto({required this.value, required this.count});

  final String value;
  final int count;

  factory FacetBucketDto.fromJson(Map<String, dynamic> json) => FacetBucketDto(
        value: json['value'] as String,
        count: json['count'] as int,
      );
}

class SearchFacetsDto {
  const SearchFacetsDto({
    this.byExt = const [],
    this.byRoot = const [],
    this.truncated = false,
  });

  final List<FacetBucketDto> byExt;
  final List<FacetBucketDto> byRoot;
  final bool truncated;

  factory SearchFacetsDto.fromJson(Map<String, dynamic> json) =>
      SearchFacetsDto(
        byExt: (json['by_ext'] as List<dynamic>)
            .map((e) => FacetBucketDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        byRoot: (json['by_root'] as List<dynamic>)
            .map((e) => FacetBucketDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        truncated: json['truncated'] as bool? ?? false,
      );
}

/// Multi-root, modality, size, and modified-date scoped search query (`Subphase 2.1.1`).
class ScopedSearchQueryDto {
  const ScopedSearchQueryDto({
    this.query = '',
    this.rootIds = const [],
    this.modalities = const [],
    this.minBytes,
    this.maxBytes,
    this.modifiedAfterEpoch,
    this.limit = 50,
    this.offset = 0,
  });

  final String query;
  final List<String> rootIds;
  final List<String> modalities;
  final int? minBytes;
  final int? maxBytes;
  final int? modifiedAfterEpoch;
  final int limit;
  final int offset;

  Map<String, dynamic> toJson() => {
        'query': query,
        'root_ids': rootIds,
        'modalities': modalities,
        'min_bytes': minBytes,
        'max_bytes': maxBytes,
        'modified_after_epoch': modifiedAfterEpoch,
        'limit': limit,
        'offset': offset,
      };
}

class RichSearchHitDto {
  const RichSearchHitDto({
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    this.sizeBytes = 0,
    this.mtimeMs = 0,
    this.snippet,
    this.matchedTimestampMs,
    this.matchedPageNumber,
    this.matchReason = '',
    required this.score,
  });

  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final int sizeBytes;
  final int mtimeMs;
  final String? snippet;
  final int? matchedTimestampMs;
  final int? matchedPageNumber;
  final String matchReason;
  final double score;

  factory RichSearchHitDto.fromJson(Map<String, dynamic> json) =>
      RichSearchHitDto(
        fileId: json['file_id'] as int,
        displayName: json['display_name'] as String,
        relPath: json['rel_path'] as String,
        rootId: json['root_id'] as String,
        ext: json['ext'] as String,
        sizeBytes: json['size_bytes'] as int? ?? 0,
        mtimeMs: json['mtime_ms'] as int? ?? 0,
        snippet: json['snippet'] as String?,
        matchedTimestampMs: json['matched_timestamp_ms'] as int?,
        matchedPageNumber: json['matched_page_number'] as int?,
        matchReason: json['match_reason'] as String? ?? '',
        score: (json['score'] as num).toDouble(),
      );
}

class SearchPageDto {
  const SearchPageDto({
    required this.hits,
    required this.totalHits,
    this.facets = const SearchFacetsDto(),
    this.cancelled = false,
  });

  final List<RichSearchHitDto> hits;
  final int totalHits;
  final SearchFacetsDto facets;
  final bool cancelled;

  factory SearchPageDto.fromJson(Map<String, dynamic> json) => SearchPageDto(
        hits: (json['hits'] as List<dynamic>)
            .map((e) => RichSearchHitDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        totalHits: json['total_hits'] as int,
        facets: SearchFacetsDto.fromJson(
          json['facets'] as Map<String, dynamic>,
        ),
        cancelled: json['cancelled'] as bool? ?? false,
      );
}

class RootUsageDto {
  const RootUsageDto({
    required this.rootId,
    required this.fileCount,
    required this.totalBytes,
  });

  final String rootId;
  final int fileCount;
  final int totalBytes;

  factory RootUsageDto.fromJson(Map<String, dynamic> json) => RootUsageDto(
        rootId: json['root_id'] as String,
        fileCount: json['file_count'] as int,
        totalBytes: json['total_bytes'] as int,
      );
}

class ExtensionUsageDto {
  const ExtensionUsageDto({
    required this.ext,
    required this.fileCount,
    required this.totalBytes,
  });

  final String ext;
  final int fileCount;
  final int totalBytes;

  factory ExtensionUsageDto.fromJson(Map<String, dynamic> json) =>
      ExtensionUsageDto(
        ext: json['ext'] as String,
        fileCount: json['file_count'] as int,
        totalBytes: json['total_bytes'] as int,
      );
}

class StorageSummaryDto {
  const StorageSummaryDto({
    required this.totalActiveFiles,
    required this.totalBytes,
    required this.offlineOrMissingFiles,
    required this.reclaimableDuplicateBytes,
    this.byRoot = const [],
    this.byExtension = const [],
  });

  final int totalActiveFiles;
  final int totalBytes;
  final int offlineOrMissingFiles;
  final int reclaimableDuplicateBytes;
  final List<RootUsageDto> byRoot;
  final List<ExtensionUsageDto> byExtension;

  factory StorageSummaryDto.fromJson(Map<String, dynamic> json) =>
      StorageSummaryDto(
        totalActiveFiles: json['total_active_files'] as int,
        totalBytes: json['total_bytes'] as int,
        offlineOrMissingFiles: json['offline_or_missing_files'] as int,
        reclaimableDuplicateBytes: json['reclaimable_duplicate_bytes'] as int,
        byRoot: (json['by_root'] as List<dynamic>? ?? const [])
            .map((e) => RootUsageDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        byExtension: (json['by_extension'] as List<dynamic>? ?? const [])
            .map((e) => ExtensionUsageDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

class CleanupRecDto {
  const CleanupRecDto({
    required this.kind,
    required this.fileIds,
    required this.estimatedReclaimBytes,
    required this.reason,
    required this.requiresApproval,
    required this.dryRun,
  });

  final String kind;
  final List<int> fileIds;
  final int estimatedReclaimBytes;
  final String reason;
  final bool requiresApproval;
  final bool dryRun;

  factory CleanupRecDto.fromJson(Map<String, dynamic> json) => CleanupRecDto(
        kind: json['kind'] as String,
        fileIds: (json['file_ids'] as List<dynamic>).cast<int>(),
        estimatedReclaimBytes: json['estimated_reclaim_bytes'] as int,
        reason: json['reason'] as String,
        requiresApproval: json['requires_approval'] as bool,
        dryRun: json['dry_run'] as bool,
      );
}

class FormatSupportDto {
  const FormatSupportDto({required this.formatId, required this.currentTier});

  final String formatId;
  final String currentTier;

  factory FormatSupportDto.fromJson(Map<String, dynamic> json) =>
      FormatSupportDto(
        formatId: json['format_id'] as String,
        currentTier: json['current_tier'] as String,
      );
}

class FormatFidelityDto {
  const FormatFidelityDto({
    required this.formatId,
    required this.currentTier,
    required this.targetTier,
    required this.note,
  });

  final String formatId;
  final String currentTier;
  final String targetTier;
  final String note;

  factory FormatFidelityDto.fromJson(Map<String, dynamic> json) =>
      FormatFidelityDto(
        formatId: json['format_id'] as String,
        currentTier: json['current_tier'] as String,
        targetTier: json['target_tier'] as String,
        note: json['note'] as String,
      );
}

class RecoveryDraftDto {
  const RecoveryDraftDto({
    required this.sessionId,
    required this.relPath,
    required this.byteLen,
    required this.baseMtimeMs,
  });

  final String sessionId;
  final String relPath;
  final int byteLen;
  final int baseMtimeMs;

  factory RecoveryDraftDto.fromJson(Map<String, dynamic> json) =>
      RecoveryDraftDto(
        sessionId: json['session_id'] as String,
        relPath: json['rel_path'] as String,
        byteLen: json['byte_len'] as int,
        baseMtimeMs: json['base_mtime_ms'] as int,
      );
}

class RecoveryResultDto {
  const RecoveryResultDto({
    required this.session,
    required this.externalChangedSinceOpen,
  });

  final EditSessionDto session;
  final bool externalChangedSinceOpen;

  factory RecoveryResultDto.fromJson(Map<String, dynamic> json) =>
      RecoveryResultDto(
        session: EditSessionDto.fromJson(
          json['session'] as Map<String, dynamic>,
        ),
        externalChangedSinceOpen:
            json['external_changed_since_open'] as bool? ?? false,
      );
}

class EditSessionDto {
  const EditSessionDto({
    required this.sessionId,
    required this.relPath,
    this.state = 'active',
    required this.isDirty,
    required this.canUndo,
    required this.canRedo,
    required this.content,
  });

  final String sessionId;
  final String relPath;
  final String state;
  final bool isDirty;
  final bool canUndo;
  final bool canRedo;
  final String content;

  factory EditSessionDto.fromJson(Map<String, dynamic> json) => EditSessionDto(
        sessionId: json['session_id'] as String,
        relPath: json['rel_path'] as String,
        state: json['state'] as String? ?? 'active',
        isDirty: json['is_dirty'] as bool,
        canUndo: json['can_undo'] as bool,
        canRedo: json['can_redo'] as bool,
        content: json['content'] as String,
      );
}

class FileOpDto {
  const FileOpDto({
    required this.kind,
    required this.fromRel,
    required this.toRel,
    required this.sizeBytes,
  });

  final String kind;
  final String fromRel;
  final String toRel;
  final int sizeBytes;

  factory FileOpDto.fromJson(Map<String, dynamic> json) => FileOpDto(
        kind: json['kind'] as String,
        fromRel: json['from_rel'] as String,
        toRel: json['to_rel'] as String,
        sizeBytes: json['size_bytes'] as int,
      );

  Map<String, dynamic> toJson() => {
        'kind': kind,
        'from_rel': fromRel,
        'to_rel': toRel,
        'size_bytes': sizeBytes,
      };
}

/// Honest local Ollama loopback runtime health snapshot (`Subphase 5.1.1`).
class LocalAiHealthDto {
  const LocalAiHealthDto({
    required this.endpoint,
    required this.available,
    this.models = const [],
    this.defaultModel,
    this.outboundNetworkUsed = false,
    required this.statusMessage,
  });

  final String endpoint;
  final bool available;
  final List<String> models;
  final String? defaultModel;
  final bool outboundNetworkUsed;
  final String statusMessage;

  factory LocalAiHealthDto.fromJson(Map<String, dynamic> json) =>
      LocalAiHealthDto(
        endpoint: json['endpoint'] as String? ?? 'http://127.0.0.1:11434',
        available: json['available'] as bool? ?? false,
        models: (json['models'] as List<dynamic>? ?? const []).cast<String>(),
        defaultModel: json['default_model'] as String?,
        outboundNetworkUsed: json['outbound_network_used'] as bool? ?? false,
        statusMessage: json['status_message'] as String? ?? '',
      );
}

class RagCitationDto {
  const RagCitationDto({
    this.marker = '',
    required this.fileId,
    required this.displayName,
    this.rootId = '',
    this.relPath = '',
    this.ext = '',
    required this.spanSummary,
    this.page,
    this.excerpt = '',
    this.confidence = 0.0,
    required this.verified,
  });

  final String marker;
  final int fileId;
  final String displayName;
  final String rootId;
  final String relPath;
  final String ext;
  final String spanSummary;
  final int? page;
  final String excerpt;
  final double confidence;
  final bool verified;

  factory RagCitationDto.fromJson(Map<String, dynamic> json) => RagCitationDto(
        marker: json['marker'] as String? ?? '',
        fileId: json['file_id'] as int,
        displayName: json['display_name'] as String,
        rootId: json['root_id'] as String? ?? '',
        relPath: json['rel_path'] as String? ?? '',
        ext: json['ext'] as String? ?? '',
        spanSummary: json['span_summary'] as String? ?? '',
        page: json['page'] as int?,
        excerpt: json['excerpt'] as String? ?? '',
        confidence: (json['confidence'] as num?)?.toDouble() ?? 0.0,
        verified: json['verified'] as bool? ?? false,
      );
}

class RagAnswerDto {
  const RagAnswerDto({
    required this.answer,
    required this.modelId,
    required this.outboundNetworkUsed,
    this.citations = const [],
    this.rejectedMarkers = const [],
    this.injectionWarnings = const [],
    this.hasUngroundedClaims = false,
    this.retrievedSourceCount = 0,
  });

  final String answer;
  final String modelId;
  final bool outboundNetworkUsed;
  final List<RagCitationDto> citations;
  final List<String> rejectedMarkers;
  final List<String> injectionWarnings;
  final bool hasUngroundedClaims;
  final int retrievedSourceCount;

  factory RagAnswerDto.fromJson(Map<String, dynamic> json) => RagAnswerDto(
        answer: json['answer'] as String,
        modelId: json['model_id'] as String,
        outboundNetworkUsed: json['outbound_network_used'] as bool? ?? false,
        citations: (json['citations'] as List<dynamic>? ?? const [])
            .map((e) => RagCitationDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        rejectedMarkers:
            (json['rejected_markers'] as List<dynamic>? ?? const [])
                .cast<String>(),
        injectionWarnings:
            (json['injection_warnings'] as List<dynamic>? ?? const [])
                .cast<String>(),
        hasUngroundedClaims: json['has_ungrounded_claims'] as bool? ?? false,
        retrievedSourceCount: json['retrieved_source_count'] as int? ?? 0,
      );
}

class RelatedFileDto {
  const RelatedFileDto({
    required this.fileId,
    required this.sharedEntityCount,
    required this.maxConfidence,
  });

  final int fileId;
  final int sharedEntityCount;
  final double maxConfidence;

  factory RelatedFileDto.fromJson(Map<String, dynamic> json) => RelatedFileDto(
        fileId: json['file_id'] as int,
        sharedEntityCount: json['shared_entity_count'] as int,
        maxConfidence: (json['max_confidence'] as num).toDouble(),
      );
}

/// 2D spatial Knowledge Graph node (`Subphase 5.2.1`).
class GraphNodeDto {
  const GraphNodeDto({
    required this.id,
    required this.fileId,
    required this.label,
    required this.modality,
    required this.cluster,
    this.rootId = '',
    this.relPath = '',
    this.ext = '',
    this.sizeBytes = 0,
  });

  final String id;
  final int fileId;
  final String label;
  final String modality; // document, image, video, audio, other
  final String cluster;
  final String rootId;
  final String relPath;
  final String ext;
  final int sizeBytes;

  factory GraphNodeDto.fromJson(Map<String, dynamic> json) => GraphNodeDto(
        id: json['id'] as String,
        fileId: json['file_id'] as int,
        label: json['label'] as String,
        modality: json['modality'] as String? ?? 'other',
        cluster: json['cluster'] as String? ?? '',
        rootId: json['root_id'] as String? ?? '',
        relPath: json['rel_path'] as String? ?? '',
        ext: json['ext'] as String? ?? '',
        sizeBytes: json['size_bytes'] as int? ?? 0,
      );
}

/// Weighted edge inside [KnowledgeGraphSubgraphDto] (`Subphase 5.2.1`).
class GraphEdgeDto {
  const GraphEdgeDto({
    required this.source,
    required this.target,
    required this.weight,
    required this.reason,
  });

  final String source;
  final String target;
  final double weight;
  final String reason;

  factory GraphEdgeDto.fromJson(Map<String, dynamic> json) => GraphEdgeDto(
        source: json['source'] as String,
        target: json['target'] as String,
        weight: (json['weight'] as num?)?.toDouble() ?? 0.5,
        reason: json['reason'] as String? ?? '',
      );
}

/// Subgraph snapshot returned by `getKnowledgeGraphSubgraph` (`Subphase 5.2.1`).
class KnowledgeGraphSubgraphDto {
  const KnowledgeGraphSubgraphDto({
    this.centerFileId,
    this.nodes = const [],
    this.edges = const [],
  });

  final String? centerFileId;
  final List<GraphNodeDto> nodes;
  final List<GraphEdgeDto> edges;

  factory KnowledgeGraphSubgraphDto.fromJson(Map<String, dynamic> json) =>
      KnowledgeGraphSubgraphDto(
        centerFileId: json['center_file_id'] as String?,
        nodes: (json['nodes'] as List<dynamic>? ?? const [])
            .map((e) => GraphNodeDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        edges: (json['edges'] as List<dynamic>? ?? const [])
            .map((e) => GraphEdgeDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

/// Ambient Smart Lens bucket returned by `listSmartLenses` (`Subphase 6.1.1`).
class SmartLensBucketDto {
  const SmartLensBucketDto({
    required this.id,
    required this.title,
    required this.description,
    required this.fileCount,
    required this.totalBytes,
    this.files = const [],
  });

  final String id;
  final String title;
  final String description;
  final int fileCount;
  final int totalBytes;
  final List<FileRef> files;

  factory SmartLensBucketDto.fromJson(Map<String, dynamic> json) =>
      SmartLensBucketDto(
        id: json['id'] as String,
        title: json['title'] as String,
        description: json['description'] as String? ?? '',
        fileCount: json['file_count'] as int? ?? 0,
        totalBytes: json['total_bytes'] as int? ?? 0,
        files: (json['files'] as List<dynamic>? ?? const [])
            .map((e) => FileRef.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

/// Visual folder summary for Gallery Folders Grid (`Subphase 7.2.1`).
class FolderSummaryDto {
  const FolderSummaryDto({
    required this.rootId,
    required this.relPath,
    required this.name,
    required this.itemCount,
    required this.totalBytes,
    this.coverFileId,
    this.previewFileIds = const [],
    this.latestMtimeMs = 0,
  });

  final String rootId;
  final String relPath;
  final String name;
  final int itemCount;
  final int totalBytes;
  final int? coverFileId;
  final List<int> previewFileIds;
  final int latestMtimeMs;

  factory FolderSummaryDto.fromJson(Map<String, dynamic> json) =>
      FolderSummaryDto(
        rootId: json['root_id'] as String,
        relPath: json['rel_path'] as String? ?? '',
        name: json['name'] as String,
        itemCount: json['item_count'] as int? ?? 0,
        totalBytes: json['total_bytes'] as int? ?? 0,
        coverFileId: json['cover_file_id'] as int?,
        previewFileIds: (json['preview_file_ids'] as List<dynamic>? ?? const [])
            .map((e) => e as int)
            .toList(growable: false),
        latestMtimeMs: json['latest_mtime_ms'] as int? ?? 0,
      );
}

/// Opt-in local multimodal AI model pack descriptor (`Subphase 6.2.1` expanded).
class ModelPackDto {
  const ModelPackDto({
    required this.id,
    required this.displayName,
    required this.description,
    this.models = const [],
    required this.licenseSpdx,
    required this.estimatedBytes,
    required this.minRamBytes,
    this.targetShards = const [],
    required this.installed,
    required this.checksumPresent,
    this.checksumVerified = false,
    required this.status,
    this.verificationDetail = '',
    required this.packDir,
  });

  final String id;
  final String displayName;
  final String description;
  final List<String> models;
  final String licenseSpdx;
  final int estimatedBytes;
  final int minRamBytes;
  final List<String> targetShards;
  final bool installed;
  final bool checksumPresent;
  final bool checksumVerified;
  final String status;
  final String verificationDetail;
  final String packDir;

  factory ModelPackDto.fromJson(Map<String, dynamic> json) => ModelPackDto(
        id: json['id'] as String,
        displayName: json['display_name'] as String,
        description: json['description'] as String? ?? '',
        models: (json['models'] as List<dynamic>? ?? const [])
            .map((e) => e as String)
            .toList(growable: false),
        licenseSpdx: json['license_spdx'] as String? ?? '',
        estimatedBytes: json['estimated_bytes'] as int? ?? 0,
        minRamBytes: json['min_ram_bytes'] as int? ?? 0,
        targetShards: (json['target_shards'] as List<dynamic>? ?? const [])
            .map((e) => e as String)
            .toList(growable: false),
        installed: json['installed'] as bool? ?? false,
        checksumPresent: json['checksum_present'] as bool? ?? false,
        checksumVerified: json['checksum_verified'] as bool? ?? false,
        status: json['status'] as String? ?? 'not_installed',
        verificationDetail: json['verification_detail'] as String? ?? '',
        packDir: json['pack_dir'] as String? ?? '',
      );
}

/// Multi-shard `NXV1` vector counts, calibrated `min_score` thresholds & CLI status (`Subphase 6.2.1` expanded).
class MultimodalIndexStatusSummaryDto {
  const MultimodalIndexStatusSummaryDto({
    required this.vectorsDir,
    required this.textVectors,
    required this.visualVectors,
    required this.audioVectors,
    required this.textMinScore,
    required this.visualMinScore,
    required this.audioMinScore,
    required this.tesseractAvailable,
    required this.whisperAvailable,
  });

  final String vectorsDir;
  final int textVectors;
  final int visualVectors;
  final int audioVectors;
  final double textMinScore;
  final double visualMinScore;
  final double audioMinScore;
  final bool tesseractAvailable;
  final bool whisperAvailable;

  factory MultimodalIndexStatusSummaryDto.fromJson(Map<String, dynamic> json) =>
      MultimodalIndexStatusSummaryDto(
        vectorsDir: json['vectors_dir'] as String? ?? '',
        textVectors: json['text_vectors'] as int? ?? 0,
        visualVectors: json['visual_vectors'] as int? ?? 0,
        audioVectors: json['audio_vectors'] as int? ?? 0,
        textMinScore: (json['text_min_score'] as num? ?? 0.28).toDouble(),
        visualMinScore: (json['visual_min_score'] as num? ?? 0.22).toDouble(),
        audioMinScore: (json['audio_min_score'] as num? ?? 0.24).toDouble(),
        tesseractAvailable: json['tesseract_available'] as bool? ?? false,
        whisperAvailable: json['whisper_available'] as bool? ?? false,
      );
}

/// Status & copyable client config for the consent-gated local MCP server (`Subphase 6.3.2`).
class McpStatusDto {
  const McpStatusDto({
    required this.enabled,
    required this.bindAddr,
    this.allowedRoots = const [],
    required this.configSnippetJson,
    this.tools = const [],
  });

  final bool enabled;
  final String bindAddr;
  final List<String> allowedRoots;
  final String configSnippetJson;
  final List<String> tools;

  factory McpStatusDto.fromJson(Map<String, dynamic> json) => McpStatusDto(
        enabled: json['enabled'] as bool? ?? false,
        bindAddr: json['bind_addr'] as String? ?? '127.0.0.1:47470',
        allowedRoots: (json['allowed_roots'] as List<dynamic>? ?? const [])
            .map((e) => e as String)
            .toList(growable: false),
        configSnippetJson: json['config_snippet_json'] as String? ?? '{}',
        tools: (json['tools'] as List<dynamic>? ?? const [])
            .map((e) => e as String)
            .toList(growable: false),
      );
}

/// Local document expiry/renewal/action-date finding (`Subphase 6.2.2`).
class ExpiryFindingDto {
  const ExpiryFindingDto({
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    required this.category,
    required this.dateIso,
    required this.excerpt,
    this.detectedAtMs = 0,
  });

  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final String category;
  final String dateIso;
  final String excerpt;
  final int detectedAtMs;

  factory ExpiryFindingDto.fromJson(Map<String, dynamic> json) =>
      ExpiryFindingDto(
        fileId: json['file_id'] as int,
        displayName: json['display_name'] as String,
        relPath: json['rel_path'] as String,
        rootId: json['root_id'] as String,
        ext: json['ext'] as String,
        category: json['category'] as String,
        dateIso: json['date_iso'] as String,
        excerpt: json['excerpt'] as String? ?? '',
        detectedAtMs: json['detected_at_ms'] as int? ?? 0,
      );
}

/// Honest local OCR/STT tool availability & adaptive resource policy status (`Subphase 6.2.1`).
class MultimodalIndexStatusDto {
  const MultimodalIndexStatusDto({
    required this.tesseractAvailable,
    required this.whisperAvailable,
    required this.policyDecision,
    required this.maxWorkers,
    this.throttleReason,
  });

  final bool tesseractAvailable;
  final bool whisperAvailable;
  final String policyDecision;
  final int maxWorkers;
  final String? throttleReason;

  factory MultimodalIndexStatusDto.fromJson(Map<String, dynamic> json) =>
      MultimodalIndexStatusDto(
        tesseractAvailable: json['tesseract_available'] as bool? ?? false,
        whisperAvailable: json['whisper_available'] as bool? ?? false,
        policyDecision: json['policy_decision'] as String? ?? 'normal',
        maxWorkers: json['max_workers'] as int? ?? 1,
        throttleReason: json['throttle_reason'] as String?,
      );
}

/// Summary of policy-governed local OCR or speech transcription (`Subphase 6.2.1`).
class MultimodalIndexResultDto {
  const MultimodalIndexResultDto({
    required this.fileId,
    required this.modality,
    required this.chunksIndexed,
    required this.engineUsed,
    this.throttleReason,
    required this.status,
  });

  final int fileId;
  final String modality;
  final int chunksIndexed;
  final String engineUsed;
  final String? throttleReason;
  final String status;

  factory MultimodalIndexResultDto.fromJson(Map<String, dynamic> json) =>
      MultimodalIndexResultDto(
        fileId: json['file_id'] as int,
        modality: json['modality'] as String,
        chunksIndexed: json['chunks_indexed'] as int? ?? 0,
        engineUsed: json['engine_used'] as String,
        throttleReason: json['throttle_reason'] as String?,
        status: json['status'] as String,
      );
}

/// Parsed plain-English virtual view specification (`Subphase 6.1.2`).
class ParsedVirtualViewDto {
  const ParsedVirtualViewDto({
    required this.originalPrompt,
    required this.query,
    this.ext,
    this.modalities = const [],
    this.minBytes,
    this.maxBytes,
    this.modifiedAfterDays,
    this.tag,
    required this.summary,
  });

  final String originalPrompt;
  final String query;
  final String? ext;
  final List<String> modalities;
  final int? minBytes;
  final int? maxBytes;
  final int? modifiedAfterDays;
  final String? tag;
  final String summary;

  factory ParsedVirtualViewDto.fromJson(Map<String, dynamic> json) =>
      ParsedVirtualViewDto(
        originalPrompt: json['original_prompt'] as String? ?? '',
        query: json['query'] as String? ?? '',
        ext: json['ext'] as String?,
        modalities:
            (json['modalities'] as List<dynamic>? ?? const []).cast<String>(),
        minBytes: json['min_bytes'] as int?,
        maxBytes: json['max_bytes'] as int?,
        modifiedAfterDays: json['modified_after_days'] as int?,
        tag: json['tag'] as String?,
        summary: json['summary'] as String? ?? '',
      );
}

class RecommendationDto {
  const RecommendationDto({
    required this.fileId,
    required this.score,
    required this.reasons,
  });

  final int fileId;
  final double score;
  final List<String> reasons;

  factory RecommendationDto.fromJson(Map<String, dynamic> json) =>
      RecommendationDto(
        fileId: json['file_id'] as int,
        score: (json['score'] as num).toDouble(),
        reasons: (json['reasons'] as List<dynamic>)
            .map((e) => e as String)
            .toList(growable: false),
      );
}

class OrganizationPlanItemDto {
  const OrganizationPlanItemDto({
    required this.fileId,
    required this.tag,
    required this.confidence,
    required this.reason,
    required this.source,
    required this.alreadyAttached,
    required this.requiresApproval,
    required this.dryRun,
  });

  final int fileId;
  final String tag;
  final double confidence;
  final String reason;
  final String source;
  final bool alreadyAttached;
  final bool requiresApproval;
  final bool dryRun;

  factory OrganizationPlanItemDto.fromJson(Map<String, dynamic> json) =>
      OrganizationPlanItemDto(
        fileId: json['file_id'] as int,
        tag: json['tag'] as String,
        confidence: (json['confidence'] as num).toDouble(),
        reason: json['reason'] as String,
        source: json['source'] as String,
        alreadyAttached: json['already_attached'] as bool? ?? false,
        requiresApproval: json['requires_approval'] as bool? ?? true,
        dryRun: json['dry_run'] as bool? ?? true,
      );
}

class SyncStatusDto {
  const SyncStatusDto({
    required this.configured,
    required this.connected,
    required this.statusMessage,
  });

  final bool configured;
  final bool connected;
  final String statusMessage;

  factory SyncStatusDto.fromJson(Map<String, dynamic> json) => SyncStatusDto(
        configured: json['configured'] as bool,
        connected: json['connected'] as bool,
        statusMessage: json['status_message'] as String,
      );
}

class CollectionDto {
  const CollectionDto({
    required this.id,
    required this.name,
    required this.kind,
    this.ruleJson,
    this.createdAtMs = 0,
  });

  final String id;
  final String name;
  final String kind; // 'manual' or 'smart'
  final String? ruleJson;
  final int createdAtMs;

  factory CollectionDto.fromJson(Map<String, dynamic> json) => CollectionDto(
        id: json['id'] as String,
        name: json['name'] as String,
        kind: json['kind'] as String? ?? 'manual',
        ruleJson: json['rule_json'] as String?,
        createdAtMs: json['created_at_ms'] as int? ?? 0,
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'kind': kind,
        'rule_json': ruleJson,
        'created_at_ms': createdAtMs,
      };
}

class DuplicateGroupDto {
  const DuplicateGroupDto({
    required this.digestHex,
    required this.fileIds,
    required this.reclaimableBytes,
  });

  final String digestHex;
  final List<int> fileIds;
  final int reclaimableBytes;

  factory DuplicateGroupDto.fromJson(Map<String, dynamic> json) {
    final rawFiles = json['files'] as List<dynamic>?;
    final rawIds = json['file_ids'] as List<dynamic>?;
    final ids = rawFiles != null
        ? rawFiles
            .map((e) => (e as Map<String, dynamic>)['id'] as int)
            .toList(growable: false)
        : (rawIds ?? const <dynamic>[])
            .map((e) => e as int)
            .toList(growable: false);
    return DuplicateGroupDto(
      digestHex: json['digest_hex'] as String,
      fileIds: ids,
      reclaimableBytes: json['reclaimable_bytes'] as int,
    );
  }
}

class AuditDto {
  const AuditDto({
    required this.id,
    required this.actor,
    required this.action,
    this.target,
    required this.outcome,
    required this.createdAtMs,
  });

  final int id;
  final String actor;
  final String action;
  final String? target;
  final String outcome;
  final int createdAtMs;

  factory AuditDto.fromJson(Map<String, dynamic> json) => AuditDto(
        id: json['id'] as int,
        actor: json['actor'] as String,
        action: json['action'] as String,
        target: json['target'] as String?,
        outcome: json['outcome'] as String,
        createdAtMs: json['created_at_ms'] as int,
      );
}

class WorkflowActionInfoDto {
  const WorkflowActionInfoDto({
    required this.id,
    required this.description,
    required this.requiresApproval,
  });

  final String id;
  final String description;
  final bool requiresApproval;

  factory WorkflowActionInfoDto.fromJson(Map<String, dynamic> json) =>
      WorkflowActionInfoDto(
        id: json['id'] as String,
        description: json['description'] as String,
        requiresApproval: json['requires_approval'] as bool,
      );
}

class WorkflowPreviewDto {
  const WorkflowPreviewDto({
    required this.ruleId,
    required this.fileId,
    required this.action,
    required this.outcome,
    required this.detail,
  });

  final String ruleId;
  final int fileId;
  final String action;
  final String outcome;
  final String detail;

  factory WorkflowPreviewDto.fromJson(Map<String, dynamic> json) =>
      WorkflowPreviewDto(
        ruleId: json['rule_id'] as String,
        fileId: json['file_id'] as int,
        action: json['action'] as String,
        outcome: json['outcome'] as String,
        detail: json['detail'] as String,
      );
}

class SecurityPostureDto {
  const SecurityPostureDto({
    required this.sqliteAtRestEncrypted,
    required this.osKeystoreAvailable,
    required this.activeConsentGrants,
    required this.offlineFirstEnforced,
    required this.untrustedFirewallActive,
    required this.e2eSyncConfigured,
    required this.summaryNote,
  });

  final bool sqliteAtRestEncrypted;
  final bool osKeystoreAvailable;
  final int activeConsentGrants;
  final bool offlineFirstEnforced;
  final bool untrustedFirewallActive;
  final bool e2eSyncConfigured;
  final String summaryNote;

  factory SecurityPostureDto.fromJson(Map<String, dynamic> json) =>
      SecurityPostureDto(
        sqliteAtRestEncrypted: json['sqlite_at_rest_encrypted'] as bool,
        osKeystoreAvailable: json['os_keystore_available'] as bool,
        activeConsentGrants: json['active_consent_grants'] as int,
        offlineFirstEnforced: json['offline_first_enforced'] as bool,
        untrustedFirewallActive: json['untrusted_firewall_active'] as bool,
        e2eSyncConfigured: json['e2e_sync_configured'] as bool,
        summaryNote: json['summary_note'] as String,
      );
}

class ConsentGrantDto {
  const ConsentGrantDto({
    required this.id,
    required this.provider,
    required this.scope,
    required this.grantedAtMs,
    this.revokedAtMs,
  });

  final String id;
  final String provider;
  final String scope;
  final int grantedAtMs;
  final int? revokedAtMs;

  bool get isActive => revokedAtMs == null;

  factory ConsentGrantDto.fromJson(Map<String, dynamic> json) =>
      ConsentGrantDto(
        id: json['id'] as String,
        provider: json['provider'] as String,
        scope: json['scope'] as String,
        grantedAtMs: json['granted_at_ms'] as int,
        revokedAtMs: json['revoked_at_ms'] as int?,
      );
}

/// Detected local or removable storage volume descriptor (`EngineSession::list_volumes`).
class VolumeDto {
  const VolumeDto({
    required this.id,
    required this.label,
    required this.mountPath,
    required this.kind,
    required this.access,
    required this.available,
    required this.isRemovable,
    this.freeBytes,
    this.totalBytes,
  });

  final String id;
  final String label;
  final String mountPath;
  final String kind;
  final String access;
  final bool available;
  final bool isRemovable;
  final int? freeBytes;
  final int? totalBytes;

  factory VolumeDto.fromJson(Map<String, dynamic> json) => VolumeDto(
        id: json['id'] as String,
        label: json['label'] as String,
        mountPath: json['mount_path'] as String,
        kind: json['kind'] as String,
        access: json['access'] as String,
        available: json['available'] as bool,
        isRemovable: json['is_removable'] as bool,
        freeBytes: json['free_bytes'] as int?,
        totalBytes: json['total_bytes'] as int?,
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'label': label,
        'mount_path': mountPath,
        'kind': kind,
        'access': access,
        'available': available,
        'is_removable': isRemovable,
        'free_bytes': freeBytes,
        'total_bytes': totalBytes,
      };
}

/// Thumbnail cache descriptor returned by `getOrGenerateThumbnail` (`Subphase 3.1.1`).
class ThumbnailDto {
  const ThumbnailDto({
    required this.fileId,
    required this.cacheKey,
    required this.cachePath,
    required this.sourcePath,
    required this.kind,
    required this.ext,
    required this.maxPx,
    this.width,
    this.height,
    this.durationMs,
    this.note,
  });

  final int fileId;
  final String cacheKey;
  final String cachePath;
  final String sourcePath;
  final String kind;
  final String ext;
  final int maxPx;
  final int? width;
  final int? height;
  final int? durationMs;
  final String? note;

  bool get isCached => kind == 'cached';
  bool get isImageSource => kind == 'image_source';
  bool get isPdfClientRender => kind == 'pdf_client_render';
  bool get isVideoPoster => kind == 'video_metadata_poster';

  /// Canonical local image path to render for this descriptor.
  ///
  /// Uses `cachePath` only when Rust verified `kind == 'cached'`, and
  /// `sourcePath` when `kind == 'image_source'`. Returns `null` for posters or
  /// unavailable entries so widgets never attempt to open a non-existent cache slot.
  String? get resolvedDisplayPath {
    if (isCached && cachePath.isNotEmpty) return cachePath;
    if (isImageSource && sourcePath.isNotEmpty) return sourcePath;
    return null;
  }

  factory ThumbnailDto.fromJson(Map<String, dynamic> json) => ThumbnailDto(
        fileId: json['file_id'] as int,
        cacheKey: json['cache_key'] as String,
        cachePath: json['cache_path'] as String,
        sourcePath: json['source_path'] as String,
        kind: json['kind'] as String,
        ext: json['ext'] as String,
        maxPx: json['max_px'] as int,
        width: json['width'] as int?,
        height: json['height'] as int?,
        durationMs: json['duration_ms'] as int?,
        note: json['note'] as String?,
      );
}

/// Chronological media item returned inside a [MediaTimelineBucketDto] (`Subphase 3.2.1`).
class MediaTimelineItemDto {
  const MediaTimelineItemDto({
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    required this.sizeBytes,
    required this.mtimeMs,
    this.width,
    this.height,
    this.durationMs,
    this.capturedAtMs,
    this.cameraMake,
    this.cameraModel,
    this.lensModel,
    this.gpsLat,
    this.gpsLon,
    this.orientation,
    this.dateSource = 'mtime',
  });

  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final int sizeBytes;
  final int mtimeMs;
  final int? width;
  final int? height;
  final int? durationMs;
  final int? capturedAtMs;
  final String? cameraMake;
  final String? cameraModel;
  final String? lensModel;
  final double? gpsLat;
  final double? gpsLon;
  final int? orientation;
  final String dateSource;

  int get effectiveDateMs => capturedAtMs ?? mtimeMs;
  bool get hasGps => gpsLat != null && gpsLon != null;
  bool get hasExif =>
      capturedAtMs != null || cameraModel != null || lensModel != null || hasGps;

  bool get isLandscape => width != null && height != null && width! > height!;
  bool get isPortrait => width != null && height != null && height! > width!;
  bool get isSquare => width != null && height != null && width! == height!;
  int get maxDim => (width ?? 0) > (height ?? 0) ? (width ?? 0) : (height ?? 0);

  RichSearchHitDto toSearchHit() => RichSearchHitDto(
        fileId: fileId,
        displayName: displayName,
        relPath: relPath,
        rootId: rootId,
        ext: ext,
        sizeBytes: sizeBytes,
        mtimeMs: mtimeMs,
        score: 1.0,
      );

  factory MediaTimelineItemDto.fromJson(Map<String, dynamic> json) =>
      MediaTimelineItemDto(
        fileId: json['file_id'] as int,
        displayName: json['display_name'] as String,
        relPath: json['rel_path'] as String,
        rootId: json['root_id'] as String,
        ext: json['ext'] as String,
        sizeBytes: json['size_bytes'] as int,
        mtimeMs: json['mtime_ms'] as int,
        width: json['width'] as int?,
        height: json['height'] as int?,
        durationMs: json['duration_ms'] as int?,
        capturedAtMs: json['captured_at_ms'] as int?,
        cameraMake: json['camera_make'] as String?,
        cameraModel: json['camera_model'] as String?,
        lensModel: json['lens_model'] as String?,
        gpsLat: (json['gps_lat'] as num?)?.toDouble(),
        gpsLon: (json['gps_lon'] as num?)?.toDouble(),
        orientation: json['orientation'] as int?,
        dateSource: json['date_source'] as String? ?? 'mtime',
      );
}

/// Monthly `YYYY-MM` media timeline bucket (`Subphase 3.2.1`).
class MediaTimelineBucketDto {
  const MediaTimelineBucketDto({
    required this.monthKey,
    required this.items,
  });

  final String monthKey;
  final List<MediaTimelineItemDto> items;

  factory MediaTimelineBucketDto.fromJson(Map<String, dynamic> json) =>
      MediaTimelineBucketDto(
        monthKey: json['month_key'] as String,
        items: (json['items'] as List<dynamic>)
            .map((e) => MediaTimelineItemDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

/// Timestamped video scene boundary (`Subphase 3.2.2`).
class SceneBoundaryDto {
  const SceneBoundaryDto({required this.startMs, required this.endMs});

  final int startMs;
  final int endMs;

  factory SceneBoundaryDto.fromJson(Map<String, dynamic> json) =>
      SceneBoundaryDto(
        startMs: json['start_ms'] as int,
        endMs: json['end_ms'] as int,
      );
}

/// Audio/video intelligence metadata returned by `getMediaIntelligence` (`Subphase 3.2.2`).
class MediaIntelligenceDto {
  const MediaIntelligenceDto({
    required this.fileId,
    required this.ext,
    required this.mediaKind,
    this.durationMs,
    this.sampleRateHz,
    this.channels,
    this.waveformPeaks = const [],
    this.sceneBoundaries = const [],
    this.note,
  });

  final int fileId;
  final String ext;
  final String mediaKind;
  final int? durationMs;
  final int? sampleRateHz;
  final int? channels;
  final List<double> waveformPeaks;
  final List<SceneBoundaryDto> sceneBoundaries;
  final String? note;

  factory MediaIntelligenceDto.fromJson(Map<String, dynamic> json) =>
      MediaIntelligenceDto(
        fileId: json['file_id'] as int,
        ext: json['ext'] as String,
        mediaKind: json['media_kind'] as String,
        durationMs: json['duration_ms'] as int?,
        sampleRateHz: json['sample_rate_hz'] as int?,
        channels: json['channels'] as int?,
        waveformPeaks: (json['waveform_peaks'] as List<dynamic>? ?? const [])
            .map((e) => (e as num).toDouble())
            .toList(growable: false),
        sceneBoundaries: (json['scene_boundaries'] as List<dynamic>? ?? const [])
            .map((e) => SceneBoundaryDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        note: json['note'] as String?,
      );
}

/// Unified exact (SHA-256) or visual (`dHash`) duplicate cluster (`Subphase 4.1.1`).
class DuplicateClusterDto {
  const DuplicateClusterDto({
    required this.clusterId,
    required this.matchType,
    required this.reclaimableBytes,
    required this.files,
  });

  final String clusterId;
  final String matchType; // 'exact' or 'visual'
  final int reclaimableBytes;
  final List<FileRef> files;

  bool get isExact => matchType == 'exact';
  bool get isVisual => matchType == 'visual';

  factory DuplicateClusterDto.fromJson(Map<String, dynamic> json) =>
      DuplicateClusterDto(
        clusterId: json['cluster_id'] as String,
        matchType: json['match_type'] as String,
        reclaimableBytes: json['reclaimable_bytes'] as int,
        files: (json['files'] as List<dynamic>)
            .map((e) => FileRef.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

/// Execution mode for approval-gated cleanup (`Subphase 4.1.3`).
enum CleanupMode {
  recycleBin('recycle_bin'),
  permanentDelete('permanent_delete');

  const CleanupMode(this.wireValue);
  final String wireValue;
}

/// Per-file failure detail returned by `executeApprovedCleanup`.
class CleanupFailureDto {
  const CleanupFailureDto({required this.fileId, required this.reason});

  final String fileId;
  final String reason;

  factory CleanupFailureDto.fromJson(Map<String, dynamic> json) =>
      CleanupFailureDto(
        fileId: json['file_id'] as String,
        reason: json['reason'] as String,
      );
}

/// Outcome returned by `executeApprovedCleanup` (`Subphase 4.1.3`).
class CleanupResultDto {
  const CleanupResultDto({
    required this.mode,
    required this.removedFileIds,
    required this.reclaimedBytes,
    this.failed = const [],
    this.searchOutboxSynced = false,
  });

  final String mode;
  final List<int> removedFileIds;
  final int reclaimedBytes;
  final List<CleanupFailureDto> failed;
  final bool searchOutboxSynced;

  factory CleanupResultDto.fromJson(Map<String, dynamic> json) =>
      CleanupResultDto(
        mode: json['mode'] as String,
        removedFileIds: (json['removed_file_ids'] as List<dynamic>).cast<int>(),
        reclaimedBytes: json['reclaimed_bytes'] as int,
        failed: (json['failed'] as List<dynamic>? ?? const [])
            .map((e) => CleanupFailureDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        searchOutboxSynced: json['search_outbox_synced'] as bool? ?? false,
      );
}

/// Recoverable item inside the NEXUS Recycle Bin (`Subphase 8.1.2`).
class BinItemDto {
  const BinItemDto({
    required this.binId,
    required this.fileId,
    required this.rootId,
    required this.relPath,
    required this.displayName,
    required this.ext,
    required this.sizeBytes,
    required this.trashedAtMs,
    required this.trashPath,
    required this.existsOnDisk,
  });

  final String binId;
  final int fileId;
  final String rootId;
  final String relPath;
  final String displayName;
  final String ext;
  final int sizeBytes;
  final int trashedAtMs;
  final String trashPath;
  final bool existsOnDisk;

  factory BinItemDto.fromJson(Map<String, dynamic> json) => BinItemDto(
        binId: json['bin_id'] as String,
        fileId: json['file_id'] as int,
        rootId: json['root_id'] as String,
        relPath: json['rel_path'] as String,
        displayName: json['display_name'] as String,
        ext: json['ext'] as String? ?? '',
        sizeBytes: json['size_bytes'] as int? ?? 0,
        trashedAtMs: json['trashed_at_ms'] as int? ?? 0,
        trashPath: json['trash_path'] as String? ?? '',
        existsOnDisk: json['exists_on_disk'] as bool? ?? false,
      );
}

/// Outcome returned by `emptyBin` (`Subphase 8.1.2`).
class EmptyBinResultDto {
  const EmptyBinResultDto({
    required this.deletedCount,
    required this.reclaimedBytes,
    this.failedCount = 0,
  });

  final int deletedCount;
  final int reclaimedBytes;
  final int failedCount;

  factory EmptyBinResultDto.fromJson(Map<String, dynamic> json) =>
      EmptyBinResultDto(
        deletedCount: json['deleted_count'] as int? ?? 0,
        reclaimedBytes: json['reclaimed_bytes'] as int? ?? 0,
        failedCount: json['failed_count'] as int? ?? 0,
      );
}

/// User-hidden or `.nomedia`-excluded folder entry (`Subphase 11.2.1`).
class HiddenFolderDto {
  const HiddenFolderDto({
    required this.rootId,
    required this.relPath,
    required this.reason,
    this.createdAtMs = 0,
  });

  final String rootId;
  final String relPath;
  final String reason;
  final int createdAtMs;

  bool get isNomedia => reason == 'nomedia';

  String get displayName {
    if (relPath.isEmpty) return rootId;
    final parts = relPath.split('/');
    return parts.isEmpty ? relPath : parts.last;
  }

  factory HiddenFolderDto.fromJson(Map<String, dynamic> json) =>
      HiddenFolderDto(
        rootId: json['root_id'] as String? ?? '',
        relPath: json['rel_path'] as String? ?? '',
        reason: json['reason'] as String? ?? 'user_hidden',
        createdAtMs: json['created_at_ms'] as int? ?? 0,
      );
}

/// Summary returned by `persistMediaAnnotations` (`Subphase 13.1.2`).
class MediaAnnotationResultDto {
  const MediaAnnotationResultDto({
    required this.fileId,
    this.ocrChunksAdded = 0,
    this.labelChunksAdded = 0,
    this.searchUpdated = false,
  });

  final int fileId;
  final int ocrChunksAdded;
  final int labelChunksAdded;
  final bool searchUpdated;

  factory MediaAnnotationResultDto.fromJson(Map<String, dynamic> json) =>
      MediaAnnotationResultDto(
        fileId: json['file_id'] as int? ?? 0,
        ocrChunksAdded: json['ocr_chunks_added'] as int? ?? 0,
        labelChunksAdded: json['label_chunks_added'] as int? ?? 0,
        searchUpdated: json['search_updated'] as bool? ?? false,
      );
}

/// Single reviewable item inside [SmartCleanupSummaryDto] (`Subphase 15.1.1`).
class SmartCleanupItemDto {
  const SmartCleanupItemDto({
    required this.fileId,
    required this.rootId,
    required this.relPath,
    required this.displayName,
    required this.ext,
    required this.sizeBytes,
    required this.reason,
  });

  final int fileId;
  final String rootId;
  final String relPath;
  final String displayName;
  final String ext;
  final int sizeBytes;
  final String reason;

  factory SmartCleanupItemDto.fromJson(Map<String, dynamic> json) =>
      SmartCleanupItemDto(
        fileId: json['file_id'] as int? ?? 0,
        rootId: json['root_id'] as String? ?? '',
        relPath: json['rel_path'] as String? ?? '',
        displayName: json['display_name'] as String? ?? '',
        ext: json['ext'] as String? ?? '',
        sizeBytes: json['size_bytes'] as int? ?? 0,
        reason: json['reason'] as String? ?? '',
      );
}

/// Smart Cleanup summary buckets (`>500 MB` videos, screenshots, exact duplicates).
class SmartCleanupSummaryDto {
  const SmartCleanupSummaryDto({
    this.duplicateReclaimableBytes = 0,
    this.largeVideosBytes = 0,
    this.screenshotsBytes = 0,
    this.totalReviewableBytes = 0,
    this.largeVideos = const [],
    this.screenshots = const [],
  });

  final int duplicateReclaimableBytes;
  final int largeVideosBytes;
  final int screenshotsBytes;
  final int totalReviewableBytes;
  final List<SmartCleanupItemDto> largeVideos;
  final List<SmartCleanupItemDto> screenshots;

  factory SmartCleanupSummaryDto.fromJson(Map<String, dynamic> json) =>
      SmartCleanupSummaryDto(
        duplicateReclaimableBytes:
            json['duplicate_reclaimable_bytes'] as int? ?? 0,
        largeVideosBytes: json['large_videos_bytes'] as int? ?? 0,
        screenshotsBytes: json['screenshots_bytes'] as int? ?? 0,
        totalReviewableBytes: json['total_reviewable_bytes'] as int? ?? 0,
        largeVideos: (json['large_videos'] as List<dynamic>? ?? const [])
            .map((e) => SmartCleanupItemDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        screenshots: (json['screenshots'] as List<dynamic>? ?? const [])
            .map((e) => SmartCleanupItemDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
      );
}

/// Zero-move PIN-locked folder record (`Subphase 15.2.1`).
/// Never contains salt, hash, or plaintext PIN.
class LockedFolderDto {
  const LockedFolderDto({
    required this.rootId,
    required this.relPath,
    this.isUnlocked = false,
    this.createdAtMs = 0,
  });

  final String rootId;
  final String relPath;
  final bool isUnlocked;
  final int createdAtMs;

  String get displayName {
    if (relPath.isEmpty) return rootId;
    final parts = relPath.split('/');
    return parts.isEmpty ? relPath : parts.last;
  }

  factory LockedFolderDto.fromJson(Map<String, dynamic> json) =>
      LockedFolderDto(
        rootId: json['root_id'] as String? ?? '',
        relPath: json['rel_path'] as String? ?? '',
        isUnlocked: json['is_unlocked'] as bool? ?? false,
        createdAtMs: json['created_at_ms'] as int? ?? 0,
      );
}
