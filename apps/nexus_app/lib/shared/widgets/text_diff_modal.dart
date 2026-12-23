import 'dart:math' as math;

import 'package:flutter/material.dart';
import '../../core/contracts/nexus_preview_dto.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'nexus_status_pill.dart';

enum DiffRowKind { same, added, removed, changed }

class DiffRow {
  const DiffRow({
    this.leftLineNo,
    this.leftText = '',
    this.rightLineNo,
    this.rightText = '',
    required this.kind,
  });

  final int? leftLineNo;
  final String leftText;
  final int? rightLineNo;
  final String rightText;
  final DiffRowKind kind;
}

/// Deterministic bounded line-by-line side-by-side diff (LCS up to 300 lines/side).
List<DiffRow> computeSideBySideDiff(String leftRaw, String rightRaw) {
  const maxLcsLines = 300;
  final left = leftRaw.split('\n');
  final right = rightRaw.split('\n');
  final n = left.length;
  final m = right.length;

  if (n > maxLcsLines || m > maxLcsLines) {
    final len = math.max(n, m);
    final rows = <DiffRow>[];
    for (var i = 0; i < len; i++) {
      final hasL = i < n;
      final hasR = i < m;
      final lt = hasL ? left[i] : '';
      final rt = hasR ? right[i] : '';
      final kind = hasL && hasR
          ? (lt == rt ? DiffRowKind.same : DiffRowKind.changed)
          : (hasL ? DiffRowKind.removed : DiffRowKind.added);
      rows.add(
        DiffRow(
          leftLineNo: hasL ? i + 1 : null,
          leftText: lt,
          rightLineNo: hasR ? i + 1 : null,
          rightText: rt,
          kind: kind,
        ),
      );
    }
    return rows;
  }

  // Standard LCS DP table.
  final dp = List.generate(n + 1, (_) => List<int>.filled(m + 1, 0));
  for (var i = n - 1; i >= 0; i--) {
    for (var j = m - 1; j >= 0; j--) {
      if (left[i] == right[j]) {
        dp[i][j] = dp[i + 1][j + 1] + 1;
      } else {
        dp[i][j] = math.max(dp[i + 1][j], dp[i][j + 1]);
      }
    }
  }

  final rows = <DiffRow>[];
  var i = 0;
  var j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && left[i] == right[j]) {
      rows.add(
        DiffRow(
          leftLineNo: i + 1,
          leftText: left[i],
          rightLineNo: j + 1,
          rightText: right[j],
          kind: DiffRowKind.same,
        ),
      );
      i++;
      j++;
    } else if (i < n && (j == m || dp[i + 1][j] >= dp[i][j + 1])) {
      if (j < m && dp[i][j + 1] == dp[i + 1][j]) {
        rows.add(
          DiffRow(
            leftLineNo: i + 1,
            leftText: left[i],
            rightLineNo: j + 1,
            rightText: right[j],
            kind: DiffRowKind.changed,
          ),
        );
        i++;
        j++;
      } else {
        rows.add(
          DiffRow(
            leftLineNo: i + 1,
            leftText: left[i],
            kind: DiffRowKind.removed,
          ),
        );
        i++;
      }
    } else {
      rows.add(
        DiffRow(
          rightLineNo: j + 1,
          rightText: right[j],
          kind: DiffRowKind.added,
        ),
      );
      j++;
    }
  }
  return rows;
}

/// Show a side-by-side text/markdown diff dialog comparing indexed files or pasted snapshots.
Future<void> showTextDiffModal(
  BuildContext context, {
  required NexusEngineRepository repository,
  String? initialLeftText,
  String? initialRightText,
  String? initialLeftLabel,
  String? initialRightLabel,
}) {
  return showDialog<void>(
    context: context,
    builder: (ctx) => _TextDiffDialog(
      repository: repository,
      initialLeftText: initialLeftText,
      initialRightText: initialRightText,
      initialLeftLabel: initialLeftLabel,
      initialRightLabel: initialRightLabel,
    ),
  );
}

