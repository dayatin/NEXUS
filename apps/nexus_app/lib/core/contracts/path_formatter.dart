import 'nexus_service_dtos.dart';

/// Alias keeping compatibility with callers referencing `StorageRootDto`.
typedef StorageRootDto = RootDto;

final RegExp _generatedRootIdPattern = RegExp(r'^root-([a-z0-9-]+)-\d{10,}$');

String _titleCaseSlug(String slug) {
  final parts = slug
      .split(RegExp(r'[-_]+'))
      .where((p) => p.isNotEmpty)
      .map((p) => '${p[0].toUpperCase()}${p.length > 1 ? p.substring(1) : ''}');
  final joined = parts.join(' ');
  return joined.isEmpty ? 'Folder' : joined;
}

String _normalizeSlashes(String input) {
  var value = input.trim().replaceAll('\\', '/');
  if (value.startsWith('file:///')) {
    value = value.substring('file:///'.length);
  } else if (value.startsWith('file://')) {
    value = value.substring('file://'.length);
  }
  while (value.contains('//')) {
    value = value.replaceAll('//', '/');
  }
  return value;
}

String _cleanRootLabel(StorageRootDto root) {
  final trimmed = root.label.trim();
  if (trimmed.isNotEmpty) return trimmed;
  return _prettifyRootId(root.id);
}

String _prettifyRootId(String rootId) {
  final trimmed = rootId.trim();
  final match = _generatedRootIdPattern.firstMatch(trimmed.toLowerCase());
  if (match != null) {
    return _titleCaseSlug(match.group(1)!);
  }
  return trimmed;
}

/// Resolves an internal root identifier (e.g., `root-downloads-1797946139038`)
/// to its friendly display label (e.g., `Downloads`).
String formatFriendlyRootLabel(String rootId, List<StorageRootDto> roots) {
  final trimmed = rootId.trim();
  if (trimmed.isEmpty) return '';
  for (final root in roots) {
    if (root.id == trimmed) {
      return _cleanRootLabel(root);
    }
  }
  return _prettifyRootId(trimmed);
}

/// Replaces internal root IDs or canonical root prefixes with human-friendly
/// folder/drive labels joined by ` / ` (e.g., `Downloads / reports / q4.pdf`).
String formatFriendlyPath(String rawPath, List<StorageRootDto> roots) {
  var normalized = _normalizeSlashes(rawPath);
  if (normalized.isEmpty) return '';

  // Remove trailing slash for non-root paths.
  while (normalized.length > 1 && normalized.endsWith('/')) {
    normalized = normalized.substring(0, normalized.length - 1);
  }

  // 1. Match by internal `root.id` prefix (exact or `root.id/...`).
  for (final root in roots) {
    if (root.id.isEmpty) continue;
    final label = _cleanRootLabel(root);
    if (normalized == root.id) {
      return label;
    }
    if (normalized.startsWith('${root.id}/')) {
      final rest = normalized.substring(root.id.length + 1);
      final segments = [
        label,
        ...rest.split('/').where((s) => s.isNotEmpty),
      ];
      return segments.join(' / ');
    }
  }

  // 2. Match by canonical URI/path prefix (case-insensitive for Windows drives).
  for (final root in roots) {
    var canonical = _normalizeSlashes(root.canonicalUri);
    while (canonical.length > 1 && canonical.endsWith('/')) {
      canonical = canonical.substring(0, canonical.length - 1);
    }
    if (canonical.isEmpty) continue;
    final label = _cleanRootLabel(root);
    if (normalized.toLowerCase() == canonical.toLowerCase()) {
      return label;
    }
    if (normalized.toLowerCase().startsWith('${canonical.toLowerCase()}/')) {
      final rest = normalized.substring(canonical.length + 1);
      final segments = [
        label,
        ...rest.split('/').where((s) => s.isNotEmpty),
      ];
      return segments.join(' / ');
    }
  }

  // 3. Split and prettify generated timestamped root IDs even before roots load.
  final parts = normalized.split('/').where((s) => s.isNotEmpty).toList();
  if (parts.isEmpty) return '';
  final firstPretty = _prettifyRootId(parts.first);
  parts[0] = firstPretty;
  return parts.join(' / ');
}
