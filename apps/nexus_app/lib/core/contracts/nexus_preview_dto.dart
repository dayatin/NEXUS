/// Typed Dart mirror of Rust `nexus-api::slice2::FilePreviewDto` (`GA-08`).
library;

class ArchiveEntryDto {
  const ArchiveEntryDto({
    required this.path,
    required this.compressedBytes,
    required this.uncompressedBytes,
    required this.isDir,
  });

  final String path;
  final int compressedBytes;
  final int uncompressedBytes;
  final bool isDir;

  factory ArchiveEntryDto.fromJson(Map<String, dynamic> json) =>
      ArchiveEntryDto(
        path: json['path'] as String,
        compressedBytes: json['compressed_bytes'] as int? ?? 0,
        uncompressedBytes: json['uncompressed_bytes'] as int? ?? 0,
        isDir: json['is_dir'] as bool? ?? false,
      );
}

sealed class FilePreviewDto {
  const FilePreviewDto();

  factory FilePreviewDto.fromJson(Map<String, dynamic> json) {
    final kind = json['kind'] as String?;
    return switch (kind) {
      'text' => TextFilePreviewDto.fromJson(json),
      'image_header' => ImageHeaderPreviewDto.fromJson(json),
      'pdf_header' => PdfHeaderPreviewDto.fromJson(json),
      'audio_video_header' => AudioVideoHeaderPreviewDto.fromJson(json),
      'archive_listing' => ArchiveListingPreviewDto.fromJson(json),
      _ => throw FormatException('Unsupported preview kind: $kind'),
    };
  }
}

class TextFilePreviewDto extends FilePreviewDto {
  const TextFilePreviewDto({
    required this.fileId,
    required this.mime,
    required this.text,
    required this.headings,
    this.rowCount,
    required this.hasWarnings,
    required this.untrusted,
  });

  final int fileId;
  final String mime;
  final String text;
  final List<String> headings;
  final int? rowCount;
  final bool hasWarnings;
  final bool untrusted;

  factory TextFilePreviewDto.fromJson(Map<String, dynamic> json) {
    final rawChunks = (json['chunks'] as List<dynamic>? ?? const []);
    final text = rawChunks
        .map((c) => (c as Map<String, dynamic>)['text'] as String? ?? '')
        .join('\n\n');
    final headings = (json['headings'] as List<dynamic>? ?? const [])
        .map((h) => h as String)
        .toList(growable: false);
    return TextFilePreviewDto(
      fileId: json['file_id'] as int,
      mime: json['mime'] as String? ?? 'text/plain',
      text: text,
      headings: headings,
      rowCount: json['row_count'] as int?,
      hasWarnings: json['has_warnings'] as bool? ?? false,
      untrusted: json['untrusted'] as bool? ?? true,
    );
  }
}

class ImageHeaderPreviewDto extends FilePreviewDto {
  const ImageHeaderPreviewDto({
    required this.fileId,
    required this.format,
    required this.width,
    required this.height,
    required this.safeForDecode,
    this.warning,
  });

  final int fileId;
  final String format;
  final int width;
  final int height;
  final bool safeForDecode;
  final String? warning;

  factory ImageHeaderPreviewDto.fromJson(Map<String, dynamic> json) =>
      ImageHeaderPreviewDto(
        fileId: json['file_id'] as int,
        format: json['format'] as String? ?? 'unknown',
        width: json['width'] as int? ?? 0,
        height: json['height'] as int? ?? 0,
        safeForDecode: json['safe_for_decode'] as bool? ?? true,
        warning: json['warning'] as String?,
      );
}

class PdfHeaderPreviewDto extends FilePreviewDto {
  const PdfHeaderPreviewDto({
    required this.fileId,
    required this.version,
    required this.encryptedHint,
    required this.estimatedPages,
    required this.isPageCountExact,
    required this.truncated,
    required this.note,
  });

  final int fileId;
  final String version;
  final bool encryptedHint;
  final int estimatedPages;
  final bool isPageCountExact;
  final bool truncated;
  final String note;

  factory PdfHeaderPreviewDto.fromJson(Map<String, dynamic> json) =>
      PdfHeaderPreviewDto(
        fileId: json['file_id'] as int,
        version: json['version'] as String? ?? '?',
        encryptedHint: json['encrypted_hint'] as bool? ?? false,
        estimatedPages: json['estimated_pages'] as int? ?? 0,
        isPageCountExact: json['is_page_count_exact'] as bool? ?? false,
        truncated: json['truncated'] as bool? ?? false,
        note: json['note'] as String? ?? '',
      );
}

class AudioVideoHeaderPreviewDto extends FilePreviewDto {
  const AudioVideoHeaderPreviewDto({
    required this.fileId,
    required this.format,
    required this.mediaKind,
    this.durationMs,
    this.sampleRateHz,
    this.channels,
    required this.safeForDecode,
    this.note,
  });

  final int fileId;
  final String format;
  final String mediaKind;
  final int? durationMs;
  final int? sampleRateHz;
  final int? channels;
  final bool safeForDecode;
  final String? note;

  factory AudioVideoHeaderPreviewDto.fromJson(Map<String, dynamic> json) =>
      AudioVideoHeaderPreviewDto(
        fileId: json['file_id'] as int,
        format: json['format'] as String? ?? 'unknown',
        mediaKind: json['media_kind'] as String? ?? 'media',
        durationMs: json['duration_ms'] as int?,
        sampleRateHz: json['sample_rate_hz'] as int?,
        channels: json['channels'] as int?,
        safeForDecode: json['safe_for_decode'] as bool? ?? true,
        note: json['note'] as String?,
      );
}

class ArchiveListingPreviewDto extends FilePreviewDto {
  const ArchiveListingPreviewDto({
    required this.fileId,
    required this.format,
    required this.totalEntries,
    required this.totalUncompressedBytes,
    required this.entries,
    required this.truncated,
  });

  final int fileId;
  final String format;
  final int totalEntries;
  final int totalUncompressedBytes;
  final List<ArchiveEntryDto> entries;
  final bool truncated;

  factory ArchiveListingPreviewDto.fromJson(Map<String, dynamic> json) =>
      ArchiveListingPreviewDto(
        fileId: json['file_id'] as int,
        format: json['format'] as String? ?? 'zip',
        totalEntries: json['total_entries'] as int? ?? 0,
        totalUncompressedBytes: json['total_uncompressed_bytes'] as int? ?? 0,
        entries: (json['entries'] as List<dynamic>? ?? const [])
            .map((e) => ArchiveEntryDto.fromJson(e as Map<String, dynamic>))
            .toList(growable: false),
        truncated: json['truncated'] as bool? ?? false,
      );
}