class _TextDiffDialog extends StatefulWidget {
  const _TextDiffDialog({
    required this.repository,
    this.initialLeftText,
    this.initialRightText,
    this.initialLeftLabel,
    this.initialRightLabel,
  });

  final NexusEngineRepository repository;
  final String? initialLeftText;
  final String? initialRightText;
  final String? initialLeftLabel;
  final String? initialRightLabel;

  @override
  State<_TextDiffDialog> createState() => _TextDiffDialogState();
}

class _TextDiffDialogState extends State<_TextDiffDialog> {
  static const Set<String> _textExts = {'txt', 'md', 'csv', 'tsv', 'log', 'json'};

  List<RichSearchHitDto> _files = const [];
  int? _leftFileId;
  int? _rightFileId;
  String _leftText = '';
  String _rightText = '';
  bool _loadingFiles = false;
  bool _loadingDiff = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _leftText = widget.initialLeftText ?? '';
    _rightText = widget.initialRightText ?? '';
    if (widget.repository.isEngineLinked) {
      _loadFiles();
    }
  }

  Future<void> _loadFiles() async {
    setState(() => _loadingFiles = true);
    try {
      final page = await widget.repository.scopedSearch(
        const ScopedSearchQueryDto(modalities: ['documents'], limit: 100),
      );
      final textFiles = page.hits
          .where((h) => _textExts.contains(h.ext.toLowerCase()))
          .toList(growable: false);
      if (!mounted) return;
      setState(() {
        _files = textFiles;
        _loadingFiles = false;
        if (widget.initialLeftText == null && textFiles.isNotEmpty) {
          _leftFileId = textFiles.first.fileId;
        }
        if (widget.initialRightText == null && textFiles.length >= 2) {
          _rightFileId = textFiles[1].fileId;
        }
      });
      if (widget.initialLeftText == null && _leftFileId != null) {
        await _loadSide(isLeft: true, fileId: _leftFileId!);
      }
      if (widget.initialRightText == null && _rightFileId != null) {
        await _loadSide(isLeft: false, fileId: _rightFileId!);
      }
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loadingFiles = false;
        _error = e.toString();
      });
    }
  }

  Future<void> _loadSide({required bool isLeft, required int fileId}) async {
    setState(() {
      _loadingDiff = true;
      _error = null;
    });
    try {
      final preview = await widget.repository.previewFile(fileId);
      final content = switch (preview) {
        TextFilePreviewDto t => t.text,
        _ => '[Non-text file preview — select a UTF-8 text or markdown file]',
      };
      if (!mounted) return;
      setState(() {
        if (isLeft) {
          _leftFileId = fileId;
          _leftText = content;
        } else {
          _rightFileId = fileId;
          _rightText = content;
        }
        _loadingDiff = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loadingDiff = false;
        _error = e.toString();
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final semantic = Theme.of(context).extension<NexusSemanticColors>()!;
    final scheme = Theme.of(context).colorScheme;
    final rows = computeSideBySideDiff(_leftText, _rightText);
    final addedCount = rows
        .where((r) => r.kind == DiffRowKind.added || r.kind == DiffRowKind.changed)
        .length;
    final removedCount = rows
        .where(
          (r) => r.kind == DiffRowKind.removed || r.kind == DiffRowKind.changed,
        )
        .length;

    return Dialog(
      insetPadding: const EdgeInsets.all(20),
      child: SizedBox(
        width: 960,
        height: 620,
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  Icon(Icons.compare_arrows_outlined,
                      color: surfaces.accentPrimary),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      'Side-by-Side Diff & Snapshot Compare',
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                  ),
                  NexusStatusPill(
                    icon: Icons.add,
                    label: '+$addedCount',
                    color: semantic.success,
                  ),
                  const SizedBox(width: 6),
                  NexusStatusPill(
                    icon: Icons.remove,
                    label: '-$removedCount',
                    color: scheme.error,
                  ),
                  const SizedBox(width: 8),
                  IconButton(
                    tooltip: 'Close',
                    onPressed: () => Navigator.of(context).pop(),
                    icon: const Icon(Icons.close),
                  ),
                ],
              ),
              const SizedBox(height: 10),
              if (_files.isNotEmpty)
                Row(
                  children: [
                    Expanded(
                      child: DropdownButtonFormField<int>(
                        key: const ValueKey('diff-left-picker'),
                        initialValue: _leftFileId,
                        isExpanded: true,
                        decoration: InputDecoration(
                          labelText: widget.initialLeftLabel ?? 'Original / Left',
                          isDense: true,
                        ),
                        items: _files
                            .map(
                              (f) => DropdownMenuItem(
                                value: f.fileId,
                                child: Text(
                                  f.displayName,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            )
                            .toList(growable: false),
                        onChanged: (v) {
                          if (v != null) _loadSide(isLeft: true, fileId: v);
                        },
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: DropdownButtonFormField<int>(
                        key: const ValueKey('diff-right-picker'),
                        initialValue: _rightFileId,
                        isExpanded: true,
                        decoration: InputDecoration(
                          labelText:
                              widget.initialRightLabel ?? 'Modified / Right',
                          isDense: true,
                        ),
                        items: _files
                            .map(
                              (f) => DropdownMenuItem(
                                value: f.fileId,
                                child: Text(
                                  f.displayName,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            )
                            .toList(growable: false),
                        onChanged: (v) {
                          if (v != null) _loadSide(isLeft: false, fileId: v);
                        },
                      ),
                    ),
                  ],
                ),
              if (_loadingFiles || _loadingDiff) ...[
                const SizedBox(height: 8),
                const LinearProgressIndicator(),
              ],
              if (_error != null) ...[
                const SizedBox(height: 8),
                Text(_error!, style: TextStyle(color: scheme.error)),
              ],
              const SizedBox(height: 10),
              Expanded(
                child: DecoratedBox(
                  decoration: BoxDecoration(
                    color: surfaces.surface,
                    borderRadius: BorderRadius.circular(NexusTokens.radiusMd),
                    border: Border.all(color: surfaces.hairline),
                  ),
                  child: ListView.builder(
                    itemCount: rows.length,
                    itemBuilder: (context, index) {
                      final r = rows[index];
                      final (leftBg, rightBg) = switch (r.kind) {
                        DiffRowKind.same => (Colors.transparent, Colors.transparent),
                        DiffRowKind.added => (
                            Colors.transparent,
                            semantic.success.withValues(alpha: 0.14),
                          ),
                        DiffRowKind.removed => (
                            scheme.error.withValues(alpha: 0.14),
                            Colors.transparent,
                          ),
                        DiffRowKind.changed => (
                            Colors.amber.withValues(alpha: 0.14),
                            Colors.amber.withValues(alpha: 0.14),
                          ),
                      };
                      return IntrinsicHeight(
                        child: Row(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            Expanded(
                              child: _DiffCell(
                                lineNo: r.leftLineNo,
                                text: r.leftText,
                                bg: leftBg,
                              ),
                            ),
                            VerticalDivider(width: 1, color: surfaces.hairline),
                            Expanded(
                              child: _DiffCell(
                                lineNo: r.rightLineNo,
                                text: r.rightText,
                                bg: rightBg,
                              ),
                            ),
                          ],
                        ),
                      );
                    },
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _DiffCell extends StatelessWidget {
  const _DiffCell({
    required this.lineNo,
    required this.text,
    required this.bg,
  });

  final int? lineNo;
  final String text;
  final Color bg;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return ColoredBox(
      color: bg,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            SizedBox(
              width: 30,
              child: Text(
                lineNo?.toString() ?? '',
                style: TextStyle(
                  fontFamily: 'monospace',
                  fontSize: 11,
                  color: scheme.onSurfaceVariant,
                ),
              ),
            ),
            Expanded(
              child: Text(
                text,
                style: const TextStyle(fontFamily: 'monospace', fontSize: 12),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
