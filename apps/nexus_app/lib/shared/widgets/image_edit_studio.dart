import 'dart:math' as math;
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
import '../../core/theme/nexus_theme.dart';
import 'image_bytes_loader.dart';
import 'image_copy_writer.dart';
import 'local_image_view.dart';
import 'media_viewer_overlay.dart';

/// Immutable non-destructive image adjustment specification (`Subphase 10.1.1`).
class ImageEditSpec {
  const ImageEditSpec({
    this.quarterTurns = 0,
    this.flipH = false,
    this.flipV = false,
    this.brightness = 0.0,
    this.contrast = 1.0,
    this.saturation = 1.0,
    this.resizeMaxEdge,
  });

  final int quarterTurns;
  final bool flipH;
  final bool flipV;
  final double brightness; // -0.5 .. +0.5
  final double contrast; // 0.5 .. 2.0
  final double saturation; // 0.0 .. 2.0
  final int? resizeMaxEdge; // null keeps original size

  bool get isIdentity =>
      quarterTurns % 4 == 0 &&
      !flipH &&
      !flipV &&
      brightness.abs() < 0.001 &&
      (contrast - 1.0).abs() < 0.001 &&
      (saturation - 1.0).abs() < 0.001 &&
      resizeMaxEdge == null;

  ImageEditSpec copyWith({
    int? quarterTurns,
    bool? flipH,
    bool? flipV,
    double? brightness,
    double? contrast,
    double? saturation,
    Object? resizeMaxEdge = _keepResize,
  }) =>
      ImageEditSpec(
        quarterTurns: quarterTurns ?? this.quarterTurns,
        flipH: flipH ?? this.flipH,
        flipV: flipV ?? this.flipV,
        brightness: brightness ?? this.brightness,
        contrast: contrast ?? this.contrast,
        saturation: saturation ?? this.saturation,
        resizeMaxEdge: resizeMaxEdge == _keepResize
            ? this.resizeMaxEdge
            : resizeMaxEdge as int?,
      );
}

const Object _keepResize = Object();

/// Computes a pure 4×5 RGBA [ColorFilter] matrix combining BT.709 saturation,
/// contrast, and brightness (`Subphase 10.1.1`).
List<double> buildEditColorMatrix(ImageEditSpec spec) {
  final s = spec.saturation.clamp(0.0, 2.0);
  const lumR = 0.2126;
  const lumG = 0.7152;
  const lumB = 0.0722;
  final invS = 1.0 - s;
  final sr = invS * lumR;
  final sg = invS * lumG;
  final sb = invS * lumB;

  final c = spec.contrast.clamp(0.5, 2.0);
  final t = (1.0 - c) * 127.5 + (spec.brightness.clamp(-0.5, 0.5) * 255.0);

  return <double>[
    (sr + s) * c, sg * c, sb * c, 0, t,
    sr * c, (sg + s) * c, sb * c, 0, t,
    sr * c, sg * c, (sb + s) * c, 0, t,
    0, 0, 0, 1, 0,
  ];
}

