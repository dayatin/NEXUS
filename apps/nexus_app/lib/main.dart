import 'package:flutter/material.dart';
import 'core/contracts/nexus_contracts.dart';
import 'core/contracts/nexus_repository.dart';

void main() {
  runApp(const NexusApp(repository: UnlinkedEngineRepository()));
}

class NexusApp extends StatelessWidget {
  const NexusApp({
    super.key,
    required this.repository,
    this.themeMode = ThemeMode.system,
  });

  final NexusEngineRepository repository;
  final ThemeMode themeMode;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'NEXUS',
      debugShowCheckedModeBanner: false,
      themeMode: themeMode,
      theme: ThemeData(
        useMaterial3: true,
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF0B6E7D),
          brightness: Brightness.light,
        ),
      ),
      darkTheme: ThemeData(
        useMaterial3: true,
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF3FB8C9),
          brightness: Brightness.dark,
        ),
      ),
      home: _BootstrapScreen(repository: repository),
    );
  }
}

class _BootstrapScreen extends StatefulWidget {
  const _BootstrapScreen({required this.repository});

  final NexusEngineRepository repository;

  @override
  State<_BootstrapScreen> createState() => _BootstrapScreenState();
}

class _BootstrapScreenState extends State<_BootstrapScreen> {
  late final Future<ContractInfo> _contractFuture;

  @override
  void initState() {
    super.initState();
    _contractFuture = widget.repository.getContractInfo();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(
        title: const Text('NEXUS'),
        centerTitle: false,
      ),
      body: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(24),
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 640),
            child: FutureBuilder<ContractInfo>(
              future: _contractFuture,
              builder: (context, snapshot) {
                if (snapshot.connectionState != ConnectionState.done) {
                  return const CircularProgressIndicator();
                }
                if (snapshot.hasError) {
                  return Card(
                    child: Padding(
                      padding: const EdgeInsets.all(20),
                      child: Text('Contract load error: ${snapshot.error}'),
                    ),
                  );
                }
                final info = snapshot.data!;
                return Card(
                  elevation: 0,
                  color: scheme.surfaceContainerHighest,
                  child: Padding(
                    padding: const EdgeInsets.all(24),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'Universal File Intelligence — Stage 1 Foundation',
                          style: Theme.of(context).textTheme.titleLarge,
                        ),
                        const SizedBox(height: 12),
                        Text(
                          'Original file locations preserved • Offline-first core • Zero unauthorized uploads',
                          style: Theme.of(context).textTheme.bodyMedium,
                        ),
                        const Divider(height: 32),
                        _kv('API Contract Version', 'v${info.apiVersion}'),
                        _kv('Engine Version', info.engineVersion),
                        _kv('Rust Engine Linked',
                            widget.repository.isEngineLinked ? 'Yes' : 'No (unlinked scaffold)'),
                        _kv('Registered Modules', '${info.moduleCount}'),
                        _kv(
                          'Active Capabilities',
                          info.capabilities.map((c) => c.wireValue).join(', '),
                        ),
                        const SizedBox(height: 16),
                        Text(
                          'Status: P1.1/S2 bootstrap shell only. Full 16-view adaptive navigation is scheduled for P2.1; native Rust linking is scheduled for P1.3 CI / post-SDK setup.',
                          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                color: scheme.onSurfaceVariant,
                              ),
                        ),
                      ],
                    ),
                  ),
                );
              },
            ),
          ),
        ),
      ),
    );
  }

  Widget _kv(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 190,
            child: Text(
              label,
              style: const TextStyle(fontWeight: FontWeight.w600),
            ),
          ),
          Expanded(child: Text(value)),
        ],
      ),
    );
  }
}
