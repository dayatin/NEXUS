---
name: nexus-media-processing
description: >-
  Use when integrating image, audio, video, thumbnail, waveform, scene indexing, or STT processing in NEXUS.
---

# nexus media processing

## Procedure

1. Read `docs/requirements/FORMAT_MATRIX.md` and `docs/stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md`.
2. Verify codec/library licensing: ban GPL FFmpeg (`libx264`/`libx265`) and `libfdk_aac` (`nonfree`).
3. Apply strict memory/duration/pixel-flood caps against malformed media (`EC-08`).
4. Use golden fixtures checking metadata, EXIF/ICC/timecode preservation, and error handling.
5. Verify graceful degradation when optional OS/external decoders are missing.
