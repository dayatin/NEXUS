# NEXUS — Desktop Platform Validation Report (`S9-P9.1-01`)

**Date:** 2026-12-22 · **Host OS:** Windows 11 (`26H2`, `windows-x64`) · **Flutter:** `3.38.4` / Dart `3.10.3`

> Honest status rule: no unrun Linux or macOS build is claimed as locally verified.

## 1. Local Host Toolchain Check (`flutter doctor -v`)
- **Flutter `3.38.4` / Chrome `159`:** Ready (`enable-windows-desktop`, `enable-linux-desktop`, `enable-macos-desktop`, `enable-web`).
- **Visual Studio Build Tools (`ENV-02`):** **Missing** — local MSVC Windows desktop rebuilds and `nexus_frb_glue.dll` linking (`DEBT-007`) cannot run on this host until installed.
- **Android `cmdline-tools` (`ENV-03`):** **Missing** (addressed in `S9-P9.1-02`).

## 2. Per-Platform Desktop Matrix

| Platform | Config Audit | Permissions / Sandbox | Packaging / CI (`build-matrix.yml`) | Runtime Verification | Signing |
|---|---|---|---|---|---|
| **Windows (`x64`)** | `windows/CMakeLists.txt` clean; strictly bundles non-Debug Release VC++ CRT DLLs (`vcruntime140`, `vcruntime140_1`, `msvcp140`), excludes `*d.dll` | Standard user permissions; per-user Inno Setup installer (`nexus.iss`) | Fail-fast `out/app/data/` layout check (`6073bae`); Debug marked `NOT-PORTABLE` | Repaired local Release & portable copies previously verified launching (`TEST-WIN-LAUNCH`, `6073bae`); fresh rebuild awaits `ENV-02` | **Unsigned** (SmartScreen warning expected until Authenticode secrets added) |
| **Linux (`x64`)** | `linux/CMakeLists.txt` clean (`APPLICATION_ID = dev.nexus.nexus_app`, `$ORIGIN/lib` rpath, GTK 3 required) | Standard POSIX user permissions; AppImage/Flatpak not yet packaged | `tar -czf` preserves executable bits & symlinks; `ldd` log captured | **Not run locally** (Windows host); CI runner (`ubuntu-latest`) pending live run check (`ENV-04`) | Not required for portable tarball |
| **macOS (`arm64`/`x64`)** | Fixed `Release.entitlements` & `DebugProfile.entitlements` to add `com.apple.security.files.user-selected.read-write` | App Sandbox enabled; **no** default `network.client` entitlement in Release (offline-first preserved!) | `ditto -c -k --keepParent` preserves `.app` framework symlinks | **Not run locally** (Windows host); CI runner (`macos-latest`) pending live run check (`ENV-04`) | **Unsigned** (Gatekeeper warning until Developer ID signing + notarization) |

## 3. Background Daemon & Native Storage Status
- Real OS volume discovery (`discover_volumes`), live watcher (`notify`), and non-destructive permission probes are implemented and tested in Rust (`nexus-filesystem`, `nexus-indexer`).
- Cross-OS background indexing daemon service (Windows Service / systemd user unit / launchd agent) is **not yet implemented** (deferred past v0.1).
- Native `nexus_frb_glue.dll` bridge linking remains pending (`DEBT-007` / `ENV-02`).

## 4. Concrete Fix Applied in `S9-P9.1-01`
- Added `com.apple.security.files.user-selected.read-write = true` to both `apps/nexus_app/macos/Runner/Release.entitlements` and `DebugProfile.entitlements` so sandboxed macOS users can grant folder access to storage roots without silent denial.
