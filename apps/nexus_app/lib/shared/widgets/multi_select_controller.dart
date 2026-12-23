import 'dart:collection';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// Shared selection state controller for Gallery multi-select (`Subphase 8.2.1`).
///
/// Supports touch long-press, hover-checkbox toggle, `Ctrl/Cmd+click` additive
/// toggling, and `Shift+range-click` contiguous selection.
class GallerySelectionController extends ChangeNotifier {
  final Set<int> _selectedIds = <int>{};
  int? _anchorId;

  UnmodifiableSetView<int> get selectedIds => UnmodifiableSetView(_selectedIds);
  bool get isActive => _selectedIds.isNotEmpty;
  int get count => _selectedIds.length;
  int? get anchorId => _anchorId;

  bool isSelected(int fileId) => _selectedIds.contains(fileId);

  void toggle(int fileId) {
    if (_selectedIds.contains(fileId)) {
      _selectedIds.remove(fileId);
      if (_selectedIds.isEmpty) {
        _anchorId = null;
      } else if (_anchorId == fileId) {
        _anchorId = _selectedIds.last;
      }
    } else {
      _selectedIds.add(fileId);
      _anchorId = fileId;
    }
    notifyListeners();
  }

  void selectSingle(int fileId) {
    _selectedIds
      ..clear()
      ..add(fileId);
    _anchorId = fileId;
    notifyListeners();
  }

  void selectRange(List<int> orderedIds, int targetId) {
    final anchor = _anchorId;
    if (anchor == null) {
      toggle(targetId);
      return;
    }
    final aIdx = orderedIds.indexOf(anchor);
    final bIdx = orderedIds.indexOf(targetId);
    if (aIdx == -1 || bIdx == -1) {
      toggle(targetId);
      return;
    }
    final start = aIdx < bIdx ? aIdx : bIdx;
    final end = aIdx < bIdx ? bIdx : aIdx;
    for (var i = start; i <= end; i++) {
      _selectedIds.add(orderedIds[i]);
    }
    notifyListeners();
  }

  void selectAll(Iterable<int> ids) {
    _selectedIds
      ..clear()
      ..addAll(ids);
    if (_selectedIds.isNotEmpty) {
      _anchorId = _selectedIds.first;
    }
    notifyListeners();
  }

  void clear() {
    if (_selectedIds.isEmpty && _anchorId == null) return;
    _selectedIds.clear();
    _anchorId = null;
    notifyListeners();
  }

  void retainOnly(Set<int> validIds) {
    final before = _selectedIds.length;
    _selectedIds.retainWhere(validIds.contains);
    if (_anchorId != null && !validIds.contains(_anchorId)) {
      _anchorId = _selectedIds.isEmpty ? null : _selectedIds.last;
    }
    if (_selectedIds.length != before) {
      notifyListeners();
    }
  }

  /// Handles a tap on a media tile using live keyboard modifiers (or explicit flags).
  void handleTap({
    required int fileId,
    required List<int> orderedIds,
    bool? ctrlPressed,
    bool? shiftPressed,
    required VoidCallback onOpen,
  }) {
    final ctrl = ctrlPressed ??
        (HardwareKeyboard.instance.isControlPressed ||
            HardwareKeyboard.instance.isMetaPressed);
    final shift = shiftPressed ?? HardwareKeyboard.instance.isShiftPressed;

    if (shift) {
      selectRange(orderedIds, fileId);
    } else if (ctrl || isActive) {
      toggle(fileId);
    } else {
      onOpen();
    }
  }
}

/// Google Gallery–style circular top-left selection checkbox (`Subphase 8.2.1`).
class SelectableCheckboxBadge extends StatelessWidget {
  const SelectableCheckboxBadge({
    super.key,
    required this.selected,
    required this.onTap,
  });

  final bool selected;
  final VoidCallback onTap;

  /// Canonical Gallery selection accent blue (matching Reference Screenshot 4).
  static const Color selectedBlue = Color(0xFF8AB4F8);

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.all(6),
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 120),
          width: 22,
          height: 22,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: selected
                ? selectedBlue
                : Colors.black.withValues(alpha: 0.42),
            border: Border.all(
              color: selected ? selectedBlue : Colors.white.withValues(alpha: 0.9),
              width: 1.8,
            ),
            boxShadow: [
              BoxShadow(
                color: Colors.black.withValues(alpha: 0.35),
                blurRadius: 4,
              ),
            ],
          ),
          child: selected
              ? const Icon(
                  Icons.check_rounded,
                  size: 14,
                  color: Color(0xFF090C10),
                )
              : null,
        ),
      ),
    );
  }
}
