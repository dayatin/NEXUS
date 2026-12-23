import 'dart:io';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_service_dtos.dart';

const MethodChannel _platformChannel =
    MethodChannel('dev.nexus.nexus_app/platform');

/// Extracts a real video poster frame via native OS APIs (Android
/// `MediaMetadataRetriever`, Windows Media Foundation, or macOS AVFoundation —
/// zero GPL, zero new packages) and returns a `cached` [ThumbnailDto] on success.
Future<ThumbnailDto> hydrateVideoThumbnailIfSupported(ThumbnailDto dto) async {
  if (dto.kind != 'video_metadata_poster' ||
      (!Platform.isAndroid && !Platform.isWindows && !Platform.isMacOS)) {
    return dto;
  }
  if (dto.sourcePath.isEmpty || dto.cachePath.isEmpty) {
    return dto;
  }
  try {
    final ok = await _platformChannel.invokeMethod<bool>(
      'getVideoThumbnail',
      <String, Object>{
        'sourcePath': dto.sourcePath,
        'cachePath': dto.cachePath,
        'maxPx': dto.maxPx,
      },
    );
    if (ok == true) {
      return ThumbnailDto(
        fileId: dto.fileId,
        cacheKey: dto.cacheKey,
        cachePath: dto.cachePath,
        sourcePath: dto.sourcePath,
        kind: 'cached',
        ext: dto.ext,
        maxPx: dto.maxPx,
        width: dto.width,
        height: dto.height,
        durationMs: dto.durationMs,
        note: dto.note,
      );
    }
  } catch (_) {
    // Fall back cleanly to honest poster metadata when extraction fails.
  }
  return dto;
}
