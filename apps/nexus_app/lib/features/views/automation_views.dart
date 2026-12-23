import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/indexed_file_picker.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_glass_card.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import '../../shared/widgets/text_diff_modal.dart';
import 'connected_views.dart';

class _AppliedRuleAction {
  const _AppliedRuleAction({
    required this.fileId,
    required this.tag,
    required this.summary,
  });

  final int fileId;
  final String tag;
  final String summary;
}

/// Safe automation workflow studio strictly enforcing allowlisted actions,
/// default `dry_run = true`, approval gates, reversible 1-click undo & the `EC-16`
/// untrusted-content firewall (`S7-P7.3-01` / `Subphase 6.3.1`).
class NexusWorkflowsView extends StatefulWidget {
  const NexusWorkflowsView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusWorkflowsView> createState() => _NexusWorkflowsViewState();
}

class _NexusWorkflowsViewState extends State<NexusWorkflowsView> {
  final TextEditingController _fileIdController = TextEditingController();
  final TextEditingController _extController = TextEditingController();
  final TextEditingController _tagController = TextEditingController();
  String _triggerEvent = 'file_indexed';
  String _selectedAction = 'attach_rule_tag';
  bool _untrustedSource = false;
  bool _loading = false;
  Object? _error;
  String? _statusMessage;
  List<WorkflowActionInfoDto> _actions = const [];
  List<WorkflowPreviewDto> _previews = const [];
  final List<_AppliedRuleAction> _undoStack = [];
  bool _hasPreviewed = false;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _loadActions();
    }
  }

  @override
  void dispose() {
    _fileIdController.dispose();
    _extController.dispose();
    _tagController.dispose();
    super.dispose();
  }

  Future<void> _loadActions() async {
    try {
      final actions = await widget.repository.listAllowlistedWorkflowActions();
      if (!mounted) return;
      setState(() {
        _actions = actions;
        if (actions.isNotEmpty &&
            !actions.any((a) => a.id == _selectedAction)) {
          _selectedAction = actions.first.id;
        }
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  void _invalidatePreview() {
    _hasPreviewed = false;
    _previews = const [];
    _statusMessage = null;
  }

  Future<void> _runDryRunPreview() async {
    final fid = int.tryParse(_fileIdController.text.trim());
    final tag = _tagController.text.trim();
    if (fid == null || fid <= 0 || tag.isEmpty || _loading) return;
    setState(() {
      _loading = true;
      _error = null;
      _statusMessage = null;
    });
    try {
      final ext = _extController.text.trim();
      final results = await widget.repository.previewWorkflowTagRule(
        ruleId: 'ui-preview-1',
        name: 'Magic rule ($_triggerEvent)',
        fileId: fid,
        extFilter: ext.isEmpty ? null : ext,
        tag: tag,
        sourceIsUntrustedContent: _untrustedSource,
      );
      if (!mounted) return;
      setState(() {
        _previews = results;
        _hasPreviewed = true;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _hasPreviewed = true;
        _loading = false;
      });
    }
  }

  Future<void> _applyApprovedRule() async {
    final eligible = _previews
        .where((p) => p.outcome == 'dry_run_preview')
        .toList(growable: false);
    final tag = _tagController.text.trim();
    if (eligible.isEmpty || tag.isEmpty || _loading) return;

    setState(() {
      _loading = true;
      _error = null;
      _statusMessage = null;
    });
    try {
      for (final p in eligible) {
        await widget.repository.attachTag(p.fileId, tag);
        _undoStack.insert(
          0,
          _AppliedRuleAction(
            fileId: p.fileId,
            tag: tag,
            summary: 'Attached #$tag to file ${p.fileId}',
          ),
        );
      }
      if (!mounted) return;
      setState(() {
        _loading = false;
        _statusMessage =
            'Applied #$tag to ${eligible.length} file(s). Originals unchanged.';
        _hasPreviewed = false;
        _previews = const [];
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  Future<void> _undoLastRule() async {
    if (_undoStack.isEmpty || _loading) return;
    final last = _undoStack.first;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      await widget.repository.detachTag(last.fileId, last.tag);
      if (!mounted) return;
      setState(() {
        _undoStack.removeAt(0);
        _loading = false;
        _statusMessage = 'Undid #${last.tag} on file ${last.fileId}.';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  String _triggerLabel(String id) => switch (id) {
        'file_indexed' => 'File indexed',
        'file_modified' => 'File modified',
        _ => 'Manual review',
      };

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final surfaces = NexusSurfaceColors.of(context);
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.account_tree_outlined,
        title: 'Engine unlinked',
        description:
            'Allowlisted workflow dry-run previews and untrusted-content protection require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    final fileIdValid = (int.tryParse(_fileIdController.text.trim()) ?? 0) > 0;
    final tagValid = _tagController.text.trim().isNotEmpty;
    final canApply = _hasPreviewed &&
        _error == null &&
        _previews.any((p) => p.outcome == 'dry_run_preview');
    final extText = _extController.text.trim();
    final tagText = _tagController.text.trim();
    final actionLabel = _selectedAction == 'attach_rule_tag'
        ? 'Attach rule tag'
        : _selectedAction.replaceAll('_', ' ');
    final ruleSentence =
        'When ${_triggerLabel(_triggerEvent)}'
        '${extText.isNotEmpty ? ' + extension .$extText' : ' + any file'}'
        ' → $actionLabel${tagText.isNotEmpty ? ' (#$tagText)' : ''}';

    return ListView(
      padding: const EdgeInsets.all(NexusTokens.spaceLg),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(NexusTokens.spaceMd),
            child: Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                NexusStatusPill(
                  icon: Icons.shield_outlined,
                  label: 'Untrusted-content protection active',
                  color: scheme.primary,
                ),
                NexusStatusPill(
                  icon: Icons.visibility_outlined,
                  label: 'Dry-run default (zero silent writes)',
                  color: scheme.primary,
                ),
                NexusStatusPill(
                  icon: Icons.block_outlined,
                  label: 'Arbitrary shell/JS execution disabled',
                  color: scheme.onSurfaceVariant,
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        NexusGlassCard(
          key: const ValueKey('magic-rule-summary'),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Icon(Icons.auto_fix_high_outlined,
                      color: surfaces.accentPrimary),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      'Magic Rule Builder',
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Text(
                ruleSentence,
                style: Theme.of(context)
                    .textTheme
                    .bodyMedium
                    ?.copyWith(color: surfaces.accentSecondary),
              ),
              const SizedBox(height: 10),
              Wrap(
                spacing: 10,
                runSpacing: 10,
                children: [
                  SizedBox(
                    width: 220,
                    child: DropdownButtonFormField<String>(
                      initialValue: _triggerEvent,
                      isExpanded: true,
                      isDense: true,
                      decoration: const InputDecoration(
                        labelText: 'When (Trigger)',
                        border: OutlineInputBorder(),
                      ),
                      items: const [
                        DropdownMenuItem(
                          value: 'file_indexed',
                          child: Text('File indexed'),
                        ),
                        DropdownMenuItem(
                          value: 'file_modified',
                          child: Text('File modified'),
                        ),
                        DropdownMenuItem(
                          value: 'manual',
                          child: Text('Manual review'),
                        ),
                      ],
                      onChanged: (v) {
                        if (v != null) {
                          setState(() {
                            _triggerEvent = v;
                            _invalidatePreview();
                          });
                        }
                      },
                    ),
                  ),
                  SizedBox(
                    width: 280,
                    child: DropdownButtonFormField<String>(
                      initialValue: _selectedAction,
                      isExpanded: true,
                      isDense: true,
                      decoration: const InputDecoration(
                        labelText: 'Allowlisted Action',
                        border: OutlineInputBorder(),
                      ),
                      items: (_actions.isEmpty
                              ? [
                                  const WorkflowActionInfoDto(
                                    id: 'attach_rule_tag',
                                    description: 'Attach a rule tag in SQLite.',
                                    requiresApproval: true,
                                  ),
                                ]
                              : _actions)
                          .map(
                            (a) => DropdownMenuItem(
                              value: a.id,
                              child: Text(
                                a.id == 'attach_rule_tag'
                                    ? 'Attach rule tag'
                                    : a.id.replaceAll('_', ' '),
                              ),
                            ),
                          )
                          .toList(growable: false),
                      onChanged: (v) {
                        if (v != null) {
                          setState(() {
                            _selectedAction = v;
                            _invalidatePreview();
                          });
                        }
                      },
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
        const SizedBox(height: NexusTokens.spaceMd),
        Text(
          'Allowlisted Actions',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        if (_actions.isEmpty)
          Text(
            'No actions loaded yet.',
            style: TextStyle(color: scheme.onSurfaceVariant),
          )
        else
          for (final a in _actions)
            Card(
              margin: const EdgeInsets.only(bottom: 6),
              child: ListTile(
                leading: const Icon(Icons.verified_user_outlined),
                title: Text(a.id),
                subtitle: Text(a.description),
                trailing: a.requiresApproval
                    ? NexusStatusPill(
                        icon: Icons.approval_outlined,
                        label: 'Approval required',
                        color: scheme.tertiary,
                      )
                    : null,
              ),
            ),
        const SizedBox(height: NexusTokens.spaceLg),
        Text(
          'Dry-Run Tag Rule Preview',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const SizedBox(height: NexusTokens.spaceSm),
        IndexedFilePicker(
          repository: widget.repository,
          label: 'Pick indexed file to preview rule',
          onSelected: (hit) {
            setState(() {
              _fileIdController.text = '${hit.fileId}';
              if (_extController.text.trim().isEmpty && hit.ext.isNotEmpty) {
                _extController.text = hit.ext;
              }
              _invalidatePreview();
            });
          },
        ),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            SizedBox(
              width: 130,
              child: TextField(
                controller: _fileIdController,
                keyboardType: TextInputType.number,
                onChanged: (_) => setState(_invalidatePreview),
                decoration: const InputDecoration(
                  labelText: 'File ID',
                  hintText: 'e.g. 1',
                  isDense: true,
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            SizedBox(
              width: 130,
              child: TextField(
                controller: _extController,
                onChanged: (_) => setState(_invalidatePreview),
                decoration: const InputDecoration(
                  labelText: 'Ext filter',
                  hintText: 'e.g. md',
                  isDense: true,
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            SizedBox(
              width: 160,
              child: TextField(
                controller: _tagController,
                onChanged: (_) => setState(_invalidatePreview),
                decoration: const InputDecoration(
                  labelText: 'Tag to attach',
                  hintText: 'e.g. reviewed',
                  isDense: true,
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            FilterChip(
              label: const Text('Simulate untrusted source'),
              selected: _untrustedSource,
              onSelected: (v) => setState(() {
                _untrustedSource = v;
                _invalidatePreview();
              }),
            ),
            FilledButton(
              onPressed: _loading || !fileIdValid || !tagValid
                  ? null
                  : _runDryRunPreview,
              child: const Text('Preview Dry Run'),
            ),
            FilledButton.tonalIcon(
              key: const ValueKey('magic-rule-apply'),
              onPressed: _loading || !canApply ? null : _applyApprovedRule,
              icon: const Icon(Icons.check_outlined, size: 16),
              label: const Text('Apply Approved'),
            ),
          ],
        ),
        if (_loading) ...[
          const SizedBox(height: 8),
          const LinearProgressIndicator(),
        ],
        if (_statusMessage != null) ...[
          const SizedBox(height: 10),
          Card(
            child: ListTile(
              dense: true,
              leading: Icon(Icons.task_alt_outlined, color: scheme.primary),
              title: Text(_statusMessage!),
              trailing: _undoStack.isNotEmpty
                  ? TextButton.icon(
                      key: const ValueKey('magic-rule-undo'),
                      onPressed: _loading ? null : _undoLastRule,
                      icon: const Icon(Icons.undo_outlined, size: 16),
                      label: const Text('Undo'),
                    )
                  : null,
            ),
          ),
        ],
        if (_error != null) ...[
          const SizedBox(height: 10),
          Card(
            color: scheme.errorContainer,
            child: Padding(
              padding: const EdgeInsets.all(12),
              child: Text(
                _error.toString(),
                style: TextStyle(color: scheme.onErrorContainer),
              ),
            ),
          ),
        ],
        if (_hasPreviewed && _error == null) ...[
          const SizedBox(height: 10),
          if (_previews.isEmpty)
            Text(
              'Rule condition did not match the selected file.',
              style: TextStyle(color: scheme.onSurfaceVariant),
            )
          else
            for (final p in _previews)
              Card(
                child: ListTile(
                  leading: Icon(
                    p.outcome == 'blocked_untrusted'
                        ? Icons.block_outlined
                        : Icons.visibility_outlined,
                    color: p.outcome == 'blocked_untrusted'
                        ? scheme.error
                        : scheme.primary,
                  ),
                  title: Text('${p.action} → ${p.outcome}'),
                  subtitle: Text(p.detail),
                ),
              ),
        ],
      ],
    );
  }
}

/// Live audit timeline view powered by canonical SQLite `audit_log` (`S7-P7.3-01`).
class NexusActivityView extends StatefulWidget {
  const NexusActivityView({super.key, required this.repository});

  final NexusEngineRepository repository;

  @override
  State<NexusActivityView> createState() => _NexusActivityViewState();
}

class _NexusActivityViewState extends State<NexusActivityView> {
  bool _loading = false;
  Object? _error;
  List<AuditDto> _events = const [];
  String _categoryFilter = 'all';

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _refresh();
    }
  }

  Future<void> _refresh() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final rows = await widget.repository.listAuditLog(limit: 100);
      if (!mounted) return;
      setState(() {
        _events = rows;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e;
        _loading = false;
      });
    }
  }

  bool _matchesFilter(AuditDto e) => switch (_categoryFilter) {
        'blocked' => e.outcome.startsWith('blocked'),
        'edits' => e.action.contains('edit') ||
            e.action.contains('save') ||
            e.action.contains('recover'),
        'files' => e.action.contains('move') ||
            e.action.contains('rename') ||
            e.action.contains('copy') ||
            e.action.contains('cleanup') ||
            e.action.contains('index'),
        _ => true,
      };

  static String _timeBucket(int createdAtMs, DateTime now) {
    final dt = DateTime.fromMillisecondsSinceEpoch(createdAtMs).toLocal();
    final todayStart = DateTime(now.year, now.month, now.day);
    final yesterdayStart = todayStart.subtract(const Duration(days: 1));
    final weekStart = todayStart.subtract(const Duration(days: 6));
    if (!dt.isBefore(todayStart)) return 'Today';
    if (!dt.isBefore(yesterdayStart)) return 'Yesterday';
    if (!dt.isBefore(weekStart)) return 'This Week';
    return 'Earlier';
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final surfaces = NexusSurfaceColors.of(context);
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.timeline_outlined,
        title: 'Engine unlinked',
        description:
            'Activity & audit history require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    final filtered = _events.where(_matchesFilter).toList()
      ..sort((a, b) => b.createdAtMs.compareTo(a.createdAtMs));
    final now = DateTime.now();
    final grouped = <String, List<AuditDto>>{
      'Today': [],
      'Yesterday': [],
      'This Week': [],
      'Earlier': [],
    };
    for (final e in filtered) {
      grouped[_timeBucket(e.createdAtMs, now)]!.add(e);
    }
    final sections = grouped.entries
        .where((entry) => entry.value.isNotEmpty)
        .toList(growable: false);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Wrap(
            spacing: 8,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(
                'Time Machine & Activity (${filtered.length})',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              OutlinedButton.icon(
                key: const ValueKey('activity-open-diff'),
                onPressed: () => showTextDiffModal(
                  context,
                  repository: widget.repository,
                ),
                icon: const Icon(Icons.compare_arrows_outlined, size: 16),
                label: const Text('Compare Diff'),
              ),
              IconButton(
                tooltip: 'Refresh activity',
                onPressed: _loading ? null : _refresh,
                icon: const Icon(Icons.refresh),
              ),
              for (final chip in const [
                ('all', 'All'),
                ('files', 'File Ops'),
                ('edits', 'Edits'),
                ('blocked', 'Blocked'),
              ])
                ChoiceChip(
                  label: Text(chip.$2),
                  selected: _categoryFilter == chip.$1,
                  onSelected: (_) => setState(() => _categoryFilter = chip.$1),
                ),
            ],
          ),
        ),
        if (_loading) const LinearProgressIndicator(),
        const Divider(height: 1),
        Expanded(
          child: _error != null
              ? Center(
                  child: Card(
                    child: Padding(
                      padding: const EdgeInsets.all(NexusTokens.spaceLg),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.error_outline, color: scheme.error),
                          const SizedBox(height: 8),
                          Text(_error.toString(), textAlign: TextAlign.center),
                          const SizedBox(height: 12),
                          FilledButton.tonal(
                            onPressed: _refresh,
                            child: const Text('Retry'),
                          ),
                        ],
                      ),
                    ),
                  ),
                )
              : filtered.isEmpty
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.timeline_outlined,
                      title: 'No recorded activity yet',
                      description:
                          'Indexing runs, file operations, edits, approvals, and blocked triggers are recorded here.',
                    )
                  : ListView(
                      padding: const EdgeInsets.symmetric(
                        horizontal: NexusTokens.spaceMd,
                        vertical: NexusTokens.spaceSm,
                      ),
                      children: [
                        for (final section in sections) ...[
                          Padding(
                            padding: const EdgeInsets.fromLTRB(8, 12, 8, 6),
                            child: Row(
                              children: [
                                Text(
                                  section.key,
                                  style: Theme.of(context)
                                      .textTheme
                                      .labelLarge
                                      ?.copyWith(color: surfaces.accentPrimary),
                                ),
                                const SizedBox(width: 8),
                                NexusStatusPill(
                                  icon: Icons.history_outlined,
                                  label: '${section.value.length}',
                                  color: surfaces.accentPrimary,
                                ),
                              ],
                            ),
                          ),
                          for (final e in section.value)
                            Card(
                              margin: const EdgeInsets.only(bottom: 6),
                              child: ListTile(
                                dense: true,
                                leading: Icon(
                                  e.outcome.startsWith('blocked')
                                      ? Icons.block_outlined
                                      : Icons.check_circle_outline,
                                  color: e.outcome.startsWith('blocked')
                                      ? scheme.error
                                      : scheme.primary,
                                ),
                                title: Text('${e.action} · ${e.outcome}'),
                                subtitle: Text(
                                  '${e.actor} · ${e.target ?? '—'} · '
                                  '${formatTimestampUtc(e.createdAtMs)}',
                                  style: TextStyle(
                                    color: scheme.onSurfaceVariant,
                                  ),
                                ),
                              ),
                            ),
                        ],
                      ],
                    ),
        ),
      ],
    );
  }
}
