import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_repository.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/shared/widgets/thumbnail_cache.dart';

class _CountingThumbRepo extends UnlinkedEngineRepository {
  int calls = 0;

  @override
  bool get isEngineLinked => true;

  @override
  Future<ThumbnailDto> getOrGenerateThumbnail(int fileId, {int maxPx = 320}) async {
    calls++;
    return ThumbnailDto(
      fileId: fileId,
      cacheKey: '000000000000000000000001',
      cachePath: r'C:\AppData\NEXUS\thumbs\nonexistent.png',
      sourcePath: r'C:\Users\demo\Downloads\photo.jpg',
      kind: 'image_source',
      ext: 'jpg',
      maxPx: maxPx,
    );
  }
}

void main() {
  test('ThumbnailDto.resolvedDisplayPath prefers sourcePath for image_source and cachePath only for cached', () {
    const imgSource = ThumbnailDto(
      fileId: 1,
      cacheKey: 'abc',
      cachePath: r'C:\thumbs\slot_not_written_yet.png',
      sourcePath: r'C:\Downloads\pic.jpg',
      kind: 'image_source',
      ext: 'jpg',
      maxPx: 320,
    );
    expect(imgSource.resolvedDisplayPath, r'C:\Downloads\pic.jpg');

    const cached = ThumbnailDto(
      fileId: 2,
      cacheKey: 'def',
      cachePath: r'C:\thumbs\rendered.png',
      sourcePath: r'C:\Downloads\doc.pdf',
      kind: 'cached',
      ext: 'pdf',
      maxPx: 320,
    );
    expect(cached.resolvedDisplayPath, r'C:\thumbs\rendered.png');

    const pdfPending = ThumbnailDto(
      fileId: 3,
      cacheKey: 'ghi',
      cachePath: r'C:\thumbs\slot.png',
      sourcePath: r'C:\Downloads\doc.pdf',
      kind: 'pdf_client_render',
      ext: 'pdf',
      maxPx: 320,
    );
    expect(pdfPending.resolvedDisplayPath, isNull);

    const unavailable = ThumbnailDto(
      fileId: 4,
      cacheKey: 'jkl',
      cachePath: r'C:\thumbs\slot.png',
      sourcePath: r'C:\Downloads\readme.txt',
      kind: 'unavailable',
      ext: 'txt',
      maxPx: 320,
    );
    expect(unavailable.resolvedDisplayPath, isNull);
  });

  test('ThumbnailLookupCache memoizes repeated lookups per repository', () async {
    ThumbnailLookupCache.clear();
    final repo = _CountingThumbRepo();
    final a = await ThumbnailLookupCache.getOrFetch(repo, 42, maxPx: 320);
    final b = await ThumbnailLookupCache.getOrFetch(repo, 42, maxPx: 320);
    expect(a.sourcePath, b.sourcePath);
    expect(repo.calls, 1);
  });
}
