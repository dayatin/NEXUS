---
name: nexus-filesystem-engineering
description: >-
  Use when implementing storage roots, file watching, drive remount reconciliation, metadata scanning, or safe atomic file operations.
---

# nexus filesystem engineering

## Procedure

1. Read `docs/requirements/PLATFORM_MATRIX.md` and `docs/architecture/SECURITY_PRIVACY_SYNC_SPEC.md`.
2. Preserve original file locations; never silently move or overwrite user files.
3. Guard against path traversal, symlink loops, revoked permissions, unmounts, and Unicode NFC/NFD (`EC-01..05,10`).
4. Write atomically via sibling temp file + `fsync` + hash/mtime conflict check.
5. Verify with fault-injection tests covering symlinks, perms, and concurrent edits.
