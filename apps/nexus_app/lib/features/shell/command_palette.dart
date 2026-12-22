import 'package:flutter/material.dart';
import '../../core/navigation/nexus_destinations.dart';
import '../../core/theme/theme_controller.dart';

class _PaletteAction {
  const _PaletteAction({
    required this.label,
    required this.subtitle,
    required this.icon,
    required this.onRun,
  });

  final String label;
  final String subtitle;
  final IconData icon;
  final VoidCallback onRun;
}

/// Opens the keyboard-friendly `Ctrl/Cmd+K` quick-jump command palette.
///
/// Only navigates to real views and switches live theme mode — zero fake search hits.
Future<void> showNexusCommandPalette({
  required BuildContext context,
  required ValueChanged<NexusDestination> onNavigate,
  required ThemeController themeController,
}) {
  final actions = <_PaletteAction>[
    for (final dest in NexusDestination.values)
      _PaletteAction(
        label: dest.label,
        subtitle: '${dest.group.label} • ${dest.targetPhase}',
        icon: dest.icon,
        onRun: () => onNavigate(dest),
      ),
    _PaletteAction(
      label: 'Theme: System',
      subtitle: 'Follow OS appearance',
      icon: Icons.brightness_auto_outlined,
      onRun: () => themeController.setMode(ThemeMode.system),
    ),
    _PaletteAction(
      label: 'Theme: Light',
      subtitle: 'Switch to light theme',
      icon: Icons.light_mode_outlined,
      onRun: () => themeController.setMode(ThemeMode.light),
    ),
    _PaletteAction(
      label: 'Theme: Dark',
      subtitle: 'Switch to dark theme',
      icon: Icons.dark_mode_outlined,
      onRun: () => themeController.setMode(ThemeMode.dark),
    ),
  ];

  return showDialog<void>(
    context: context,
    builder: (ctx) => _CommandPaletteDialog(actions: actions),
  );
}

class _CommandPaletteDialog extends StatefulWidget {
  const _CommandPaletteDialog({required this.actions});

  final List<_PaletteAction> actions;

  @override
  State<_CommandPaletteDialog> createState() => _CommandPaletteDialogState();
}

class _CommandPaletteDialogState extends State<_CommandPaletteDialog> {
  final TextEditingController _controller = TextEditingController();
  String _query = '';

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  List<_PaletteAction> get _filtered {
    final q = _query.trim().toLowerCase();
    if (q.isEmpty) return widget.actions;
    return widget.actions
        .where((a) =>
            a.label.toLowerCase().contains(q) ||
            a.subtitle.toLowerCase().contains(q))
        .toList(growable: false);
  }

  @override
  Widget build(BuildContext context) {
    final items = _filtered;
    return Dialog(
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 520, maxHeight: 460),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: _controller,
                autofocus: true,
                textInputAction: TextInputAction.go,
                decoration: InputDecoration(
                  prefixIcon: const Icon(Icons.search),
                  hintText: 'Jump to view or switch theme…',
                  suffixIcon: IconButton(
                    tooltip: 'Close (Esc)',
                    icon: const Icon(Icons.close),
                    onPressed: () => Navigator.of(context).pop(),
                  ),
                  border: const OutlineInputBorder(),
                ),
                onChanged: (v) => setState(() => _query = v),
                onSubmitted: (_) {
                  if (items.isNotEmpty) {
                    Navigator.of(context).pop();
                    items.first.onRun();
                  }
                },
              ),
              const SizedBox(height: 12),
              Flexible(
                child: items.isEmpty
                    ? const Padding(
                        padding: EdgeInsets.all(24),
                        child: Text('No matching view or command.'),
                      )
                    : ListView.builder(
                        shrinkWrap: true,
                        itemCount: items.length,
                        itemBuilder: (ctx, i) {
                          final action = items[i];
                          return ListTile(
                            dense: true,
                            leading: Icon(action.icon),
                            title: Text(
                              action.label,
                              overflow: TextOverflow.ellipsis,
                            ),
                            subtitle: Text(
                              action.subtitle,
                              overflow: TextOverflow.ellipsis,
                            ),
                            onTap: () {
                              Navigator.of(ctx).pop();
                              action.onRun();
                            },
                          );
                        },
                      ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
