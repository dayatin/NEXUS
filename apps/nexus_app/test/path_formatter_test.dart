import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/contracts/nexus_contracts.dart';
import 'package:nexus_app/core/contracts/nexus_service_dtos.dart';
import 'package:nexus_app/core/contracts/path_formatter.dart';

void main() {
  const roots = [
    RootDto(
      id: 'root-downloads-1797946139038',
      label: 'Downloads',
      canonicalUri: 'file:///C:/Users/daya/Downloads',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1797946139038,
    ),
    RootDto(
      id: 'root-d-drive-1797946139999',
      label: 'Work (D:)',
      canonicalUri: 'D:/Work',
      availability: Availability.online,
      syncEnabled: false,
      createdAtMs: 1797946139999,
    ),
  ];

  test('replaces registered root ID prefix with friendly label', () {
    expect(
      formatFriendlyPath(
        'root-downloads-1797946139038/reports/q4.pdf',
        roots,
      ),
      'Downloads / reports / q4.pdf',
    );
    expect(
      formatFriendlyPath('root-downloads-1797946139038', roots),
      'Downloads',
    );
  });

  test('replaces canonical URI and Windows backslash paths', () {
    expect(
      formatFriendlyPath(r'C:\Users\daya\Downloads\notes\todo.md', roots),
      'Downloads / notes / todo.md',
    );
    expect(
      formatFriendlyPath('d:/work/projects/nexus.rs', roots),
      'Work (D:) / projects / nexus.rs',
    );
  });

  test('prettifies generated timestamped root IDs even when roots list is empty', () {
    expect(
      formatFriendlyPath('root-downloads-1797946139038/book_title.pdf', const []),
      'Downloads / book_title.pdf',
    );
    expect(
      formatFriendlyPath('root-my-photos-1797946139038/2026/trip.jpg', const []),
      'My Photos / 2026 / trip.jpg',
    );
  });

  test('formats root labels cleanly and handles empty strings', () {
    expect(formatFriendlyPath('', roots), '');
    expect(formatFriendlyRootLabel('root-downloads-1797946139038', roots), 'Downloads');
    expect(formatFriendlyRootLabel('root-downloads-1797946139038', const []), 'Downloads');
    expect(formatFriendlyRootLabel('custom-id', const []), 'custom-id');
  });
}
