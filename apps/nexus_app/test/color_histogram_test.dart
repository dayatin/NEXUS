import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/theme/nexus_theme.dart';
import 'package:nexus_app/shared/widgets/color_histogram.dart';

void main() {
  test('computeHistogramFromRgba counts exact RGB and BT.709 luminance bins', () {
    // 4 pixels: pure red, pure green, pure blue, pure white.
    final rgba = Uint8List.fromList([
      255, 0, 0, 255,
      0, 255, 0, 255,
      0, 0, 255, 255,
      255, 255, 255, 255,
    ]);
    final data = computeHistogramFromRgba(rgba, width: 2, height: 2);
    expect(data.sampledPixels, 4);
    expect(data.red[255], 2); // red + white
    expect(data.red[0], 2); // green + blue
    expect(data.green[255], 2); // green + white
    expect(data.blue[255], 2); // blue + white
    expect(data.maxBin, 2);
    expect(data.meanLuminance, greaterThan(100));
    expect(data.meanLuminance, lessThan(160));
  });

  test('computeHistogramFromRgba handles empty RGBA buffer safely', () {
    final empty = computeHistogramFromRgba(Uint8List(0), width: 0, height: 0);
    expect(empty.sampledPixels, 0);
    expect(empty.maxBin, 0);
  });

  testWidgets('ColorHistogramView renders canvas and honest unavailable state',
      (tester) async {
    final data = computeHistogramFromRgba(
      Uint8List.fromList([200, 100, 50, 255, 10, 200, 150, 255]),
      width: 2,
      height: 1,
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: NexusTheme.dark(),
        home: Scaffold(
          body: Column(
            children: [
              ColorHistogramView(precomputed: data),
              const ColorHistogramView(imagePath: ''),
            ],
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('mv-color-histogram-canvas')), findsOneWidget);
    expect(find.text('Histogram unavailable for this image'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
