import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_preview_dto.dart';

void main() {
  test('decodes all 5 FilePreviewDto variants accurately', () {
    final text = FilePreviewDto.fromJson(jsonDecode(
      '{"kind":"text","file_id":1,"mime":"text/markdown","chunks":[{"text":"# Hi","untrusted":true}],'
      '"headings":["Hi"],"row_count":null,"has_warnings":false,"untrusted":true}',
    ) as Map<String, dynamic>) as TextFilePreviewDto;
    expect(text.text, '# Hi');
    expect(text.untrusted, isTrue);

    final img = FilePreviewDto.fromJson(jsonDecode(
      '{"kind":"image_header","file_id":2,"format":"jpeg","width":1920,"height":1080,"safe_for_decode":true,"warning":null}',
    ) as Map<String, dynamic>) as ImageHeaderPreviewDto;
    expect(img.width, 1920);
    expect(img.format, 'jpeg');

    final pdf = FilePreviewDto.fromJson(jsonDecode(
      '{"kind":"pdf_header","file_id":3,"version":"1.7","encrypted_hint":false,"estimated_pages":4,"is_page_count_exact":false,"truncated":false,"note":"header"}',
    ) as Map<String, dynamic>) as PdfHeaderPreviewDto;
    expect(pdf.estimatedPages, 4);

    final av = FilePreviewDto.fromJson(jsonDecode(
      '{"kind":"audio_video_header","file_id":4,"format":"wav","media_kind":"audio","duration_ms":3500,"sample_rate_hz":44100,"channels":2,"safe_for_decode":true,"note":null}',
    ) as Map<String, dynamic>) as AudioVideoHeaderPreviewDto;
    expect(av.sampleRateHz, 44100);

    final zip = FilePreviewDto.fromJson(jsonDecode(
      '{"kind":"archive_listing","file_id":5,"format":"zip","total_entries":1,"total_uncompressed_bytes":120,'
      '"entries":[{"path":"a.txt","compressed_bytes":50,"uncompressed_bytes":120,"is_dir":false}],"truncated":false}',
    ) as Map<String, dynamic>) as ArchiveListingPreviewDto;
    expect(zip.entries.single.path, 'a.txt');
  });
}
