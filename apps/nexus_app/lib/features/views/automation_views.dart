import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import '../../shared/widgets/indexed_file_picker.dart';
import '../../shared/widgets/nexus_empty_state.dart';
import '../../shared/widgets/nexus_status_pill.dart';
import 'connected_views.dart';

/// Safe automation workflow studio strictly enforcing allowlisted actions,
/// default `dry_run = true`, approval gates & the `EC-16` untrusted-content firewall (`S7-P7.3-01`).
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
  bool _untrustedSource = false;
  bool _loading = false;
  Object? _error;
  List<WorkflowActionInfoDto> _actions = const [];
  List<WorkflowPreviewDto> _previews = const [];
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
      setState(() => _actions = actions);
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  Future<void> _runDryRunPreview() async {
    final fid = int.tryParse(_fileIdController.text.trim());
    final tag = _tagController.text.trim();
    if (fid == null || fid <= 0 || tag.isEmpty || _loading) return;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final ext = _extController.text.trim();
      final results = await widget.repository.previewWorkflowTagRule(
        ruleId: 'ui-preview-1',
        name: 'Dry-run tag rule',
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

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (!widget.repository.isEngineLinked) {
      return const NexusEmptyState(
        kind: NexusStateKind.offline,
        icon: Icons.account_tree_outlined,
        title: 'Engine unlinked',
        description:
            'Allowlisted workflow dry-run previews and EC-16 firewall checks require a linked Rust engine.',
        badgeLabel: 'No mock data shown',
      );
    }

    final fileIdValid = (int.tryParse(_fileIdController.text.trim()) ?? 0) > 0;
    final tagValid = _tagController.text.trim().isNotEmpty;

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
                  label: 'EC-16 Untrusted-content firewall active',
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
                onChanged: (_) => setState(() {}),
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
                onChanged: (_) => setState(() {}),
                decoration: const InputDecoration(
                  labelText: 'Tag to attach',
                  hintText: 'e.g. reviewed',
                  isDense: true,
                  border: OutlineInputBorder(),
                ),
              ),
            ),
            FilterChip(
              label: const Text('Simulate untrusted source (EC-16)'),
              selected: _untrustedSource,
              onSelected: (v) => setState(() => _untrustedSource = v),
            ),
            FilledButton(
              onPressed: _loading || !fileIdValid || !tagValid
                  ? null
                  : _runDryRunPreview,
              child: const Text('Preview Dry Run'),
            ),
          ],
        ),
        if (_loading) ...[
          const SizedBox(height: 8),
          const LinearProgressIndicator(),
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

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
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

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.all(NexusTokens.spaceLg),
          child: Row(
            children: [
              Expanded(
                child: Text(
                  'Activity & Audit Timeline (${_events.length})',
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
              IconButton(
                tooltip: 'Refresh activity',
                onPressed: _loading ? null : _refresh,
                icon: const Icon(Icons.refresh),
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
              : _events.isEmpty
                  ? const NexusEmptyState(
                      kind: NexusStateKind.empty,
                      icon: Icons.timeline_outlined,
                      title: 'No recorded activity yet',
                      description:
                          'Indexing runs, file operations, edits, approvals, and blocked triggers are recorded here.',
                    )
                  : ListView.separated(
                      itemCount: _events.length,
                      separatorBuilder: (_, _) => const Divider(height: 1),
                      itemBuilder: (context, index) {
                        final e = _events[index];
                        final blocked = e.outcome.startsWith('blocked');
                        return ListTile(
                          leading: Icon(
                            blocked
                                ? Icons.block_outlined
                                : Icons.check_circle_outline,
                            color: blocked ? scheme.error : scheme.primary,
                          ),
                          title: Text('${e.action} · ${e.outcome}'),
                          subtitle: Text(
                            '${e.actor} · ${e.target ?? '—'} · '
                            '${formatTimestampUtc(e.createdAtMs)}',
                            style: TextStyle(color: scheme.onSurfaceVariant),
                          ),
                        );
                      },
                    ),
        ),
      ],
    );
  }
}
