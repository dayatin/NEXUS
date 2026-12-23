import 'package:flutter/material.dart';
import '../../core/bridge/biometric_auth_bridge.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';

/// Prompts for a folder lock PIN (`confirm == true` asks for confirmation).
Future<String?> showFolderPinDialog(
  BuildContext context, {
  required String title,
  required String subtitle,
  required String actionLabel,
  bool confirmPin = false,
}) {
  return showDialog<String>(
    context: context,
    builder: (ctx) => _FolderPinDialog(
      title: title,
      subtitle: subtitle,
      actionLabel: actionLabel,
      confirmPin: confirmPin,
    ),
  );
}

class _FolderPinDialog extends StatefulWidget {
  const _FolderPinDialog({
    required this.title,
    required this.subtitle,
    required this.actionLabel,
    required this.confirmPin,
  });

  final String title;
  final String subtitle;
  final String actionLabel;
  final bool confirmPin;

  @override
  State<_FolderPinDialog> createState() => _FolderPinDialogState();
}

class _FolderPinDialogState extends State<_FolderPinDialog> {
  final TextEditingController _pinCtrl = TextEditingController();
  final TextEditingController _confirmCtrl = TextEditingController();
  String? _errorText;

  @override
  void dispose() {
    _pinCtrl.dispose();
    _confirmCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(widget.title),
      content: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 360),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(widget.subtitle, style: Theme.of(context).textTheme.bodySmall),
            const SizedBox(height: 12),
            TextField(
              key: const ValueKey('folder-pin-input'),
              controller: _pinCtrl,
              obscureText: true,
              keyboardType: TextInputType.number,
              decoration: const InputDecoration(
                labelText: 'PIN (min 4 characters)',
                border: OutlineInputBorder(),
              ),
              onChanged: (_) => setState(() => _errorText = null),
            ),
            if (widget.confirmPin) ...[
              const SizedBox(height: 10),
              TextField(
                key: const ValueKey('folder-pin-confirm-input'),
                controller: _confirmCtrl,
                obscureText: true,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(
                  labelText: 'Confirm PIN',
                  border: OutlineInputBorder(),
                ),
                onChanged: (_) => setState(() => _errorText = null),
              ),
            ],
            if (_errorText != null) ...[
              const SizedBox(height: 8),
              Text(
                _errorText!,
                style: TextStyle(
                  color: Theme.of(context).colorScheme.error,
                  fontSize: 12,
                ),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          key: const ValueKey('folder-pin-submit'),
          onPressed: () {
            final pin = _pinCtrl.text.trim();
            if (pin.length < 4) {
              setState(
                () => _errorText = 'PIN must be at least 4 characters.',
              );
              return;
            }
            if (widget.confirmPin && _confirmCtrl.text.trim() != pin) {
              setState(() => _errorText = 'PINs do not match.');
              return;
            }
            Navigator.of(context).pop(pin);
          },
          child: Text(widget.actionLabel),
        ),
      ],
    );
  }
}

/// Settings card listing zero-move PIN-locked folders (`Subphase 15.2.1`).
///
/// Original files are never moved, encrypted, or modified. Unlocking only
/// reveals the folder for the current in-memory session.
class LockedFoldersSettingsCard extends StatefulWidget {
  const LockedFoldersSettingsCard({
    super.key,
    required this.repository,
  });

  final NexusEngineRepository repository;

  @override
  State<LockedFoldersSettingsCard> createState() =>
      _LockedFoldersSettingsCardState();
}

