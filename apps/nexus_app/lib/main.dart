import 'package:flutter/material.dart';
import 'core/contracts/nexus_repository.dart';
import 'core/theme/nexus_theme.dart';
import 'core/theme/theme_controller.dart';
import 'features/shell/adaptive_shell.dart';

void main() {
  runApp(
    NexusApp(
      repository: const UnlinkedEngineRepository(),
      themeController: ThemeController(),
    ),
  );
}

class NexusApp extends StatelessWidget {
  const NexusApp({
    super.key,
    required this.repository,
    this.themeController,
  });

  final NexusEngineRepository repository;
  final ThemeController? themeController;

  @override
  Widget build(BuildContext context) {
    final controller = themeController ?? ThemeController();
    return ValueListenableBuilder<ThemeMode>(
      valueListenable: controller,
      builder: (context, mode, _) {
        return MaterialApp(
          title: 'NEXUS',
          debugShowCheckedModeBanner: false,
          themeMode: mode,
          theme: NexusTheme.light(),
          darkTheme: NexusTheme.dark(),
          home: AdaptiveShell(
            repository: repository,
            themeController: controller,
          ),
        );
      },
    );
  }
}
