import 'package:flutter/material.dart';

/// Logical navigation groups retained for metadata compatibility.
enum NexusNavGroup {
  core('Core'),
  library('Library'),
  intelligence('Intelligence'),
  system('System');

  const NexusNavGroup(this.label);
  final String label;
}

/// Consolidated 6 primary workspace spaces (`Subphase 1.1.3`).
enum NexusSpace {
  home(
    label: 'Home',
    icon: Icons.home_outlined,
    selectedIcon: Icons.home,
  ),
  library(
    label: 'Library',
    icon: Icons.folder_copy_outlined,
    selectedIcon: Icons.folder_copy,
  ),
  storageStudio(
    label: 'Storage Studio',
    icon: Icons.pie_chart_outline,
    selectedIcon: Icons.pie_chart,
  ),
  intelligence(
    label: 'Intelligence',
    icon: Icons.auto_awesome_outlined,
    selectedIcon: Icons.auto_awesome,
  ),
  automation(
    label: 'Automation',
    icon: Icons.bolt_outlined,
    selectedIcon: Icons.bolt,
  ),
  settings(
    label: 'Settings',
    icon: Icons.settings_outlined,
    selectedIcon: Icons.settings,
  );

  const NexusSpace({
    required this.label,
    required this.icon,
    required this.selectedIcon,
  });

  final String label;
  final IconData icon;
  final IconData selectedIcon;

  /// Default landing destination when selecting this space.
  NexusDestination get defaultDestination => switch (this) {
        NexusSpace.home => NexusDestination.home,
        NexusSpace.library => NexusDestination.browse,
        NexusSpace.storageStudio => NexusDestination.storageIntelligence,
        NexusSpace.intelligence => NexusDestination.aiWorkspace,
        NexusSpace.automation => NexusDestination.workflows,
        NexusSpace.settings => NexusDestination.settings,
      };

  /// Ordered top tabs displayed inside each multi-tab space.
  List<NexusSpaceTab> get tabs => switch (this) {
        NexusSpace.home => const [],
        NexusSpace.library => const [
            NexusSpaceTab(
              id: 'all',
              label: 'All',
              icon: Icons.folder_outlined,
              destination: NexusDestination.browse,
            ),
            NexusSpaceTab(
              id: 'documents',
              label: 'Documents',
              icon: Icons.description_outlined,
              destination: NexusDestination.documents,
            ),
            NexusSpaceTab(
              id: 'images',
              label: 'Images',
              icon: Icons.image_outlined,
              destination: NexusDestination.images,
            ),
            NexusSpaceTab(
              id: 'videos',
              label: 'Videos',
              icon: Icons.videocam_outlined,
              destination: NexusDestination.videos,
            ),
            NexusSpaceTab(
              id: 'audio',
              label: 'Audio',
              icon: Icons.audio_file_outlined,
              destination: NexusDestination.audio,
            ),
            NexusSpaceTab(
              id: 'collections',
              label: 'Collections',
              icon: Icons.collections_bookmark_outlined,
              destination: NexusDestination.collections,
            ),
          ],
        NexusSpace.storageStudio => const [
            NexusSpaceTab(
              id: 'overview',
              label: 'Overview',
              icon: Icons.pie_chart_outline,
              destination: NexusDestination.storageIntelligence,
            ),
            NexusSpaceTab(
              id: 'duplicates',
              label: 'Duplicates',
              icon: Icons.file_copy_outlined,
              destination: NexusDestination.storageIntelligence,
            ),
            NexusSpaceTab(
              id: 'size-explorer',
              label: 'Size Explorer',
              icon: Icons.data_usage_outlined,
              destination: NexusDestination.storageIntelligence,
            ),
            NexusSpaceTab(
              id: 'drives',
              label: 'Drives',
              icon: Icons.storage_outlined,
              destination: NexusDestination.storageIntelligence,
            ),
            NexusSpaceTab(
              id: 'bin',
              label: 'Bin',
              icon: Icons.delete_outline,
              destination: NexusDestination.storageIntelligence,
            ),
          ],
        NexusSpace.intelligence => const [
            NexusSpaceTab(
              id: 'ai-workspace',
              label: 'AI Workspace',
              icon: Icons.auto_awesome_outlined,
              destination: NexusDestination.aiWorkspace,
            ),
            NexusSpaceTab(
              id: 'knowledge-graph',
              label: 'Knowledge Graph',
              icon: Icons.hub_outlined,
              destination: NexusDestination.knowledgeGraph,
            ),
            NexusSpaceTab(
              id: 'smart-lenses',
              label: 'Smart Lenses',
              icon: Icons.lens_blur_outlined,
              destination: NexusDestination.aiWorkspace,
            ),
          ],
        NexusSpace.automation => const [
            NexusSpaceTab(
              id: 'workflows',
              label: 'Workflows',
              icon: Icons.account_tree_outlined,
              destination: NexusDestination.workflows,
            ),
            NexusSpaceTab(
              id: 'editors',
              label: 'Editors',
              icon: Icons.edit_document,
              destination: NexusDestination.editors,
            ),
            NexusSpaceTab(
              id: 'activity',
              label: 'Activity',
              icon: Icons.history_outlined,
              destination: NexusDestination.activity,
            ),
            NexusSpaceTab(
              id: 'sync',
              label: 'Sync',
              icon: Icons.sync_outlined,
              destination: NexusDestination.sync,
            ),
          ],
        NexusSpace.settings => const [],
      };
}

