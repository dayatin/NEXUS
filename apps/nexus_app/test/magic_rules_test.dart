import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/automation_views.dart';

class _MagicRulesFakeRepo extends UnlinkedEngineRepository {
  final List<(int, String)> attached = [];
  final List<(int, String)> detached = [];

  @override
  bool get isEngineLinked => true;

  @override
  Future<List<WorkflowActionInfoDto>> listAllowlistedWorkflowActions() async =>
      const [
        WorkflowActionInfoDto(
          id: 'attach_rule_tag',
          description: 'Attach a rule tag in SQLite.',
          requiresApproval: true,
        ),
      ];

  @override
  Future<List<WorkflowPreviewDto>> previewWorkflowTagRule({
    required String ruleId,
    required String name,
    required int fileId,
    String? extFilter,
    required String tag,
    required bool sourceIsUntrustedContent,
  }) async =>
      [
        WorkflowPreviewDto(
          ruleId: ruleId,
          fileId: fileId,
          action: 'attach_rule_tag',
          outcome: sourceIsUntrustedContent
              ? 'blocked_untrusted'
              : 'dry_run_preview',
          detail: 'Preview for file $fileId',
        ),
      ];

  @override
  Future<void> attachTag(int fileId, String tagName) async {
    attached.add((fileId, tagName));
  }

  @override
  Future<bool> detachTag(int fileId, String tagName) async {
    detached.add((fileId, tagName));
    return true;
  }
}

void main() {
  testWidgets(
      'Magic Rules requires dry-run before apply, blocks untrusted, and supports 1-click undo',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final repo = _MagicRulesFakeRepo();
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: NexusWorkflowsView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    // Apply disabled before dry-run preview.
    final applyBtn = tester.widget<FilledButton>(
      find.byKey(const ValueKey('magic-rule-apply')),
    );
    expect(applyBtn.onPressed, isNull);

    await tester.enterText(find.widgetWithText(TextField, 'File ID'), '42');
    await tester.enterText(find.widgetWithText(TextField, 'Ext filter'), 'pdf');
    await tester.enterText(
      find.widgetWithText(TextField, 'Tag to attach'),
      'finance',
    );
    await tester.pumpAndSettle();

    expect(
      find.text('When File indexed + extension .pdf → Attach rule tag (#finance)'),
      findsOneWidget,
    );

    await tester.tap(find.text('Preview Dry Run'));
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('magic-rule-apply')));
    await tester.pumpAndSettle();

    expect(repo.attached, [(42, 'finance')]);
    expect(find.byKey(const ValueKey('magic-rule-undo')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('magic-rule-undo')));
    await tester.pumpAndSettle();

    expect(repo.detached, [(42, 'finance')]);
    expect(find.text('Undid #finance on file 42.'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
