import 'dart:io';
import 'package:flutter/services.dart';

/// Result returned by native Android biometric unlock (`Subphase 15.2.1`).
class BiometricAuthResult {
  const BiometricAuthResult({
    required this.available,
    required this.authenticated,
    this.error,
  });

  final bool available;
  final bool authenticated;
  final String? error;

  static const BiometricAuthResult unavailable = BiometricAuthResult(
    available: false,
    authenticated: false,
  );
}

const MethodChannel _platformChannel =
    MethodChannel('dev.nexus.nexus_app/platform');

/// Invoke Android `BiometricPrompt` when available; honestly returns
/// [BiometricAuthResult.unavailable] on non-Android platforms so callers
/// fall back to the cross-platform Argon2id PIN modal.
Future<BiometricAuthResult> authenticateWithBiometrics({
  String reason = 'Unlock private folder',
}) async {
  if (!Platform.isAndroid) {
    return BiometricAuthResult.unavailable;
  }
  try {
    final raw = await _platformChannel.invokeMethod<Map<Object?, Object?>>(
      'authenticateBiometric',
      <String, Object>{'reason': reason},
    );
    if (raw == null) return BiometricAuthResult.unavailable;
    return BiometricAuthResult(
      available: raw['available'] as bool? ?? false,
      authenticated: raw['authenticated'] as bool? ?? false,
      error: raw['error'] as String?,
    );
  } catch (e) {
    return BiometricAuthResult(
      available: false,
      authenticated: false,
      error: e.toString(),
    );
  }
}
