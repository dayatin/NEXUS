import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/automation_views.dart';
import 'package:nexus_app/shared/widgets/text_diff_modal.dart';

class _TimeMachineFakeRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async {
    final now = DateTime.now();
    return [
      AuditDto(
        id: 1,
        actor: 'user',
        action: 'save_edit_session',
        target: 'notes.md',
        outcome: 'ok',
        createdAtMs: now.millisecondsSinceEpoch,
      ),
      AuditDto(
        id: 2,
        actor: 'system',
        action: 'index_root',
        target: 'r1',
        outcome: 'ok',
        createdAtMs: now.subtract(const Duration(days: 1)).millisecondsSinceEpoch,
      ),
      AuditDto(
        id: 3,
        actor: 'system',
        action: 'cleanup_move',
        target: 'old.tmp',
        outcome: 'ok',
        createdAtMs: now.subtract(const Duration(days: 4)).millisecondsSinceEpoch,
      ),
    ];
  }

  @override
  Future<SearchPageDto> scopedSearch(ScopedSearchQueryDto query) async =>
      const SearchPageDto(
        totalHits: 2,
        hits: [
          RichSearchHitDto(
            fileId: 1,
            displayName: 'v1.md',
            relPath: 'v1.md',
            rootId: 'r1',
            ext: 'md',
            score: 1.0,
          ),
          RichSearchHitDto(
            fileId: 2,
            displayName: 'v2.md',
            relPath: 'v2.md',
            rootId: 'r1',
            ext: 'md',
            score: 1.0,
          ),
        ],
      );

  @override
  Future<FilePreviewDto> previewFile(int fileId, {int maxBytes = 4194304}) async =>
      TextFilePreviewDto(
        fileId: fileId,
        mime: 'text/markdown',
        text: fileId == 1
            ? 'line one\nold line\nline three'
            : 'line one\nnew line\nline three\nadded line',
        headings: const [],
        hasWarnings: false,
        untrusted: true,
      );
}

void main() {
  test('computeSideBySideDiff classifies same, changed, and added lines', () {
    final rows = computeSideBySideDiff(
      'alpha\nbeta\ngamma',
      'alpha\nBETA\ngamma\ndelta',
    );
    expect(rows.any((r) => r.kind == DiffRowKind.same && r.leftText == 'alpha'), isTrue);
    expect(rows.any((r) => r.kind == DiffRowKind.changed && r.rightText == 'BETA'), isTrue);
    expect(rows.any((r) => r.kind == DiffRowKind.added && r.rightText == 'delta'), isTrue);
  });

  testWidgets('NexusActivityView groups events into Today/Yesterday/This Week and opens diff',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: NexusActivityView(repository: _TimeMachineFakeRepo())),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Today'), findsOneWidget);
    expect(find.text('Yesterday'), findsOneWidget);
    expect(find.text('This Week'), findsOneWidget);
    expect(find.text('save_edit_session · ok'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('activity-open-diff')));
    await tester.pumpAndSettle();

    expect(find.text('Side-by-Side Diff & Snapshot Compare'), findsOneWidget);
    expect(find.text('old line'), findsOneWidget);
    expect(find.text('new line'), findsOneWidget);
    expect(find.text('added line'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