/// Describes a top tab inside a consolidated [NexusSpace].
@immutable
class NexusSpaceTab {
  const NexusSpaceTab({
    required this.id,
    required this.label,
    required this.icon,
    required this.destination,
    this.pendingSummary,
    this.fallbackActionLabel,
    this.fallbackDestination,
  });

  final String id;
  final String label;
  final IconData icon;
  final NexusDestination destination;
  final String? pendingSummary;
  final String? fallbackActionLabel;
  final NexusDestination? fallbackDestination;

  bool get isPending => pendingSummary != null;
}

/// Canonical enum of all 16 NEXUS views (mapped cleanly into the 6 [NexusSpace]s).
enum NexusDestination {
  home(
    label: 'Home',
    group: NexusNavGroup.core,
    space: NexusSpace.home,
    icon: Icons.home_outlined,
    selectedIcon: Icons.home,
    targetPhase: 'P2.1 / P2.3',
    summary: 'Workspace overview, recent activity, and quick navigation.',
  ),
  browse(
    label: 'Browse',
    group: NexusNavGroup.core,
    space: NexusSpace.library,
    icon: Icons.folder_outlined,
    selectedIcon: Icons.folder,
    targetPhase: 'P3.1 / P3.2',
    summary: 'Original-location folders explorer with safe reversible file operations.',
  ),
  search(
    label: 'Search',
    group: NexusNavGroup.core,
    space: NexusSpace.library,
    icon: Icons.search_outlined,
    selectedIcon: Icons.search,
    targetPhase: 'P3.3 / P4.3',
    summary: 'Fast local filename, metadata, and full-text search.',
  ),
  documents(
    label: 'Documents',
    group: NexusNavGroup.library,
    space: NexusSpace.library,
    icon: Icons.description_outlined,
    selectedIcon: Icons.description,
    targetPhase: 'P4.1',
    summary: 'PDF, Office, Markdown, TXT, CSV, and spreadsheet library.',
  ),
  images(
    label: 'Images',
    group: NexusNavGroup.library,
    space: NexusSpace.library,
    icon: Icons.image_outlined,
    selectedIcon: Icons.image,
    targetPhase: 'P4.2',
    summary: 'Photo and image library with metadata preview.',
  ),
  videos(
    label: 'Videos',
    group: NexusNavGroup.library,
    space: NexusSpace.library,
    icon: Icons.videocam_outlined,
    selectedIcon: Icons.videocam,
    targetPhase: 'P4.2',
    summary: 'Video catalog with built-in playback.',
  ),
  audio(
    label: 'Audio',
    group: NexusNavGroup.library,
    space: NexusSpace.library,
    icon: Icons.audio_file_outlined,
    selectedIcon: Icons.audio_file,
    targetPhase: 'P4.2',
    summary: 'Audio library with built-in playback.',
  ),
  collections(
    label: 'Collections',
    group: NexusNavGroup.library,
    space: NexusSpace.library,
    icon: Icons.collections_bookmark_outlined,
    selectedIcon: Icons.collections_bookmark,
    targetPhase: 'P3.2 / P8.2',
    summary: 'Manual collections and rule-based smart albums.',
  ),
  aiWorkspace(
    label: 'AI Workspace',
    group: NexusNavGroup.intelligence,
    space: NexusSpace.intelligence,
    icon: Icons.auto_awesome_outlined,
    selectedIcon: Icons.auto_awesome,
    targetPhase: 'P5.1 / P5.2',
    summary: 'Local-first assistant with verifiable file citations.',
  ),
  knowledgeGraph(
    label: 'Knowledge Graph',
    group: NexusNavGroup.intelligence,
    space: NexusSpace.intelligence,
    icon: Icons.hub_outlined,
    selectedIcon: Icons.hub,
    targetPhase: 'P5.2',
    summary: 'Entity and relationship graph connecting your library.',
  ),
  editors(
    label: 'Editors',
    group: NexusNavGroup.intelligence,
    space: NexusSpace.automation,
    icon: Icons.edit_document,
    selectedIcon: Icons.edit_document,
    targetPhase: 'P6.1 – P6.4',
    summary: 'Safe editing sessions with undo/redo, autosave, and recovery.',
  ),
  workflows(
    label: 'Workflows',
    group: NexusNavGroup.intelligence,
    space: NexusSpace.automation,
    icon: Icons.account_tree_outlined,
    selectedIcon: Icons.account_tree,
    targetPhase: 'P8.1 / P8.2',
    summary: 'Approval-gated automation with dry-run previews and audit history.',
  ),
  storageIntelligence(
    label: 'Storage Intelligence',
    group: NexusNavGroup.system,
    space: NexusSpace.storageStudio,
    icon: Icons.pie_chart_outline,
    selectedIcon: Icons.pie_chart,
    targetPhase: 'P7.3',
    summary: 'Disk analytics, duplicates, and safe cleanup staging.',
  ),
  activity(
    label: 'Activity',
    group: NexusNavGroup.system,
    space: NexusSpace.automation,
    icon: Icons.history_outlined,
    selectedIcon: Icons.history,
    targetPhase: 'P2.3 / P7.1',
    summary: 'Recent jobs, undo history, and audit stream.',
  ),
  sync(
    label: 'Sync',
    group: NexusNavGroup.system,
    space: NexusSpace.automation,
    icon: Icons.sync_outlined,
    selectedIcon: Icons.sync,
    targetPhase: 'P7.2',
    summary: 'Optional self-hosted end-to-end encrypted sync.',
  ),
  settings(
    label: 'Settings',
    group: NexusNavGroup.system,
    space: NexusSpace.settings,
    icon: Icons.settings_outlined,
    selectedIcon: Icons.settings,
    targetPhase: 'P2.1 / P7.1',
    summary: 'Appearance, privacy, system info, and licensing.',
  );

  const NexusDestination({
    required this.label,
    required this.group,
    required this.space,
    required this.icon,
    required this.selectedIcon,
    required this.targetPhase,
    required this.summary,
  });

  final String label;
  final NexusNavGroup group;
  final NexusSpace space;
  final IconData icon;
  final IconData selectedIcon;
  final String targetPhase;
  final String summary;
}

/// Pinned primary spaces for compact bottom navigation bar (4th slot opens More sheet).
const List<NexusSpace> compactPinnedSpaces = [
  NexusSpace.home,
  NexusSpace.library,
  NexusSpace.storageStudio,
];

/// Legacy pinned destinations retained for any external callers.
const List<NexusDestination> compactPinnedDestinations = [
  NexusDestination.home,
  NexusDestination.browse,
  NexusDestination.search,
];
