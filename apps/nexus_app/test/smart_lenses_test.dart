import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/features/views/smart_lenses_view.dart';

class _FakeSmartLensRepo extends UnlinkedEngineRepository {
  @override
  bool get isEngineLinked => true;

  @override
  Future<List<RootDto>> listRoots() async => const [];

  @override
  Future<List<SmartLensBucketDto>> listSmartLenses({
    int maxItemsPerLens = 50,
  }) async =>
      const [
        SmartLensBucketDto(
          id: 'finance_invoices',
          title: 'Finance & Invoices',
          description: 'Invoices, receipts, budgets, and tax statements.',
          fileCount: 1,
          totalBytes: 2048,
          files: [
            FileRef(
              id: 7,
              rootId: 'r1',
              relPath: 'invoice_2026.pdf',
              displayName: 'invoice_2026.pdf',
              ext: 'pdf',
              mime: 'application/pdf',
              sizeBytes: 2048,
              mtimeMs: 1730000000000,
              availability: Availability.online,
              tags: [],
            ),
          ],
        ),
        SmartLensBucketDto(
          id: 'code_devops',
          title: 'Code & DevOps',
          description: 'Source code, configs, Dockerfiles, and scripts.',
          fileCount: 0,
          totalBytes: 0,
        ),
      ];
}

void main() {
  testWidgets('SmartLensesView displays lens cards and drills into files',
      (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(body: SmartLensesView(repository: _FakeSmartLensRepo())),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('Finance & Invoices'), findsOneWidget);
    expect(find.text('Code & DevOps'), findsOneWidget);
    expect(find.text('2.0 KiB'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('smart-lens-finance_invoices')));
    await tester.pumpAndSettle();
    expect(find.text('invoice_2026.pdf'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('smart-lens-back')));
    await tester.pumpAndSettle();
    expect(find.text('Smart Lenses'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
