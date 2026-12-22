import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';

/// Shared dropdown picker backed by real indexed files from `searchFilesPage` (`GA-07`).
///
/// Avoids forcing users to memorize/type raw integer File IDs in Editors, Knowledge Graph,
/// and Workflows. Falls back honestly when no files are indexed yet.
class IndexedFilePicker extends StatefulWidget {
  const IndexedFilePicker({
    super.key,
    required this.repository,
    required this.onSelected,
    this.label = 'Pick indexed file',
    this.filterExtensions,
  });

  final NexusEngineRepository repository;
  final ValueChanged<RichSearchHitDto> onSelected;
  final String label;
  final Set<String>? filterExtensions;

  @override
  State<IndexedFilePicker> createState() => _IndexedFilePickerState();
}

class _IndexedFilePickerState extends State<IndexedFilePicker> {
  List<RichSearchHitDto> _items = const [];
  bool _loading = false;
  int? _selectedFileId;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final page = await widget.repository.searchFilesPage(
        const SearchRequestDto(text: '', limit: 200, offset: 0),
      );
      if (!mounted) return;
      final filter = widget.filterExtensions;
      final hits = filter == null
          ? page.hits
          : page.hits
              .where((h) => filter.contains(h.ext.toLowerCase()))
              .toList(growable: false);
      setState(() {
        _items = hits;
        _loading = false;
        if (_selectedFileId != null &&
            !hits.any((h) => h.fileId == _selectedFileId)) {
          _selectedFileId = null;
        }
      });
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _items = const [];
        _loading = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) return const SizedBox.shrink();
    if (_loading) {
      return const Padding(
        padding: EdgeInsets.only(bottom: 8),
        child: LinearProgressIndicator(minHeight: 2),
      );
    }
    if (_items.isEmpty) {
      return Padding(
        padding: const EdgeInsets.only(bottom: 8),
        child: Row(
          children: [
            Icon(
              Icons.info_outline,
              size: 16,
              color: Theme.of(context).colorScheme.onSurfaceVariant,
            ),
            const SizedBox(width: 6),
            Expanded(
              child: Text(
                widget.filterExtensions == null
                    ? 'No indexed files yet — add & index a folder in Browse.'
                    : 'No matching indexed files yet — add & index a folder in Browse.',
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: Theme.of(context).colorScheme.onSurfaceVariant,
                    ),
              ),
            ),
            IconButton(
              tooltip: 'Reload indexed files',
              icon: const Icon(Icons.refresh, size: 18),
              onPressed: _load,
            ),
          ],
        ),
      );
    }
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Row(
        children: [
          Expanded(
            child: DropdownButtonFormField<int>(
              initialValue: _selectedFileId,
              isExpanded: true,
              decoration: InputDecoration(
                labelText: widget.label,
                prefixIcon: const Icon(Icons.description_outlined, size: 18),
                isDense: true,
                border: const OutlineInputBorder(),
              ),
              items: [
                for (final hit in _items)
                  DropdownMenuItem<int>(
                    value: hit.fileId,
                    child: Text(
                      '${hit.displayName} (${hit.relPath}) — #${hit.fileId}',
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
              ],
              onChanged: (fid) {
                if (fid == null) return;
                final hit = _items.firstWhere((h) => h.fileId == fid);
                setState(() => _selectedFileId = fid);
                widget.onSelected(hit);
              },
            ),
          ),
          IconButton(
            tooltip: 'Reload indexed files',
            icon: const Icon(Icons.refresh, size: 18),
            onPressed: _load,
          ),
        ],
      ),
    );
  }
}
