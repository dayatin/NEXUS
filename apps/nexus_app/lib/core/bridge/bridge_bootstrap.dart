import '../contracts/nexus_repository.dart';
import 'bridge_bootstrap_web.dart'
    if (dart.library.io) 'bridge_bootstrap_io.dart';

/// Platform-safe repository bootstrapper: loads live FRB `2.13.0` native library on
/// desktop/mobile when packaged, and honestly falls back to `UnlinkedEngineRepository`
/// on Web/PWA or when the native library is absent.
Future<NexusEngineRepository> createNexusRepository() =>
    createNexusRepositoryImpl();
