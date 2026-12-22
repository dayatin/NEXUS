import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/shared/widgets/pdf_reader_view_io.dart';

void main() {
  testWidgets('PdfReaderView mounts cleanly before viewer attaches', (tester) async {
    final f = File('${Directory.systemTemp.path}/nexus_pdf_mount_test.pdf');
    f.writeAsBytesSync('%PDF-1.4\n%%EOF\n'.codeUnits);
    addTearDown(() {
      if (f.existsSync()) f.deleteSync();
    });
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: PdfReaderView(absPath: f.path),
        ),
      ),
    );
    await tester.pump();
    expect(tester.takeException(), isNull);
    expect(find.byIcon(Icons.toc_outlined), findsOneWidget);
    expect(find.byIcon(Icons.search), findsOneWidget);
  });
}
