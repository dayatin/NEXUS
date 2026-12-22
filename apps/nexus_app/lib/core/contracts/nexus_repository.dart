import 'nexus_contracts.dart';

/// UI-facing repository boundary isolating Flutter from bridge implementation details.
abstract interface class NexusEngineRepository {
  /// Returns the engine handshake contract and honestly supported capabilities.
  Future<ContractInfo> getContractInfo();

  /// Whether a native/WASM Rust engine binary is actively linked in this session.
  bool get isEngineLinked;
}

/// Honest Stage 1 P1.1/S2 baseline repository used before `flutter_rust_bridge` linking.
///
/// Surfaces exact contract handshake metadata without fabricating files, search hits, or AI outputs.
class UnlinkedEngineRepository implements NexusEngineRepository {
  const UnlinkedEngineRepository();

  @override
  bool get isEngineLinked => false;

  @override
  Future<ContractInfo> getContractInfo() async {
    return const ContractInfo(
      apiVersion: 1,
      minUiVersion: 1,
      engineVersion: '0.1.0-unlinked',
      moduleCount: 20,
      capabilities: [PlatformCap.contractHandshake],
    );
  }
}
