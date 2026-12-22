import 'package:flutter/material.dart';

/// Logical sidebar / navigation groups (`ADAPTIVE_UI_DESIGN_SPEC.md`).
enum NexusNavGroup {
  core('Core'),
  library('Library'),
  intelligence('Intelligence'),
  system('System');

  const NexusNavGroup(this.label);
  final String label;
}

/// Canonical enum of all 16 required NEXUS views.
enum NexusDestination {
  home(
    label: 'Home',
    group: NexusNavGroup.core,
    icon: Icons.home_outlined,
    selectedIcon: Icons.home,
    targetPhase: 'P2.1 / P2.3',
    summary: 'Workspace overview, engine handshake health, active jobs, and quick navigation.',
  ),
  browse(
    label: 'Browse',
    group: NexusNavGroup.core,
    icon: Icons.folder_outlined,
    selectedIcon: Icons.folder,
    targetPhase: 'P3.1 / P3.2',
    summary: 'Original-location storage roots explorer with safe reversible file operations.',
  ),
  search(
    label: 'Search',
    group: NexusNavGroup.core,
    icon: Icons.search_outlined,
    selectedIcon: Icons.search,
    targetPhase: 'P3.3 / P4.3',
    summary: 'Progressive filename, metadata, full-text (Tantivy), semantic, and hybrid search.',
  ),
  documents(
    label: 'Documents',
    group: NexusNavGroup.library,
    icon: Icons.description_outlined,
    selectedIcon: Icons.description,
    targetPhase: 'P4.1',
    summary: 'PDF, DOCX, ODT, Markdown, TXT, CSV, and XLSX library with local OCR extraction.',
  ),
  images(
    label: 'Images',
    group: NexusNavGroup.library,
    icon: Icons.image_outlined,
    selectedIcon: Icons.image,
    targetPhase: 'P4.2',
    summary: 'Virtualized image grid, EXIF metadata inspector, and visual similarity search.',
  ),
  videos(
    label: 'Videos',
    group: NexusNavGroup.library,
    icon: Icons.videocam_outlined,
    selectedIcon: Icons.videocam,
    targetPhase: 'P4.2',
    summary: 'Video catalog with thumbnail strips, scene boundaries, and timestamped transcripts.',
  ),
  audio(
    label: 'Audio',
    group: NexusNavGroup.library,
    icon: Icons.audio_file_outlined,
    selectedIcon: Icons.audio_file,
    targetPhase: 'P4.2',
    summary: 'Audio library with waveforms, tags, and opt-in local speech-to-text transcripts.',
  ),
  collections(
    label: 'Collections',
    group: NexusNavGroup.library,
    icon: Icons.collections_bookmark_outlined,
    selectedIcon: Icons.collections_bookmark,
    targetPhase: 'P3.2 / P8.2',
    summary: 'Manual collections and deterministic rule-based smart collections.',
  ),
  aiWorkspace(
    label: 'AI Workspace',
    group: NexusNavGroup.intelligence,
    icon: Icons.auto_awesome_outlined,
    selectedIcon: Icons.auto_awesome,
    targetPhase: 'P5.1 / P5.2',
    summary: 'Local-first RAG assistant with verifiable file/page/timestamp citations and opt-in cloud.',
  ),
  knowledgeGraph(
    label: 'Knowledge Graph',
    group: NexusNavGroup.intelligence,
    icon: Icons.hub_outlined,
    selectedIcon: Icons.hub,
    targetPhase: 'P5.2',
    summary: 'Relational-projection entity and relationship graph with provenance and confidence.',
  ),
  editors(
    label: 'Editors',
    group: NexusNavGroup.intelligence,
    icon: Icons.edit_document,
    selectedIcon: Icons.edit_document,
    targetPhase: 'P6.1 – P6.4',
    summary: 'Unified editor sessions with undo/redo, autosave, recovery, and fidelity warnings.',
  ),
  workflows(
    label: 'Workflows',
    group: NexusNavGroup.intelligence,
    icon: Icons.account_tree_outlined,
    selectedIcon: Icons.account_tree,
    targetPhase: 'P8.1 / P8.2',
    summary: 'Event-driven automation with dry-run previews, approval gates, and audit logs.',
  ),
  storageIntelligence(
    label: 'Storage Intelligence',
    group: NexusNavGroup.system,
    icon: Icons.pie_chart_outline,
    selectedIcon: Icons.pie_chart,
    targetPhase: 'P7.3',
    summary: 'Disk analytics, duplicates, cache footprint, and safe reversible cleanup staging.',
  ),
  activity(
    label: 'Activity',
    group: NexusNavGroup.system,
    icon: Icons.history_outlined,
    selectedIcon: Icons.history,
    targetPhase: 'P2.3 / P7.1',
    summary: 'Background jobs, thermal/battery throttle reasons, undo history, and audit stream.',
  ),
  sync(
    label: 'Sync',
    group: NexusNavGroup.system,
    icon: Icons.sync_outlined,
    selectedIcon: Icons.sync,
    targetPhase: 'P7.2',
    summary: 'Optional self-hosted E2E encrypted sync, selective roots, and binary conflict copies.',
  ),
  settings(
    label: 'Settings',
    group: NexusNavGroup.system,
    icon: Icons.settings_outlined,
    selectedIcon: Icons.settings,
    targetPhase: 'P2.1 / P7.1',
    summary: 'Appearance, accessibility, storage roots, resource caps, models, and consent controls.',
  );

  const NexusDestination({
    required this.label,
    required this.group,
    required this.icon,
    required this.selectedIcon,
    required this.targetPhase,
    required this.summary,
  });

  final String label;
  final NexusNavGroup group;
  final IconData icon;
  final IconData selectedIcon;
  final String targetPhase;
  final String summary;
}

/// Pinned destinations for compact bottom navigation bar (4th slot opens More sheet).
const List<NexusDestination> compactPinnedDestinations = [
  NexusDestination.home,
  NexusDestination.browse,
  NexusDestination.search,
];