/// Renders an edited copy to PNG bytes via pure `dart:ui` canvas across
/// Windows, Linux, macOS, Android, and iOS (zero native C deps, zero original mutation).
Future<Uint8List?> renderEditedPngBytes(
  Uint8List sourceBytes,
  ImageEditSpec spec,
) async {
  ui.Codec? codec;
  ui.Image? srcImage;
  ui.Image? outImage;
  try {
    codec = await ui.instantiateImageCodec(sourceBytes);
    final frame = await codec.getNextFrame();
    srcImage = frame.image;

    var baseW = srcImage.width.toDouble();
    var baseH = srcImage.height.toDouble();
    if (spec.resizeMaxEdge != null && spec.resizeMaxEdge! > 0) {
      final maxEdge = math.max(baseW, baseH);
      if (maxEdge > spec.resizeMaxEdge!) {
        final scale = spec.resizeMaxEdge! / maxEdge;
        baseW = (baseW * scale).roundToDouble().clamp(1, maxEdge);
        baseH = (baseH * scale).roundToDouble().clamp(1, maxEdge);
      }
    }

    final turns = ((spec.quarterTurns % 4) + 4) % 4;
    final swap = turns == 1 || turns == 3;
    final outW = (swap ? baseH : baseW).round().clamp(1, 8192);
    final outH = (swap ? baseW : baseH).round().clamp(1, 8192);

    final recorder = ui.PictureRecorder();
    final canvas = Canvas(
      recorder,
      Rect.fromLTWH(0, 0, outW.toDouble(), outH.toDouble()),
    );

    canvas.translate(outW / 2, outH / 2);
    if (turns != 0) {
      canvas.rotate(turns * (math.pi / 2));
    }
    canvas.scale(spec.flipH ? -1.0 : 1.0, spec.flipV ? -1.0 : 1.0);

    final dst = Rect.fromCenter(
      center: Offset.zero,
      width: baseW,
      height: baseH,
    );
    final srcRect = Rect.fromLTWH(
      0,
      0,
      srcImage.width.toDouble(),
      srcImage.height.toDouble(),
    );
    final paint = Paint()
      ..filterQuality = FilterQuality.high
      ..colorFilter = ColorFilter.matrix(buildEditColorMatrix(spec));

    canvas.drawImageRect(srcImage, srcRect, dst, paint);
    final picture = recorder.endRecording();
    outImage = await picture.toImage(outW, outH);
    picture.dispose();
    final bd = await outImage.toByteData(format: ui.ImageByteFormat.png);
    return bd?.buffer.asUint8List();
  } catch (_) {
    return null;
  } finally {
    outImage?.dispose();
    srcImage?.dispose();
    codec?.dispose();
  }
}

/// Launches the non-destructive [ImageEditStudioDialog].
Future<String?> showImageEditStudio(
  BuildContext context, {
  required MediaViewerItem item,
  String? resolvedAbsPath,
}) {
  return showDialog<String>(
    context: context,
    barrierDismissible: false,
    builder: (_) => ImageEditStudioDialog(
      item: item,
      absPath: resolvedAbsPath ?? item.absPath,
    ),
  );
}

/// Non-destructive Image Edit & Resize Studio exporting strictly as a new copy
/// (`Subphase 10.1.1`).
class ImageEditStudioDialog extends StatefulWidget {
  const ImageEditStudioDialog({
    super.key,
    required this.item,
    this.absPath,
  });

  final MediaViewerItem item;
  final String? absPath;

  @override
  State<ImageEditStudioDialog> createState() => _ImageEditStudioDialogState();
}

class _ImageEditStudioDialogState extends State<ImageEditStudioDialog> {
  static const List<int?> _resizePresets = [null, 1920, 1280, 800];

  ImageEditSpec _spec = const ImageEditSpec();
  bool _saving = false;
  String? _error;