class _LockedFoldersSettingsCardState extends State<LockedFoldersSettingsCard> {
  List<LockedFolderDto> _entries = const [];
  bool _loading = false;
  String? _error;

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
      final list = await widget.repository.listLockedFolders();
      if (!mounted) return;
      setState(() {
        _entries = list;
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  Future<void> _unlock(LockedFolderDto entry) async {
    final pin = await showFolderPinDialog(
      context,
      title: 'Unlock "${entry.displayName}"',
      subtitle:
          'Enter the folder PIN to reveal it for this session. Original files stay in place.',
      actionLabel: 'Unlock',
    );
    if (pin == null || !mounted) return;
    try {
      final ok = await widget.repository
          .unlockFolderSession(entry.rootId, entry.relPath, pin);
      if (!mounted) return;
      if (!ok) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Incorrect PIN. Folder stays locked.')),
        );
        return;
      }
      await _load();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text('Unlocked "${entry.displayName}" for this session.'),
        ),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Unlock failed: $e')),
      );
    }
  }

  Future<void> _checkBiometricHint(LockedFolderDto entry) async {
    final bio = await authenticateWithBiometrics(
      reason: 'Verify identity before unlocking ${entry.displayName}',
    );
    if (!mounted) return;
    if (!bio.available) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            bio.error ?? 'Biometrics unavailable on this device — use PIN.',
          ),
        ),
      );
      return;
    }
    if (bio.authenticated) {
      await _unlock(entry);
    } else if (bio.error != null) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(bio.error!)),
      );
    }
  }

  Future<void> _relock(LockedFolderDto entry) async {
    try {
      await widget.repository.relockFolder(entry.rootId, entry.relPath);
      if (!mounted) return;
      await _load();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Relocked "${entry.displayName}".')),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Relock failed: $e')),
      );
    }
  }

  Future<void> _removeLock(LockedFolderDto entry) async {
    final pin = await showFolderPinDialog(
      context,
      title: 'Remove lock from "${entry.displayName}"',
      subtitle: 'Enter the current PIN to permanently remove this lock.',
      actionLabel: 'Remove Lock',
    );
    if (pin == null || !mounted) return;
    try {
      final ok = await widget.repository
          .removeFolderLock(entry.rootId, entry.relPath, pin);
      if (!mounted) return;
      if (!ok) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Incorrect PIN. Lock kept in place.')),
        );
        return;
      }
      await _load();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Removed lock from "${entry.displayName}".')),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Remove lock failed: $e')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Card(
      key: const ValueKey('locked-folders-settings-card'),
      child: Padding(
        padding: const EdgeInsets.all(NexusTokens.spaceLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                const Icon(Icons.lock_outline, size: 20),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Locked Folders (Zero-Move Privacy)',
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                ),
                if (widget.repository.isEngineLinked)
                  IconButton(
                    tooltip: 'Refresh locked folders',
                    icon: const Icon(Icons.refresh_rounded, size: 18),
                    visualDensity: VisualDensity.compact,
                    onPressed: _load,
                  ),
              ],
            ),
            const SizedBox(height: 4),
            Text(
              'Locked folders are hidden from Gallery, Folders, and Search until unlocked with your PIN (salted Argon2id hash). Original files are never moved or modified.',
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            const SizedBox(height: 12),
            if (!widget.repository.isEngineLinked)
              Text(
                'Link the native engine to manage locked folders.',
                style: Theme.of(context).textTheme.bodySmall,
              )
            else if (_loading)
              const LinearProgressIndicator(minHeight: 2)
            else if (_error != null)
              Text(
                'Could not load locked folders: $_error',
                style: TextStyle(color: scheme.error, fontSize: 12),
              )
            else if (_entries.isEmpty)
              Text(
                'No locked folders yet. Long-press any folder in Gallery → Folders to lock it with a PIN.',
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: scheme.onSurfaceVariant,
                    ),
              )
            else
              Column(
                children: [
                  for (final entry in _entries)
                    ListTile(
                      dense: true,
                      contentPadding: EdgeInsets.zero,
                      leading: Icon(
                        entry.isUnlocked
                            ? Icons.lock_open_outlined
                            : Icons.lock_outlined,
                        size: 20,
                        color: entry.isUnlocked ? scheme.primary : null,
                      ),
                      title: Text(entry.displayName),
                      subtitle: Text(
                        entry.isUnlocked
                            ? '${entry.relPath} · Unlocked (this session)'
                            : '${entry.relPath} · Locked',
                        overflow: TextOverflow.ellipsis,
                      ),
                      trailing: Wrap(
                        spacing: 4,
                        children: [
                          if (entry.isUnlocked)
                            TextButton(
                              key: ValueKey('folder-relock-${entry.relPath}'),
                              onPressed: () => _relock(entry),
                              child: const Text('Relock'),
                            )
                          else ...[
                            IconButton(
                              key: ValueKey('folder-bio-${entry.relPath}'),
                              tooltip: 'Verify with Biometrics',
                              icon: const Icon(Icons.fingerprint, size: 18),
                              onPressed: () => _checkBiometricHint(entry),
                            ),
                            TextButton(
                              key: ValueKey('folder-unlock-${entry.relPath}'),
                              onPressed: () => _unlock(entry),
                              child: const Text('Unlock'),
                            ),
                          ],
                          IconButton(
                            key: ValueKey('folder-remove-lock-${entry.relPath}'),
                            tooltip: 'Remove lock',
                            icon: const Icon(Icons.lock_reset, size: 18),
                            onPressed: () => _removeLock(entry),
                          ),
                        ],
                      ),
                    ),
                ],
              ),
          ],
        ),
      ),
    );
  }
}
