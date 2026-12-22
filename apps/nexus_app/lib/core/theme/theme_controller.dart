import 'package:flutter/material.dart';

/// Live theme mode controller allowing System / Light / Dark switching without restart.
class ThemeController extends ValueNotifier<ThemeMode> {
  ThemeController([super.initial = ThemeMode.system]);

  void setMode(ThemeMode mode) {
    if (value != mode) {
      value = mode;
    }
  }

  void cycle() {
    value = switch (value) {
      ThemeMode.system => ThemeMode.light,
      ThemeMode.light => ThemeMode.dark,
      ThemeMode.dark => ThemeMode.system,
    };
  }
}