  Future<void> _saveCopy() async {
    final path = widget.absPath;
    if (path == null || path.isEmpty) {
      setState(
        () => _error = 'Original local file path unavailable for copy export.',
      );
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final raw = await loadImageBytesFromPath(path);
      if (raw == null || raw.isEmpty) {
        throw StateError('Could not read original image bytes.');
      }
      final png = await renderEditedPngBytes(raw, _spec);
      if (png == null || png.isEmpty) {
        throw StateError('Image encoding failed.');
      }
      final savedPath = await writeEditedImageCopy(
        sourcePath: path,
        pngBytes: png,
      );
      if (!mounted) return;
      Navigator.of(context).pop(savedPath);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _error = e.toString();
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final matrix = buildEditColorMatrix(_spec);
    final abs = widget.absPath;

    return Dialog(
      backgroundColor: const Color(0xFF141820),
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 920, maxHeight: 680),
        child: LayoutBuilder(
          builder: (context, constraints) {
            final isCompact = constraints.maxWidth < 680;
            final preview = Container(
              color: const Color(0xFF090C10),
              alignment: Alignment.center,
              padding: const EdgeInsets.all(16),
              child: ColorFiltered(
                colorFilter: ColorFilter.matrix(matrix),
                child: Transform(
                  alignment: Alignment.center,
                  transform: Matrix4.diagonal3Values(
                    _spec.flipH ? -1.0 : 1.0,
                    _spec.flipV ? -1.0 : 1.0,
                    1.0,
                  ),
                  child: RotatedBox(
                    key: ValueKey('edit-preview-turns-${_spec.quarterTurns % 4}'),
                    quarterTurns: _spec.quarterTurns,
                    child: (abs != null && abs.isNotEmpty)
                        ? LocalImagePreview(absPath: abs)
                        : Column(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              const Icon(Icons.image_outlined, size: 56),
                              const SizedBox(height: 8),
                              Text(widget.item.displayName),
                            ],
                          ),
                  ),
                ),
              ),
            );

            final controls = ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Text(
                  'Transform',
                  style: Theme.of(context).textTheme.labelLarge,
                ),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: [
                    IconButton.outlined(
                      key: const ValueKey('edit-rotate-left'),
                      tooltip: 'Rotate left',
                      icon: const Icon(Icons.rotate_left_rounded, size: 18),
                      onPressed: () => setState(
                        () => _spec = _spec.copyWith(
                          quarterTurns: (_spec.quarterTurns + 3) % 4,
                        ),
                      ),
                    ),
                    IconButton.outlined(
                      key: const ValueKey('edit-rotate-right'),
                      tooltip: 'Rotate right',
                      icon: const Icon(Icons.rotate_right_rounded, size: 18),
                      onPressed: () => setState(
                        () => _spec = _spec.copyWith(
                          quarterTurns: (_spec.quarterTurns + 1) % 4,
                        ),
                      ),
                    ),
                    IconButton.outlined(
                      key: const ValueKey('edit-flip-h'),
                      tooltip: 'Flip horizontal',
                      isSelected: _spec.flipH,
                      icon: const Icon(Icons.flip_rounded, size: 18),
                      onPressed: () => setState(
                        () => _spec = _spec.copyWith(flipH: !_spec.flipH),
                      ),
                    ),
                    IconButton.outlined(
                      key: const ValueKey('edit-flip-v'),
                      tooltip: 'Flip vertical',
                      isSelected: _spec.flipV,
                      icon: const RotatedBox(
                        quarterTurns: 1,
                        child: Icon(Icons.flip_rounded, size: 18),
                      ),
                      onPressed: () => setState(
                        () => _spec = _spec.copyWith(flipV: !_spec.flipV),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 16),
                _SliderRow(
                  key: const ValueKey('edit-brightness-slider'),
                  label: 'Brightness',
                  valueLabel: '${(_spec.brightness * 100).round()}%',
                  min: -0.5,
                  max: 0.5,
                  value: _spec.brightness,
                  onChanged: (v) => setState(
                    () => _spec = _spec.copyWith(brightness: v),
                  ),
                ),
                _SliderRow(
                  key: const ValueKey('edit-contrast-slider'),
                  label: 'Contrast',
                  valueLabel: '${(_spec.contrast * 100).round()}%',
                  min: 0.5,
                  max: 2.0,
                  value: _spec.contrast,
                  onChanged: (v) => setState(
                    () => _spec = _spec.copyWith(contrast: v),
                  ),
                ),
                _SliderRow(
                  key: const ValueKey('edit-saturation-slider'),
                  label: 'Saturation',
                  valueLabel: '${(_spec.saturation * 100).round()}%',
                  min: 0.0,
                  max: 2.0,
                  value: _spec.saturation,
                  onChanged: (v) => setState(
                    () => _spec = _spec.copyWith(saturation: v),
                  ),
                ),
                const SizedBox(height: 12),
                Text(
                  'Resize max edge',
                  style: Theme.of(context).textTheme.labelLarge,
                ),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: [
                    for (final p in _resizePresets)
                      ChoiceChip(
                        key: ValueKey('edit-resize-${p ?? 'orig'}'),
                        label: Text(p == null ? 'Original' : '${p}px'),
                        selected: _spec.resizeMaxEdge == p,
                        onSelected: (_) => setState(
                          () => _spec = _spec.copyWith(resizeMaxEdge: p),
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: 12),
                Text(
                  'Saves strictly as a new PNG copy; the original file is never modified.',
                  style: Theme.of(context).textTheme.bodySmall?.copyWith(
                        color: Theme.of(context).colorScheme.onSurfaceVariant,
                      ),
                ),
                if (_error != null) ...[
                  const SizedBox(height: 8),
                  Text(
                    _error!,
                    style: TextStyle(color: Theme.of(context).colorScheme.error),
                  ),
                ],
              ],
            );

            return Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 16,
                    vertical: 12,
                  ),
                  decoration: BoxDecoration(
                    border: Border(bottom: BorderSide(color: surfaces.hairline)),
                  ),
                  child: Row(
                    children: [
                      const Icon(Icons.edit_outlined, size: 18),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          'Edit copy — ${widget.item.displayName}',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                      ),
                      TextButton(
                        key: const ValueKey('edit-reset-btn'),
                        onPressed: _saving
                            ? null
                            : () => setState(() => _spec = const ImageEditSpec()),
                        child: const Text('Reset'),
                      ),
                      IconButton(
                        icon: const Icon(Icons.close_rounded, size: 18),
                        onPressed:
                            _saving ? null : () => Navigator.of(context).pop(),
                      ),
                    ],
                  ),
                ),
                Expanded(
                  child: isCompact
                      ? Column(
                          children: [
                            Expanded(flex: 3, child: preview),
                            Expanded(flex: 4, child: controls),
                          ],
                        )
                      : Row(
                          children: [
                            Expanded(flex: 3, child: preview),
                            Container(
                              width: 290,
                              decoration: BoxDecoration(
                                border: Border(
                                  left: BorderSide(color: surfaces.hairline),
                                ),
                              ),
                              child: controls,
                            ),
                          ],
                        ),
                ),
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 16,
                    vertical: 10,
                  ),
                  decoration: BoxDecoration(
                    border: Border(top: BorderSide(color: surfaces.hairline)),
                  ),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      TextButton(
                        onPressed:
                            _saving ? null : () => Navigator.of(context).pop(),
                        child: const Text('Cancel'),
                      ),
                      const SizedBox(width: 8),
                      FilledButton.icon(
                        key: const ValueKey('edit-save-copy-btn'),
                        onPressed: _saving ? null : _saveCopy,
                        icon: _saving
                            ? const SizedBox(
                                width: 14,
                                height: 14,
                                child: CircularProgressIndicator(strokeWidth: 2),
                              )
                            : const Icon(Icons.save_alt_rounded, size: 16),
                        label: const Text('Save as Copy'),
                      ),
                    ],
                  ),
                ),
              ],
            );
          },
        ),
      ),
    );
  }
}

class _SliderRow extends StatelessWidget {
  const _SliderRow({
    super.key,
    required this.label,
    required this.valueLabel,
    required this.min,
    required this.max,
    required this.value,
    required this.onChanged,
  });

  final String label;
  final String valueLabel;
  final double min;
  final double max;
  final double value;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(label, style: Theme.of(context).textTheme.labelMedium),
            Text(
              valueLabel,
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: Theme.of(context).colorScheme.onSurfaceVariant,
                  ),
            ),
          ],
        ),
        Slider(min: min, max: max, value: value, onChanged: onChanged),
      ],
    );
  }
}
