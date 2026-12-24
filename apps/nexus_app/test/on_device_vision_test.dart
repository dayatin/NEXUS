import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/bridge/on_device_vision_bridge.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/on_device_ai_settings_card.dart';

void main() {
  test('OnDeviceVisionResult decodes OCR text and sorted labels safely', () {
    final res = OnDeviceVisionResult.fromMap({
      'available': true,
      'ocrText': '  Invoice #1042 Total \$50  ',
      'labels': [
        {'text': 'Car', 'confidence': 0.92},
        {'text': '', 'confidence': 0.99},
        {'text': 'Vehicle', 'confidence': 0.81},
      ],
    });
    expect(res.available, isTrue);
    expect(res.hasContent, isTrue);
    expect(res.ocrText, 'Invoice #1042 Total \$50');
    expect(res.labels.length, 2);
    expect(res.labels.first.text, 'Car');
    expect(res.labels.first.confidence, closeTo(0.92, 0.001));
  });

  test('OnDeviceVisionResult decodes dominant colors cleanly and marks hasContent', () {
    final res = OnDeviceVisionResult.fromMap({
      'available': true,
      'ocrText': '',
      'labels': const [],
      'colors': ['Yellow', '  GREEN  ', ''],
    });
    expect(res.available, isTrue);
    expect(res.hasContent, isTrue);
    expect(res.colors, ['yellow', 'green']);
  });

  test('analyzeImageOnDevice reports honest unavailable on non-Android host', () async {
    final res = await analyzeImageOnDevice('/tmp/sample.jpg');
    expect(res.available, isFalse);
    expect(res.hasContent, isFalse);
  });

  testWidgets('OnDeviceAiSettingsCard defaults off and toggles opt-in state cleanly',
      (tester) async {
    var enabled = false;
    await tester.pumpWidget(
      StatefulBuilder(
        builder: (context, setState) => MaterialApp(
          theme: NexusTheme.dark(),
          home: Scaffold(
            body: OnDeviceAiSettingsCard(
              enabled: enabled,
              onChanged: (v) => setState(() => enabled = v),
            ),
          ),
        ),
      ),
    );

    expect(find.textContaining('Off by default'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('on-device-ai-switch')));
    await tester.pumpAndSettle();
    expect(enabled, isTrue);
    expect(find.textContaining('Enabled — tap Scan Photos Now'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
