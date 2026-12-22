import '../contracts/nexus_repository.dart';

/// Web/PWA implementation: native FRB `cdylib` is unavailable (`web: false`),
/// so Web honestly reports `UnlinkedEngineRepository` until WASM/OPFS engine lands.
Future<NexusEngineRepository> createNexusRepositoryImpl() async {
  return const UnlinkedEngineRepository();
}
