/// Honest unavailable biometric stub on Web (`Subphase 15.2.1`).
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

Future<BiometricAuthResult> authenticateWithBiometrics({
  String reason = 'Unlock private folder',
}) async =>
    BiometricAuthResult.unavailable;
