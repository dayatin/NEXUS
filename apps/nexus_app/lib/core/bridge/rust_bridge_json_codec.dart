/// Pure-Dart JSON codec translating `nexus-frb-glue` string responses & error payloads
/// into typed NEXUS contracts (`zero dart:ffi` — unit-testable on every platform).
library;

import 'dart:convert';
import '../contracts/nexus_contracts.dart';
import '../contracts/nexus_preview_dto.dart';
import '../contracts/nexus_service_dtos.dart';

/// Decode a JSON-encoded `NexusError` thrown by Rust `nexus-frb-glue`.
NexusError decodeBridgeError(Object error) {
  final raw = error.toString();
  final start = raw.indexOf('{');
  final end = raw.lastIndexOf('}');
  if (start >= 0 && end > start) {
    try {
      final parsed = jsonDecode(raw.substring(start, end + 1));
      if (parsed is Map<String, dynamic> &&
          parsed.containsKey('code') &&
          parsed.containsKey('message')) {
        return NexusError.fromJson(parsed);
      }
    } on FormatException {
      // Fall through to safe Internal wrapper below.
    }
  }
  return NexusError(
    code: NexusErrorCode.internal,
    message: raw,
    retryable: false,
  );
}

ContractInfo decodeContractInfoJson(String raw) =>
    ContractInfo.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<RootDto> decodeRootsJson(String raw) => (jsonDecode(raw) as List<dynamic>)
    .map((e) => RootDto.fromJson(e as Map<String, dynamic>))
    .toList(growable: false);

RootDto decodeRootJson(String raw) =>
    RootDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

FileOpDto decodeFileOpJson(String raw) =>
    FileOpDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

DirPageDto decodeDirPageJson(String raw) =>
    DirPageDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

IndexSummaryDto decodeIndexSummaryJson(String raw) =>
    IndexSummaryDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<SearchHitDto> decodeSearchHitsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => SearchHitDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

StorageSummaryDto decodeStorageSummaryJson(String raw) =>
    StorageSummaryDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<CleanupRecDto> decodeCleanupRecsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => CleanupRecDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

SyncStatusDto decodeSyncStatusJson(String raw) =>
    SyncStatusDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

SearchPageDto decodeSearchPageJson(String raw) =>
    SearchPageDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<RelatedFileDto> decodeRelatedFilesJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => RelatedFileDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<RecommendationDto> decodeRecommendationsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => RecommendationDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<OrganizationPlanItemDto> decodeOrganizationPlanJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => OrganizationPlanItemDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<FormatSupportDto> decodeFormatSupportsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => FormatSupportDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<FormatFidelityDto> decodeFormatFidelitiesJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => FormatFidelityDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

EditSessionDto decodeEditSessionJson(String raw) =>
    EditSessionDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<RecoveryDraftDto> decodeRecoveryDraftsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => RecoveryDraftDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

RecoveryResultDto decodeRecoveryResultJson(String raw) =>
    RecoveryResultDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<CollectionDto> decodeCollectionsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => CollectionDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<String> decodeStringListJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => e as String)
        .toList(growable: false);

List<DuplicateGroupDto> decodeDuplicateGroupsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => DuplicateGroupDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<AuditDto> decodeAuditLogJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => AuditDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<WorkflowActionInfoDto> decodeWorkflowActionsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => WorkflowActionInfoDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<WorkflowPreviewDto> decodeWorkflowPreviewsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => WorkflowPreviewDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

SecurityPostureDto decodeSecurityPostureJson(String raw) =>
    SecurityPostureDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<ConsentGrantDto> decodeConsentGrantsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => ConsentGrantDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

FilePreviewDto decodeFilePreviewJson(String raw) =>
    FilePreviewDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<VolumeDto> decodeVolumesJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => VolumeDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

ThumbnailDto decodeThumbnailJson(String raw) =>
    ThumbnailDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<MediaTimelineBucketDto> decodeMediaTimelineJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => MediaTimelineBucketDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

MediaIntelligenceDto decodeMediaIntelligenceJson(String raw) =>
    MediaIntelligenceDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<DuplicateClusterDto> decodeDuplicateClustersJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => DuplicateClusterDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

CleanupResultDto decodeCleanupResultJson(String raw) =>
    CleanupResultDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

LocalAiHealthDto decodeLocalAiHealthJson(String raw) =>
    LocalAiHealthDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

RagAnswerDto decodeRagAnswerJson(String raw) =>
    RagAnswerDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

KnowledgeGraphSubgraphDto decodeKnowledgeGraphSubgraphJson(String raw) =>
    KnowledgeGraphSubgraphDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<SmartLensBucketDto> decodeSmartLensesJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => SmartLensBucketDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

ParsedVirtualViewDto decodeParsedVirtualViewJson(String raw) =>
    ParsedVirtualViewDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

CollectionDto decodeCollectionJson(String raw) =>
    CollectionDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

MultimodalIndexStatusDto decodeMultimodalIndexStatusJson(String raw) =>
    MultimodalIndexStatusDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

MultimodalIndexResultDto decodeMultimodalIndexResultJson(String raw) =>
    MultimodalIndexResultDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<ExpiryFindingDto> decodeExpiryFindingsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => ExpiryFindingDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

McpStatusDto decodeMcpStatusJson(String raw) =>
    McpStatusDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<ModelPackDto> decodeModelPacksJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => ModelPackDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

MultimodalIndexStatusSummaryDto decodeMultimodalIndexStatusSummaryJson(
  String raw,
) =>
    MultimodalIndexStatusSummaryDto.fromJson(
      jsonDecode(raw) as Map<String, dynamic>,
    );

List<FolderSummaryDto> decodeFolderSummariesJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => FolderSummaryDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<FileRef> decodeFileRefsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => FileRef.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

List<BinItemDto> decodeBinItemsJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => BinItemDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

EmptyBinResultDto decodeEmptyBinResultJson(String raw) =>
    EmptyBinResultDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

HiddenFolderDto decodeHiddenFolderJson(String raw) =>
    HiddenFolderDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<HiddenFolderDto> decodeHiddenFoldersJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => HiddenFolderDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);

MediaAnnotationResultDto decodeMediaAnnotationResultJson(String raw) =>
    MediaAnnotationResultDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

SmartCleanupSummaryDto decodeSmartCleanupSummaryJson(String raw) =>
    SmartCleanupSummaryDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

LockedFolderDto decodeLockedFolderJson(String raw) =>
    LockedFolderDto.fromJson(jsonDecode(raw) as Map<String, dynamic>);

List<LockedFolderDto> decodeLockedFoldersJson(String raw) =>
    (jsonDecode(raw) as List<dynamic>)
        .map((e) => LockedFolderDto.fromJson(e as Map<String, dynamic>))
        .toList(growable: false);
