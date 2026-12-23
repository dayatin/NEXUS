import 'package:flutter/material.dart';
import '../../core/contracts/nexus_contracts.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_preview_sheet.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import 'connected_views.dart' show formatBytes, formatTimestampUtc;

/// Dialog translating a plain-English prompt into a saved SQLite smart collection (`Subphase 6.1.2`).
Future<CollectionDto?> showSaveVirtualViewDialog(
  BuildContext context, {
  required NexusEngineRepository repository,
  String initialPrompt = '',
}) {
  return showDialog<CollectionDto>(
    context: context,
    builder: (ctx) => _SaveVirtualViewDialog(
      repository: repository,
      initialPrompt: initialPrompt,
    ),
  );
}

class _SaveVirtualViewDialog extends StatefulWidget {
  const _SaveVirtualViewDialog({
    required this.repository,
    this.initialPrompt = '',
  });

  final NexusEngineRepository repository;
  final String initialPrompt;

  @override
  State<_SaveVirtualViewDialog> createState() => _SaveVirtualViewDialogState();
}

class _SaveVirtualViewDialogState extends State<_SaveVirtualViewDialog> {
  late final TextEditingController _nameCtrl = TextEditingController();
  late final TextEditingController _promptCtrl =
      TextEditingController(text: widget.initialPrompt);
  ParsedVirtualViewDto? _parsed;
  bool _saving = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    if (widget.initialPrompt.trim().isNotEmpty) {
      _preview();
    }
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _promptCtrl.dispose();
    super.dispose();
  }

  Future<void> _preview() async {
    final prompt = _promptCtrl.text.trim();
    if (prompt.isEmpty) return;
    try {
      final res = await widget.repository.parseNlVirtualView(prompt);
      if (!mounted) return;
      setState(() {
        _parsed = res;
        _error = null;
        if (_nameCtrl.text.trim().isEmpty) {
          _nameCtrl.text = prompt.length > 36 ? prompt.substring(0, 36) : prompt;
        }
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString());
    }
  }

  Future<void> _save() async {
    final name = _nameCtrl.text.trim();
    final prompt = _promptCtrl.text.trim();
    if (name.isEmpty || prompt.isEmpty) {
      setState(() => _error = 'Enter both a name and a plain-English query.');
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final saved = await widget.repository.saveNlVirtualView(
        name: name,
        prompt: prompt,
      );
      if (!mounted) return;
      Navigator.of(context).pop(saved);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _error = e.toString();
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    return AlertDialog(
      title: const Text('Save as Virtual View'),
      content: SizedBox(
        width: 440,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              key: const ValueKey('nl-view-prompt'),
              controller: _promptCtrl,
              decoration: const InputDecoration(
                labelText: 'Describe the view in plain English',
                hintText: 'e.g. PDFs about Docker over 5 MB',
                border: OutlineInputBorder(),
              ),
              onSubmitted: (_) => _preview(),
            ),
            const SizedBox(height: 8),
            Align(
              alignment: Alignment.centerRight,
              child: TextButton.icon(
                key: const ValueKey('nl-view-parse'),
                onPressed: _preview,
                icon: const Icon(Icons.auto_awesome_outlined, size: 16),
                label: const Text('Parse Rules'),
              ),
            ),
            if (_parsed != null) ...[
              NexusStatusPill(
                icon: Icons.filter_alt_outlined,
                label: _parsed!.summary,
                color: surfaces.accentPrimary,
              ),
              const SizedBox(height: 10),
            ],
            TextField(
              key: const ValueKey('nl-view-name'),
              controller: _nameCtrl,
              decoration: const InputDecoration(
                labelText: 'Virtual View Name',
                border: OutlineInputBorder(),
              ),
            ),
            if (_error != null) ...[
              const SizedBox(height: 8),
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton.icon(
          key: const ValueKey('nl-view-save'),
          onPressed: _saving ? null : _save,
          icon: const Icon(Icons.bookmark_add_outlined, size: 18),
          label: const Text('Save View'),
        ),
      ],
    );
  }
}

/// Ambient auto-updating Smart Lenses grid with instant drill-down (`Subphase 6.1.1`).
class SmartLensesView extends StatefulWidget {
  const SmartLensesView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<SmartLensesView> createState() => _SmartLensesViewState();
}

class _SmartLensesViewState extends State<SmartLensesView> {
  List<SmartLensBucketDto> _lenses = const [];
  List<RootDto> _roots = const [];
  String? _selectedLensId;
  bool _loading = false;
  NexusError? _error;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await Future.wait([
        widget.repository.listSmartLenses(maxItemsPerLens: 50),
        widget.repository.listRoots().catchError((_) => const <RootDto>[]),
      ]);
      if (!mounted) return;
      setState(() {
        _lenses = results[0] as List<SmartLensBucketDto>;
        _roots = results[1] as List<RootDto>;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e is NexusError
            ? e
            : NexusError(
                code: NexusErrorCode.internal,
                message: e.toString(),
                retryable: true,
              );
        _loading = false;
      });
    }
  }

  (IconData, Color) _styleForLens(String id, NexusSurfaceColors surfaces) {
    return switch (id) {
      'books_research' => (Icons.menu_book_outlined, const Color(0xFF38BDF8)),
      'finance_invoices' => (Icons.receipt_long_outlined, const Color(0xFF2DD4BF)),
      'code_devops' => (Icons.code_outlined, const Color(0xFFA78BFA)),
      'screenshots_receipts' => (
          Icons.screenshot_monitor_outlined,
          const Color(0xFFFBBF24)
        ),
      'installers_archives' => (
          Icons.inventory_2_outlined,
          const Color(0xFFFB7185)
        ),
      _ => (Icons.lens_blur_outlined, surfaces.accentPrimary),
    };
  }

  @override
  Widget build(BuildContext context) {
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.lens_blur_outlined,
        title: 'Engine unlinked',
        description:
            'Connect the local engine to browse auto-updating ambient Smart Lenses.',
        badgeLabel: 'No mock data shown',
      );
    }
    if (_loading && _lenses.isEmpty) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_error != null) {
      return NexusEmptyState(
        kind: NexusStateKind.error,
        icon: Icons.lens_blur_outlined,
        title: 'Could not load Smart Lenses',
        description: _error!.message,
        badgeLabel: _error!.code.wireValue,
        actionLabel: 'Retry',
        onAction: _load,
      );
    }

    final activeLens = _selectedLensId == null
        ? null
        : _lenses.where((l) => l.id == _selectedLensId).firstOrNull;
    if (activeLens != null) {
      return _buildLensDetail(context, activeLens);
    }

    final surfaces = NexusSurfaceColors.of(context);
    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Row(
          children: [
            Icon(Icons.lens_blur_outlined, color: surfaces.accentPrimary),
            const SizedBox(width: 8),
            Expanded(
              child: Text(
                'Smart Lenses',
                style: Theme.of(context).textTheme.titleLarge,
              ),
            ),
            FilledButton.tonalIcon(
              key: const ValueKey('smart-lenses-save-virtual'),
              onPressed: () async {
                final saved = await showSaveVirtualViewDialog(
                  context,
                  repository: widget.repository,
                );
                if (saved != null && context.mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Saved virtual view "${saved.name}".')),
                  );
                }
              },
              icon: const Icon(Icons.bookmark_add_outlined, size: 18),
              label: const Text('Save as Virtual View'),
            ),
            IconButton(
              tooltip: 'Refresh Smart Lenses',
              onPressed: _loading ? null : _load,
              icon: const Icon(Icons.refresh),
            ),
          ],
        ),
        const SizedBox(height: 4),
        Text(
          'Live local views grouped deterministically without moving your originals.',
          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        LayoutBuilder(
          builder: (ctx, constraints) {
            final maxW = constraints.maxWidth;
            final cols = maxW >= 960
                ? 3
                : maxW >= 600
                    ? 2
                    : 1;
            const gap = 12.0;
            final cardW = cols == 1 ? maxW : (maxW - gap * (cols - 1)) / cols;
            return Wrap(
              spacing: gap,
              runSpacing: gap,
              children: [
                for (final lens in _lenses)
                  SizedBox(
                    width: cardW,
                    child: _buildLensCard(context, lens),
                  ),
              ],
            );
          },
        ),
      ],
    );
  }

  Widget _buildLensCard(BuildContext context, SmartLensBucketDto lens) {
    final surfaces = NexusSurfaceColors.of(context);
    final (icon, accent) = _styleForLens(lens.id, surfaces);
    return NexusGlassCard(
      key: ValueKey('smart-lens-${lens.id}'),
      glowColor: accent,
      padding: const EdgeInsets.all(NexusTokens.spaceMd),
      onTap: () => setState(() => _selectedLensId = lens.id),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.all(10),
                decoration: BoxDecoration(
                  color: accent.withValues(alpha: 0.14),
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(color: accent.withValues(alpha: 0.35)),
                ),
                child: Icon(icon, color: accent, size: 22),
              ),
              const Spacer(),
              NexusStatusPill(
                icon: Icons.layers_outlined,
                label: '${lens.fileCount}',
                color: accent,
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text(
            lens.title,
            style: Theme.of(context).textTheme.titleMedium?.copyWith(
                  fontWeight: FontWeight.w600,
                ),
          ),
          const SizedBox(height: 4),
          Text(
            lens.description,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
          ),
          const SizedBox(height: 10),
          Text(
            formatBytes(lens.totalBytes),
            style: Theme.of(context).textTheme.labelMedium?.copyWith(
                  color: accent,
                  fontWeight: FontWeight.w700,
                ),
          ),
        ],
      ),
    );
  }

  Widget _buildLensDetail(BuildContext context, SmartLensBucketDto lens) {
    final surfaces = NexusSurfaceColors.of(context);
    final (icon, accent) = _styleForLens(lens.id, surfaces);
    return Column(
      children: [
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
          decoration: BoxDecoration(
            color: surfaces.surface,
            border: Border(bottom: BorderSide(color: surfaces.hairline)),
          ),
          child: Row(
            children: [
              TextButton.icon(
                key: const ValueKey('smart-lens-back'),
                onPressed: () => setState(() => _selectedLensId = null),
                icon: const Icon(Icons.arrow_back, size: 18),
                label: const Text('All Lenses'),
              ),
              const SizedBox(width: 8),
              Icon(icon, color: accent, size: 20),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  '${lens.title} (${lens.fileCount})',
                  style: Theme.of(context).textTheme.titleMedium,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            ],
          ),
        ),
        Expanded(
          child: lens.files.isEmpty
              ? NexusEmptyState(
                  kind: NexusStateKind.empty,
                  icon: icon,
                  title: 'No files in ${lens.title}',
                  description:
                      'Indexed files matching this lens appear here automatically.',
                )
              : ListView.separated(
                  padding: const EdgeInsets.all(16),
                  itemCount: lens.files.length,
                  separatorBuilder: (_, _) => const SizedBox(height: 8),
                  itemBuilder: (ctx, i) {
                    final f = lens.files[i];
                    return NexusGlassCard(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 14,
                        vertical: 10,
                      ),
                      onTap: () => showNexusFilePreview(
                        ctx,
                        repository: widget.repository,
                        fileId: f.id,
                        displayName: f.displayName,
                        relPath: f.relPath,
                        rootId: f.rootId,
                        ext: f.ext,
                      ),
                      child: Row(
                        children: [
                          Icon(icon, color: accent, size: 20),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  f.displayName,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w600),
                                ),
                                Text(
                                  formatFriendlyPath(
                                    '${f.rootId}/${f.relPath}',
                                    _roots,
                                  ),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: Theme.of(ctx)
                                      .textTheme
                                      .bodySmall
                                      ?.copyWith(
                                        color: Theme.of(ctx)
                                            .colorScheme
                                            .onSurfaceVariant,
                                      ),
                                ),
                              ],
                            ),
                          ),
                          const SizedBox(width: 8),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text(
                                formatBytes(f.sizeBytes),
                                style: const TextStyle(
                                    fontWeight: FontWeight.w600),
                              ),
                              Text(
                                formatTimestampUtc(f.mtimeMs),
                                style: Theme.of(ctx).textTheme.labelSmall,
                              ),
                            ],
                          ),
                        ],
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }
}
