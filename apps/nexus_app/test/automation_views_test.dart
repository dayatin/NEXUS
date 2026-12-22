import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/automation_views.dart';

class _AutoFakeRepo extends UnlinkedEngineRepository {
  bool failOnce = false;
  List<AuditDto> auditRows = const [
    AuditDto(
      id: 1,
      actor: 'workflow:wf-1',
      action: 'attach_rule_tag',
      target: 'file:1',
      outcome: 'blocked_untrusted',
      createdAtMs: 1734860000000,
    ),
  ];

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
          detail: sourceIsUntrustedContent
              ? 'Blocked by EC-16 untrusted-content firewall'
              : 'Would attach #$tag (dry_run=true)',
        ),
      ];

  @override
  Future<List<AuditDto>> listAuditLog({int limit = 50}) async {
    if (failOnce) {
      failOnce = false;
      throw const NexusError(
        code: NexusErrorCode.internal,
        message: 'audit busy',
        retryable: true,
      );
    }
    return auditRows;
  }
}

void main() {
  testWidgets('Workflows view shows unlinked state honestly', (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: const Scaffold(
          body: NexusWorkflowsView(repository: UnlinkedEngineRepository()),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Engine unlinked'), findsOneWidget);
  });

  testWidgets('Workflows view previews dry run and blocks untrusted EC-16 trigger',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(body: NexusWorkflowsView(repository: _AutoFakeRepo())),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('EC-16 Untrusted-content firewall active'), findsOneWidget);
    expect(find.text('attach_rule_tag'), findsOneWidget);

    await tester.enterText(find.widgetWithText(TextField, 'File ID'), '1');
    await tester.enterText(
      find.widgetWithText(TextField, 'Tag to attach'),
      'reviewed',
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Preview Dry Run'));
    await tester.pumpAndSettle();
    expect(find.text('attach_rule_tag → dry_run_preview'), findsOneWidget);

    await tester.tap(find.text('Simulate untrusted source (EC-16)'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Preview Dry Run'));
    await tester.pumpAndSettle();
    expect(find.text('attach_rule_tag → blocked_untrusted'), findsOneWidget);
  });

  testWidgets('Activity view handles error retry and renders blocked audit row',
      (tester) async {
    final repo = _AutoFakeRepo()..failOnce = true;
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.light(),
        home: Scaffold(body: NexusActivityView(repository: repo)),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.textContaining('audit busy'), findsOneWidget);
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('attach_rule_tag · blocked_untrusted'), findsOneWidget);
  });
}
