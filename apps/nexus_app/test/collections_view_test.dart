import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/collections_view.dart';

class _OrgFakeRepo extends UnlinkedEngineRepository {
  _OrgFakeRepo();

  List<CollectionDto> cols = [];
  final Map<int, List<String>> tagsByFile = {1: ['existing']};
  List<DuplicateGroupDto> dupes = const [
    DuplicateGroupDto(
      digestHex: 'abcdef0123456789abcdef0123456789',
      fileIds: [2, 3],
      reclaimableBytes: 4096,
    ),
  ];
  List<AuditDto> audit = const [
    AuditDto(
      id: 1,
      actor: 'user',
      action: 'save_edit',
      target: 'notes.md',
      outcome: 'ok',
      createdAtMs: 1734860000000,
    ),
  ];
  bool failOnce = false;

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<CollectionDto>> listCollections() async {
    if (failOnce) {
      failOnce = false;
      throw const NexusError(
        code: NexusErrorCode.internal,
        message: 'db locked',
        retryable: true,
      );
    }
    return List.of(cols);
  }

  @override
  Future<void> createCollection(CollectionDto collection) async {
    cols.add(collection);
  }

  @override
  Future<bool> deleteCollection(String id) async {
    final before = cols.length;
    cols.removeWhere((c) => c.id == id);
    return cols.length != before;
  }

  @override
  Future<List<String>> listTagsForFile(int fileId) async =>
      List.of(tagsByFile[fileId] ?? const []);

  @override
  Future<void> attachTag(int fileId, String tagName) async {
    final list = tagsByFile.putIfAbsent(fileId, () => []);
    if (!list.contains(tagName)) list.add(tagName);
  }

  @override
  Future<bool> detachTag(int fileId, String tagName) async =>
      tagsByFile[fileId]?.remove(tagName) ?? false;

  @override
  Future<List<DuplicateGroupDto>> findDuplicates() async => dupes;

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async => audit;
}

void main() {
  testWidgets('Collections view shows honest unlinked state', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: const Scaffold(
          body: NexusCollectionsView(repository: UnlinkedEngineRepository()),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Engine unlinked'), findsOneWidget);
    expect(find.text('No mock data shown'), findsOneWidget);
  });

  testWidgets(
      'Collections view handles error retry, collections CRUD, tags, read-only duplicates & history',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _OrgFakeRepo()..failOnce = true;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(body: NexusCollectionsView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.textContaining('db locked'), findsOneWidget);
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('No collections yet'), findsOneWidget);

    await tester.enterText(
      find.widgetWithText(TextField, 'Collection name'),
      'Invoices',
    );
    await tester.tap(find.text('Smart rule'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Rule JSON'),
      '{"ext":"pdf"}',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Create'));
    await tester.pumpAndSettle();
    expect(find.text('Invoices'), findsOneWidget);

    await tester.tap(find.byTooltip('Delete collection'));
    await tester.pumpAndSettle();
    expect(find.text('No collections yet'), findsOneWidget);

    // Tags tab
    await tester.tap(find.text('Tags'));
    await tester.pumpAndSettle();
    await tester.enterText(find.widgetWithText(TextField, 'File ID'), '1');
    await tester.pumpAndSettle();
    await tester.tap(find.text('Load Tags'));
    await tester.pumpAndSettle();
    expect(find.text('#existing'), findsOneWidget);

    await tester.enterText(find.widgetWithText(TextField, 'New tag'), 'finance');
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilledButton, 'Attach Tag'));
    await tester.pumpAndSettle();
    expect(find.text('#finance'), findsOneWidget);

    // Duplicates tab (read-only)
    await tester.tap(find.text('Duplicates (1)'));
    await tester.pumpAndSettle();
    expect(find.text('Read-only review'), findsOneWidget);
    expect(find.textContaining('4.0 KiB reclaimable'), findsOneWidget);

    // History tab
    await tester.tap(find.text('History (1)'));
    await tester.pumpAndSettle();
    expect(find.text('save_edit (ok)'), findsOneWidget);
  });
}
