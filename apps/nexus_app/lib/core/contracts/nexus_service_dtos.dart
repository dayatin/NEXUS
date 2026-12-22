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

class RichSearchHitDto {
  const RichSearchHitDto({
    required this.fileId,
    required this.displayName,
    required this.relPath,
    required this.rootId,
    required this.ext,
    this.snippet,
    required this.score,
  });

  final int fileId;
  final String displayName;
  final String relPath;
  final String rootId;
  final String ext;
  final String? snippet;
  final double score;

  factory RichSearchHitDto.fromJson(Map<String, dynamic> json) =>
      RichSearchHitDto(
        fileId: json['file_id'] as int,
        displayName: json['display_name'] as String,
        relPath: json['rel_path'] as String,
        rootId: json['root_id'] as String,
        ext: json['ext'] as String,
        snippet: json['snippet'] as String?,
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

class RagCitationDto {
  const RagCitationDto({
    required this.fileId,
    required this.displayName,
    required this.spanSummary,
    required this.verified,
  });

  final int fileId;
  final String displayName;
  final String spanSummary;
  final bool verified;
}

class RagAnswerDto {
  const RagAnswerDto({
    required this.answer,
    required this.modelId,
    required this.outboundNetworkUsed,
    this.citations = const [],
    this.injectionWarnings = const [],
  });

  final String answer;
  final String modelId;
  final bool outboundNetworkUsed;
  final List<RagCitationDto> citations;
  final List<String> injectionWarnings;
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
