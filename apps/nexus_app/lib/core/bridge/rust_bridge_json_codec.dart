/// Pure-Dart JSON codec translating `nexus-frb-glue` string responses & error payloads
/// into typed NEXUS contracts (`zero dart:ffi` — unit-testable on every platform).
library;

import 'dart:convert';
import '../contracts/nexus_contracts.dart';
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
