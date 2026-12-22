/// Typed Dart mirrors of `nexus-kernel`, `nexus-domain`, and `nexus-api` contracts.
///
/// JSON field names match Rust `serde` (`snake_case`) 1:1 per `API_BRIDGE_CONTRACTS.md`.
library;

enum NexusErrorCode {
  invalidArgument('invalid_argument'),
  permissionDenied('permission_denied'),
  notFound('not_found'),
  conflict('conflict'),
  cancelled('cancelled'),
  diskFull('disk_full'),
  resourceLimit('resource_limit'),
  corruptData('corrupt_data'),
  modelUnavailable('model_unavailable'),
  networkUnavailable('network_unavailable'),
  internal('internal');

  const NexusErrorCode(this.wireValue);
  final String wireValue;

  static NexusErrorCode fromWire(String value) {
    return NexusErrorCode.values.firstWhere(
      (e) => e.wireValue == value,
      orElse: () => NexusErrorCode.internal,
    );
  }
}

class NexusError implements Exception {
  const NexusError({
    required this.code,
    required this.message,
    required this.retryable,
    this.requestId,
  });

  final NexusErrorCode code;
  final String message;
  final bool retryable;
  final String? requestId;

  factory NexusError.fromJson(Map<String, dynamic> json) => NexusError(
        code: NexusErrorCode.fromWire(json['code'] as String),
        message: json['message'] as String,
        retryable: json['retryable'] as bool,
        requestId: json['request_id'] as String?,
      );

  Map<String, dynamic> toJson() => {
        'code': code.wireValue,
        'message': message,
        'retryable': retryable,
        'request_id': requestId,
      };

  @override
  String toString() => 'NexusError(${code.wireValue}): $message';
}

enum PlatformCap {
  contractHandshake('contract_handshake'),
  nativeFilesystem('native_filesystem'),
  liveWatcher('live_watcher'),
  tantivySearch('tantivy_search'),
  localAi('local_ai');

  const PlatformCap(this.wireValue);
  final String wireValue;

  static PlatformCap fromWire(String value) {
    return PlatformCap.values.firstWhere(
      (e) => e.wireValue == value,
      orElse: () => throw FormatException('Unknown PlatformCap: $value'),
    );
  }
}

class ContractInfo {
  const ContractInfo({
    required this.apiVersion,
    required this.minUiVersion,
    required this.engineVersion,
    required this.moduleCount,
    required this.capabilities,
  });

  final int apiVersion;
  final int minUiVersion;
  final String engineVersion;
  final int moduleCount;
  final List<PlatformCap> capabilities;

  factory ContractInfo.fromJson(Map<String, dynamic> json) => ContractInfo(
        apiVersion: json['api_version'] as int,
        minUiVersion: json['min_ui_version'] as int,
        engineVersion: json['engine_version'] as String,
        moduleCount: json['module_count'] as int,
        capabilities: (json['capabilities'] as List<dynamic>)
            .map((e) => PlatformCap.fromWire(e as String))
            .toList(growable: false),
      );

  Map<String, dynamic> toJson() => {
        'api_version': apiVersion,
        'min_ui_version': minUiVersion,
        'engine_version': engineVersion,
        'module_count': moduleCount,
        'capabilities':
            capabilities.map((e) => e.wireValue).toList(growable: false),
      };
}

enum Availability {
  online('online'),
  offlineDrive('offline_drive'),
  missing('missing'),
  revoked('revoked');

  const Availability(this.wireValue);
  final String wireValue;

  static Availability fromWire(String value) =>
      Availability.values.firstWhere((e) => e.wireValue == value);
}

class FileRef {
  const FileRef({
    required this.id,
    required this.rootId,
    required this.relPath,
    required this.displayName,
    required this.ext,
    required this.mime,
    required this.sizeBytes,
    required this.mtimeMs,
    this.contentHash,
    required this.availability,
    required this.tags,
  });

  final int id;
  final String rootId;
  final String relPath;
  final String displayName;
  final String ext;
  final String mime;
  final int sizeBytes;
  final int mtimeMs;
  final List<int>? contentHash;
  final Availability availability;
  final List<String> tags;

  factory FileRef.fromJson(Map<String, dynamic> json) => FileRef(
        id: json['id'] as int,
        rootId: json['root_id'] as String,
        relPath: json['rel_path'] as String,
        displayName: json['display_name'] as String,
        ext: json['ext'] as String,
        mime: json['mime'] as String,
        sizeBytes: json['size_bytes'] as int,
        mtimeMs: json['mtime_ms'] as int,
        contentHash: (json['content_hash'] as List<dynamic>?)
            ?.map((e) => e as int)
            .toList(growable: false),
        availability: Availability.fromWire(json['availability'] as String),
        tags: (json['tags'] as List<dynamic>).cast<String>(),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'root_id': rootId,
        'rel_path': relPath,
        'display_name': displayName,
        'ext': ext,
        'mime': mime,
        'size_bytes': sizeBytes,
        'mtime_ms': mtimeMs,
        'content_hash': contentHash,
        'availability': availability.wireValue,
        'tags': tags,
      };
}
