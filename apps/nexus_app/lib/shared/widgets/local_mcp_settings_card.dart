import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/contracts/path_formatter.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_glass_card.dart';
import 'nexus_status_pill.dart';

/// Consent-gated, loopback-only Local AI & MCP settings panel (`Subphase 6.3.2`).
class LocalMcpSettingsCard extends StatefulWidget {
  const LocalMcpSettingsCard({
    super.key,
    required this.repository,
  });

  final NexusEngineRepository repository;

  @override
  State<LocalMcpSettingsCard> createState() => _LocalMcpSettingsCardState();
}

class _LocalMcpSettingsCardState extends State<LocalMcpSettingsCard> {
  McpStatusDto? _status;
  List<RootDto> _roots = const [];
  final Set<String> _allowedRoots = {};
  bool _busy = false;
  String? _message;

  @override
  void initState() {
    super.initState();
    if (widget.repository.isEngineLinked) {
      _load();
    }
  }

  Future<void> _load() async {
    try {
      final roots = await widget.repository.listRoots();
      final status = await widget.repository.getMcpStatus(
        allowedRoots: _allowedRoots.toList(growable: false),
      );
      if (!mounted) return;
      setState(() {
        _roots = roots;
        _status = status;
      });
    } catch (_) {}
  }

  Future<void> _toggleEnabled(bool next) async {
    setState(() {
      _busy = true;
      _message = null;
    });
    try {
      final status = await widget.repository.setMcpEnabled(
        enabled: next,
        allowedRoots: _allowedRoots.toList(growable: false),
      );
      if (!mounted) return;
      setState(() {
        _status = status;
        _busy = false;
        _message = next
            ? 'Local MCP consent enabled (loopback read-only).'
            : 'Local MCP disabled and consent revoked.';
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _message = e.toString();
      });
    }
  }

  Future<void> _toggleRoot(String rootId, bool selected) async {
    setState(() {
      if (selected) {
        _allowedRoots.add(rootId);
      } else {
        _allowedRoots.remove(rootId);
      }
    });
    try {
      final status = await widget.repository.getMcpStatus(
        allowedRoots: _allowedRoots.toList(growable: false),
      );
      if (!mounted) return;
      setState(() => _status = status);
    } catch (_) {}
  }

  Future<void> _copyConfig() async {
    final snippet = _status?.configSnippetJson ?? '{}';
    await Clipboard.setData(ClipboardData(text: snippet));
    if (!mounted) return;
    setState(() => _message = 'MCP config copied to clipboard.');
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final scheme = Theme.of(context).colorScheme;
    final linked = widget.repository.isEngineLinked;
    final enabled = _status?.enabled ?? false;

    return NexusGlassCard(
      key: const ValueKey('settings-local-mcp'),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Icon(Icons.hub_outlined, color: surfaces.accentPrimary),
              Text(
                'Local AI & MCP',
                style: Theme.of(context).textTheme.titleMedium,
              ),
              NexusStatusPill(
                icon: enabled ? Icons.verified_user_outlined : Icons.lock_outline,
                label: enabled ? 'Loopback Active' : 'Default Off',
                color: enabled ? semantic.success : scheme.onSurfaceVariant,
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            'Optional read-only Model Context Protocol server bound strictly to '
            '127.0.0.1:47470. Disabled by default until explicitly permitted.',
            style: Theme.of(context)
                .textTheme
                .bodySmall
                ?.copyWith(color: scheme.onSurfaceVariant),
          ),
          const SizedBox(height: 10),
          SwitchListTile(
            key: const ValueKey('mcp-enable-switch'),
            contentPadding: EdgeInsets.zero,
            title: const Text('Enable Local MCP Server (Read-Only)'),
            subtitle: const Text(
              'Exposes nexus_list_roots, nexus_search, nexus_read_preview, and nexus_graph_neighbors.',
            ),
            value: enabled,
            onChanged: (!linked || _busy) ? null : _toggleEnabled,
          ),
          if (linked && _roots.isNotEmpty) ...[
            const SizedBox(height: 8),
            Text(
              'Allowed Roots (Explicit Allowlist)',
              style: Theme.of(context).textTheme.labelLarge,
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: _roots
                  .map(
                    (root) => FilterChip(
                      key: ValueKey('mcp-root-${root.id}'),
                      label: Text(formatFriendlyRootLabel(root.id, _roots)),
                      selected: _allowedRoots.contains(root.id),
                      onSelected: (v) => _toggleRoot(root.id, v),
                    ),
                  )
                  .toList(growable: false),
            ),
          ],
          if (linked && _status != null) ...[
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  child: Text(
                    'MCP Client Configuration (127.0.0.1)',
                    style: Theme.of(context).textTheme.labelLarge,
                  ),
                ),
                TextButton.icon(
                  key: const ValueKey('mcp-copy-config'),
                  onPressed: _copyConfig,
                  icon: const Icon(Icons.copy_outlined, size: 16),
                  label: const Text('Copy Config'),
                ),
              ],
            ),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(10),
              decoration: BoxDecoration(
                color: surfaces.surface,
                borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                border: Border.all(color: surfaces.hairline),
              ),
              child: SelectableText(
                _status!.configSnippetJson,
                style: const TextStyle(fontFamily: 'monospace', fontSize: 11),
              ),
            ),
          ],
          if (_message != null) ...[
            const SizedBox(height: 8),
            Text(
              _message!,
              style: Theme.of(context)
                  .textTheme
                  .bodySmall
                  ?.copyWith(color: surfaces.accentSecondary),
            ),
          ],
        ],
      ),
    );
  }
}
