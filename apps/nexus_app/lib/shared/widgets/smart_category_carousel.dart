import 'package:flutter/material.dart';
import '../../core/contracts/nexus_repository.dart';
import '../../core/contracts/nexus_service_dtos.dart';
import '../../core/theme/nexus_theme.dart';
import 'scaled_thumb_image.dart';
import 'thumbnail_cache.dart';

/// Zero-move virtual gallery category bucket (`Subphase 7.1.1`).
enum PhotoSmartCategory {
  people('People', Icons.people_outline),
  nature('Nature', Icons.landscape_outlined),
  screenshots('Screenshots', Icons.screenshot_outlined),
  documents('Documents', Icons.description_outlined),
  receipts('Receipts', Icons.receipt_long_outlined),
  camera('Camera', Icons.camera_alt_outlined);

  const PhotoSmartCategory(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Deterministic zero-move keyword classifier mapping a media item into virtual gallery categories.
///
/// Honest baseline: uses filename/path hints only — never fabricates face recognition.
Set<PhotoSmartCategory> classifyPhotoSmartCategories(MediaTimelineItemDto item) {
  final text = '${item.relPath} ${item.displayName}'.toLowerCase();
  final out = <PhotoSmartCategory>{};
  if (_containsAny(text, const [
    'people',
    'person',
    'portrait',
    'selfie',
    'family',
    'friends',
    'wedding',
    'group',
  ])) {
    out.add(PhotoSmartCategory.people);
  }
  if (_containsAny(text, const [
    'nature',
    'sunset',
    'sunrise',
    'mountain',
    'beach',
    'forest',
    'flower',
    'sky',
    'tree',
    'park',
    'garden',
    'butterfly',
    'dog',
    'cat',
    'bird',
    'animal',
  ])) {
    out.add(PhotoSmartCategory.nature);
  }
  if (_containsAny(text, const [
    'screenshot',
    'screen_shot',
    'screen-shot',
    'screengrab',
    'capture',
    'snip',
  ])) {
    out.add(PhotoSmartCategory.screenshots);
  }
  if (_containsAny(text, const [
    'document',
    'scan',
    'contract',
    'passport',
    'license',
    'cheque',
    'check',
    'statement',
    'tax',
    'invoice',
    'policy',
    'id_card',
  ])) {
    out.add(PhotoSmartCategory.documents);
  }
  if (_containsAny(text, const [
    'receipt',
    'bill',
    'invoice',
    'order',
    'payment',
    'ticket',
  ])) {
    out.add(PhotoSmartCategory.receipts);
  }
  if (_containsAny(text, const [
    'camera',
    'dcim',
    'dsc',
    'pxl_',
    'img_',
    'img-',
    'photo_',
  ])) {
    out.add(PhotoSmartCategory.camera);
  }
  return out;
}

bool _containsAny(String haystack, List<String> needles) {
  for (final n in needles) {
    if (haystack.contains(n)) return true;
  }
  return false;
}

class SmartCategoryBucket {
  const SmartCategoryBucket({
    required this.category,
    required this.coverItem,
    required this.count,
  });

  final PhotoSmartCategory category;
  final MediaTimelineItemDto coverItem;
  final int count;
}

/// Horizontal rounded-square smart category strip modeled on the Gallery reference UI (`Subphase 7.1.1`).
class SmartCategoryCarousel extends StatelessWidget {
  const SmartCategoryCarousel({
    super.key,
    required this.buckets,
    required this.selected,
    required this.repository,
    required this.onSelect,
  });

  final List<SmartCategoryBucket> buckets;
  final PhotoSmartCategory? selected;
  final NexusEngineRepository repository;
  final ValueChanged<PhotoSmartCategory?> onSelect;

  @override
  Widget build(BuildContext context) {
    if (buckets.isEmpty) return const SizedBox.shrink();
    return SizedBox(
      height: 122,
      child: ListView.separated(
        key: const ValueKey('smart-category-carousel'),
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(
          horizontal: NexusTokens.spaceLg,
          vertical: NexusTokens.spaceSm,
        ),
        itemCount: buckets.length,
        separatorBuilder: (_, _) => const SizedBox(width: 12),
        itemBuilder: (context, index) {
          final b = buckets[index];
          final active = selected == b.category;
          return _SmartCategoryTile(
            bucket: b,
            active: active,
            repository: repository,
            onTap: () => onSelect(active ? null : b.category),
          );
        },
      ),
    );
  }
}

class _SmartCategoryTile extends StatefulWidget {
  const _SmartCategoryTile({
    required this.bucket,
    required this.active,
    required this.repository,
    required this.onTap,
  });

  final SmartCategoryBucket bucket;
  final bool active;
  final NexusEngineRepository repository;
  final VoidCallback onTap;

  @override
  State<_SmartCategoryTile> createState() => _SmartCategoryTileState();
}

class _SmartCategoryTileState extends State<_SmartCategoryTile> {
  Future<ThumbnailDto>? _thumbFuture;

  @override
  void initState() {
    super.initState();
    _initThumb();
  }

  @override
  void didUpdateWidget(covariant _SmartCategoryTile oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.bucket.coverItem.fileId != widget.bucket.coverItem.fileId) {
      _initThumb();
    }
  }

  void _initThumb() {
    if (widget.repository.isEngineLinked) {
      _thumbFuture = ThumbnailLookupCache.getOrFetch(
        widget.repository,
        widget.bucket.coverItem.fileId,
        maxPx: 200,
      );
    } else {
      _thumbFuture = null;
    }
  }

  @override
  Widget build(BuildContext context) {
    final surfaces = NexusSurfaceColors.of(context);
    final scheme = Theme.of(context).colorScheme;
    final b = widget.bucket;
    final fallback = ColoredBox(
      color: surfaces.elevated,
      child: Center(
        child: Icon(
          b.category.icon,
          size: 30,
          color: widget.active
              ? surfaces.accentPrimary
              : scheme.onSurfaceVariant,
        ),
      ),
    );

    return InkWell(
      key: ValueKey('smart-cat-${b.category.name}'),
      onTap: widget.onTap,
      borderRadius: BorderRadius.circular(16),
      child: SizedBox(
        width: 82,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            AnimatedContainer(
              duration: const Duration(milliseconds: 140),
              width: 78,
              height: 78,
              padding: widget.active ? const EdgeInsets.all(2) : EdgeInsets.zero,
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(16),
                border: Border.all(
                  color: widget.active
                      ? surfaces.accentPrimary
                      : surfaces.hairline,
                  width: widget.active ? 2 : 1,
                ),
              ),
              child: ClipRRect(
                borderRadius: BorderRadius.circular(widget.active ? 13 : 15),
                child: Stack(
                  fit: StackFit.expand,
                  children: [
                    if (_thumbFuture == null)
                      fallback
                    else
                      FutureBuilder<ThumbnailDto>(
                        future: _thumbFuture,
                        builder: (context, snap) {
                          final path = snap.data?.resolvedDisplayPath;
                          if (path == null) {
                            return fallback;
                          }
                          return buildScaledThumbImage(
                            path: path,
                            cacheWidth: 200,
                            fallback: fallback,
                          );
                        },
                      ),
                    const IgnorePointer(
                      child: DecoratedBox(
                        decoration: BoxDecoration(
                          gradient: LinearGradient(
                            begin: Alignment.topCenter,
                            end: Alignment.bottomCenter,
                            stops: [0.55, 1.0],
                            colors: [
                              Colors.transparent,
                              Color(0xAA000000),
                            ],
                          ),
                        ),
                      ),
                    ),
                    Positioned(
                      right: 5,
                      bottom: 5,
                      child: Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 5,
                          vertical: 1,
                        ),
                        decoration: BoxDecoration(
                          color: Colors.black.withValues(alpha: 0.62),
                          borderRadius: BorderRadius.circular(8),
                        ),
                        child: Text(
                          '${b.count}',
                          style: const TextStyle(
                            color: Colors.white,
                            fontSize: 10,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 5),
            Text(
              b.category.label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: widget.active
                        ? surfaces.accentPrimary
                        : scheme.onSurface,
                    fontWeight:
                        widget.active ? FontWeight.w700 : FontWeight.w500,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
