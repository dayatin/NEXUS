import 'package:flutter_test/flutter_test.dart';
import 'package:nexus_app/core/platform/platform_profile.dart';

void main() {
  test('All 6 platform profiles match PLATFORM_MATRIX.md honesty rules', () {
    expect(NexusPlatformKind.values.length, 6);

    final web = PlatformCapabilityProfile.forKind(NexusPlatformKind.web);
    expect(web.liveWatching, CapabilityTier.unsupported);
    expect(web.heavyVideoTranscode, CapabilityTier.unsupported);
    expect(web.filesystemAccess, CapabilityTier.degraded);

    final ios = PlatformCapabilityProfile.forKind(NexusPlatformKind.ios);
    expect(ios.filesystemAccess, CapabilityTier.scoped);
    expect(ios.signingRequiredForNormalInstall, isTrue);

    final macos = PlatformCapabilityProfile.forKind(NexusPlatformKind.macos);
    expect(macos.filesystemAccess, CapabilityTier.full);
    expect(macos.signingRequiredForNormalInstall, isTrue);

    final win = PlatformCapabilityProfile.forKind(NexusPlatformKind.windows);
    expect(win.filesystemAccess, CapabilityTier.full);
    expect(win.signingRequiredForNormalInstall, isTrue);

    final linux = PlatformCapabilityProfile.forKind(NexusPlatformKind.linux);
    expect(linux.osKeystore, CapabilityTier.scoped);
    expect(linux.signingRequiredForNormalInstall, isFalse);

    final android = PlatformCapabilityProfile.forKind(NexusPlatformKind.android);
    expect(android.filesystemAccess, CapabilityTier.scoped);
    expect(android.liveWatching, CapabilityTier.degraded);
  });
}
