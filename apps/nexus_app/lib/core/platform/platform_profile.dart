import 'package:flutter/foundation.dart';

/// Capability tier matching `docs/requirements/PLATFORM_MATRIX.md`.
enum CapabilityTier {
  full('Full'),
  scoped('Scoped'),
  degraded('Degraded'),
  unsupported('Unsupported');

  const CapabilityTier(this.label);
  final String label;
}

/// Supported NEXUS deployment targets.
enum NexusPlatformKind {
  windows('Windows'),
  linux('Linux'),
  macos('macOS'),
  android('Android'),
  ios('iOS'),
  web('Web / PWA');

  const NexusPlatformKind(this.label);
  final String label;
}

/// Honest runtime capability profile reflecting OS sandbox & signing constraints.
class PlatformCapabilityProfile {
  const PlatformCapabilityProfile({
    required this.platform,
    required this.filesystemAccess,
    required this.liveWatching,
    required this.backgroundIndexing,
    required this.localAi,
    required this.heavyVideoTranscode,
    required this.osKeystore,
    required this.signingRequiredForNormalInstall,
    required this.notes,
  });

  final NexusPlatformKind platform;
  final CapabilityTier filesystemAccess;
  final CapabilityTier liveWatching;
  final CapabilityTier backgroundIndexing;
  final CapabilityTier localAi;
  final CapabilityTier heavyVideoTranscode;
  final CapabilityTier osKeystore;
  final bool signingRequiredForNormalInstall;
  final String notes;

  /// True on desktop operating systems (Windows, Linux, macOS).
  bool get isDesktopHost =>
      platform == NexusPlatformKind.windows ||
      platform == NexusPlatformKind.linux ||
      platform == NexusPlatformKind.macos;

  /// True on touch-first mobile operating systems (Android, iOS).
  bool get isMobile =>
      platform == NexusPlatformKind.android ||
      platform == NexusPlatformKind.ios;

  /// Loopback Ollama server (`127.0.0.1:11434`) is only applicable on desktop hosts.
  bool get supportsLocalOllama => isDesktopHost;

  /// Loopback JSON-RPC MCP server (`127.0.0.1:47470`) is only applicable on desktop hosts.
  bool get supportsLocalMcp => isDesktopHost;

  /// Desktop `tesseract` CLI OCR runner (mobile uses on-device ML Kit in Stage 13).
  bool get supportsCliOcr => isDesktopHost;

  static PlatformCapabilityProfile forKind(NexusPlatformKind kind) {
    return switch (kind) {
      NexusPlatformKind.windows => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.windows,
          filesystemAccess: CapabilityTier.full,
          liveWatching: CapabilityTier.full,
          backgroundIndexing: CapabilityTier.full,
          localAi: CapabilityTier.full,
          heavyVideoTranscode: CapabilityTier.full,
          osKeystore: CapabilityTier.full,
          signingRequiredForNormalInstall: true,
          notes: 'Unsigned builds show SmartScreen warning.',
        ),
      NexusPlatformKind.linux => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.linux,
          filesystemAccess: CapabilityTier.full,
          liveWatching: CapabilityTier.full,
          backgroundIndexing: CapabilityTier.full,
          localAi: CapabilityTier.full,
          heavyVideoTranscode: CapabilityTier.full,
          osKeystore: CapabilityTier.scoped,
          signingRequiredForNormalInstall: false,
          notes: 'Flatpak builds run scoped inside portals; watch inotify limits.',
        ),
      NexusPlatformKind.macos => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.macos,
          filesystemAccess: CapabilityTier.full,
          liveWatching: CapabilityTier.full,
          backgroundIndexing: CapabilityTier.full,
          localAi: CapabilityTier.full,
          heavyVideoTranscode: CapabilityTier.full,
          osKeystore: CapabilityTier.full,
          signingRequiredForNormalInstall: true,
          notes: 'Developer ID + notarization required (unsigned blocked by Gatekeeper).',
        ),
      NexusPlatformKind.android => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.android,
          filesystemAccess: CapabilityTier.scoped,
          liveWatching: CapabilityTier.degraded,
          backgroundIndexing: CapabilityTier.scoped,
          localAi: CapabilityTier.scoped,
          heavyVideoTranscode: CapabilityTier.degraded,
          osKeystore: CapabilityTier.full,
          signingRequiredForNormalInstall: true,
          notes: 'SAF/MediaStore scoped storage; WorkManager quotas apply.',
        ),
      NexusPlatformKind.ios => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.ios,
          filesystemAccess: CapabilityTier.scoped,
          liveWatching: CapabilityTier.degraded,
          backgroundIndexing: CapabilityTier.scoped,
          localAi: CapabilityTier.scoped,
          heavyVideoTranscode: CapabilityTier.degraded,
          osKeystore: CapabilityTier.full,
          signingRequiredForNormalInstall: true,
          notes: 'App sandbox + security-scoped URLs; Apple signing required to install.',
        ),
      NexusPlatformKind.web => const PlatformCapabilityProfile(
          platform: NexusPlatformKind.web,
          filesystemAccess: CapabilityTier.degraded,
          liveWatching: CapabilityTier.unsupported,
          backgroundIndexing: CapabilityTier.degraded,
          localAi: CapabilityTier.degraded,
          heavyVideoTranscode: CapabilityTier.unsupported,
          osKeystore: CapabilityTier.degraded,
          signingRequiredForNormalInstall: false,
          notes: 'Browser sandbox (File System Access API / OPFS); HTTPS + COOP/COEP for threads.',
        ),
    };
  }

  static PlatformCapabilityProfile current() {
    if (kIsWeb) return forKind(NexusPlatformKind.web);
    return switch (defaultTargetPlatform) {
      TargetPlatform.windows => forKind(NexusPlatformKind.windows),
      TargetPlatform.linux => forKind(NexusPlatformKind.linux),
      TargetPlatform.macOS => forKind(NexusPlatformKind.macos),
      TargetPlatform.android => forKind(NexusPlatformKind.android),
      TargetPlatform.iOS => forKind(NexusPlatformKind.ios),
      TargetPlatform.fuchsia => forKind(NexusPlatformKind.linux),
    };
  }
}
