# NEXUS — Cross-Platform Capability & Sandboxing Matrix

**Document ID**: `NEXUS-PLAT-001`  
**Status**: `validated` (Phase P0.1 closed)  
**Traces To**: `FR-ARCH-01`, `FR-UI-01/02`, `FR-FM-01/02`, `FR-AI-02`, `FR-ED-02`, `FR-SYNC-01`, `FR-OPS-03/04`, `NFR-PERF-04`, `NFR-RES-01`

**Capability Tiers**: `Full` (native, unrestricted within user-granted roots) · `Scoped` (OS sandbox / permission-brokered; functional with documented limits) · `Degraded` (partial/fallback behavior due to platform policy or browser APIs) · `Unsupported` (not technically feasible or disallowed by OS policy)

## 1. Platform Capability Matrix

| Capability | Windows (x64/arm64) | Linux (x64/arm64) | macOS (x64/arm64) | Android (arm64/x64) | iOS (arm64) | Web / PWA (WASM) |
|---|---|---|---|---|---|---|
| **Original-Location Filesystem Access** | `Full` (user-selected folders, NTFS/ReFS, removable drives) | `Full` (`Scoped` inside Flatpak portals) | `Full` (direct) / `Scoped` (App Sandbox + security-scoped bookmarks) | `Scoped` (SAF / MediaStore; broad access restricted by Play policy) | `Scoped` (Files/Document Picker + security-scoped URLs; no arbitrary traversal) | `Degraded` (Chromium File System Access API; picker/OPFS fallback elsewhere) |
| **Live Change Watching** | `Full` (`ReadDirectoryChangesW` / USN journal optional) | `Full` (`inotify` — subject to watch limits; `fanotify` privileged) | `Full` (`FSEvents`) | `Degraded` (MediaStore/ContentObserver; SAF trees lack reliable push) | `Degraded` (reconcile on foreground/access; no arbitrary background watch) | `Unsupported` (re-scan on session/user trigger only) |
| **Background Indexing & Jobs** | `Full` (adaptive CPU/power/thermal) | `Full` (adaptive CPU/power/thermal) | `Full` (QoS classes, Low Power Mode aware) | `Scoped` (WorkManager / foreground service quotas; Doze) | `Scoped` (`BGTaskScheduler`, strict RAM jetsam & runtime caps) | `Degraded` (tab-scoped Web Worker; pauses when suspended) |
| **Local AI / Acceleration** | `Full` (CPU, DirectML, Vulkan, CUDA optional) | `Full` (CPU, Vulkan, ROCm/CUDA optional) | `Full` (CPU, Metal, Neural Engine via Core ML) | `Scoped` (CPU, Vulkan/LiteRT/NNAPI; strict RAM/thermal budget) | `Scoped` (CPU, Metal/Core ML; strict jetsam memory limit) | `Degraded` (small quantized models via WASM/WebGPU; COOP/COEP req.) |
| **OCR & Media Processing** | `Full` (local engine + hardware decode where available) | `Full` (local engine; codec/pkg availability varies) | `Full` (local + Vision/AVFoundation optional) | `Scoped` (on-device lightweight models/codecs; battery-gated) | `Scoped` (on-device Vision/AVFoundation; background limited) | `Degraded` (WASM subset; large video transcode `Unsupported`) |
| **Format Editing** | `Full` (per `FORMAT_MATRIX.md`) | `Full` (per `FORMAT_MATRIX.md`) | `Full` (per `FORMAT_MATRIX.md`) | `Scoped` (text/MD/CSV/annot./crop; heavy video/layout `Degraded`) | `Scoped` (text/MD/CSV/annot./crop; heavy video/layout `Degraded`) | `Degraded` (text/MD/CSV/basic PDF/image; heavy media `Unsupported`) |
| **OS Keystore / Biometrics** | `Full` (DPAPI / Credential Manager / Windows Hello) | `Scoped` (Secret Service / `libsecret` / KWallet; fallback encrypted file) | `Full` (Keychain / Secure Enclave / Touch ID) | `Full` (Android Keystore / StrongBox / BiometricPrompt) | `Full` (Keychain / Secure Enclave / Face ID / Touch ID) | `Degraded` (WebCrypto non-extractable keys in IndexedDB; browser-bound) |
| **Adaptive UI & Input** | Desktop rail/sidebar, keyboard, drag/drop, context menus | Desktop rail/sidebar, keyboard, drag/drop (X11/Wayland) | Desktop rail/sidebar, keyboard, drag/drop, Finder Quick Look ext. (future) | Mobile/tablet adaptive, touch, Share intent, back gesture | Mobile/tablet adaptive, touch, Share sheet, Haptics | Responsive rail/mobile, keyboard, limited drag/drop, PWA install |
| **E2E Encrypted Sync** | `Full` (resumable, selective) | `Full` (resumable, selective) | `Full` (resumable, selective) | `Scoped` (foreground/WorkManager; metered-network aware) | `Scoped` (foreground/`BGTask`; metered-network aware) | `Degraded` (foreground/tab-active; storage quota capped) |
| **Offline Core Operation** | `Full` | `Full` | `Full` | `Full` | `Full` | `Scoped` (cached PWA shell + IndexedDB/OPFS metadata) |
| **Idle Memory Target*** | `< 150 MB` | `< 150 MB` | `< 150 MB` | `< 100 MB` | `< 100 MB` | Browser-managed (minimize WASM heap) |

*\*Provisional targets per `NFR-PERF-04`, subject to P0.2 benchmarks; excludes active AI models, editors, and media jobs.*

## 2. Packaging, Signing, Distribution & Honesty Rules

Per `FR-OPS-04`, unsigned CI build outputs MUST NEVER be presented as normally installable where OS signing/notarization is enforced.

| Platform | Target Formats | Signing / Trust Requirement | Unsigned CI Artifact Reality |
|---|---|---|---|
| **Windows** | MSIX, Inno/NSIS installer, portable zip | Authenticode EV/OV cert (optional Trusted Signing) | Launches with SmartScreen "Unknown publisher" warning; marked *unsigned CI build* |
| **Linux** | AppImage, Flatpak, `.deb`, `.rpm` | GPG repo/checksum signing; Flathub review if published | Usable directly with checksum verification; Flatpak needs runtime permissions |
| **macOS** | `.dmg` / `.app` (universal or per-arch) | Developer ID cert + Hardened Runtime + Apple notarization | **Blocked by Gatekeeper** by default; NOT normally installable |
| **Android** | `.aab` (Play Store), `.apk` (direct) | Release upload/signing keystore (`v2/v3` scheme) | Debug APK is sideload/test-only; NOT Play Store/upgrade-compatible |
| **iOS** | `.ipa` | Apple Developer signing, provisioning profile, TestFlight / App Store | **NOT installable on stock devices**; CI output is archive/simulator build only |
| **Web / PWA** | Static bundle + service worker + WASM | HTTPS origin + valid TLS cert + CSP/COOP/COEP headers | Runnable locally on `localhost`; requires HTTPS + headers for full PWA/threads |

## 3. CI Runner & Build Matrix Mapping (`FR-OPS-03`)

| Target | GitHub Runner OS | Supported Arch (`workflow_dispatch`) | Notes / Host Constraint |
|---|---|---|---|
| Windows | `windows-latest` | `x64`, `arm64` (cross/native runner availability checked in P1.3) | Local host lacks VS C++ Build Tools (`ENV-02`) |
| Linux | `ubuntu-latest` (or `ubuntu-24.04-arm`) | `x64`, `arm64` | Verify arm64 runner availability in P1.3 |
| macOS | `macos-latest` | `arm64`, `x64` (Intel runner / cross-target) | **Requires macOS runner**; cannot build natively on Windows |
| Android | `ubuntu-latest` | `arm64`, `x64` (emulator/ABI splits) | Local host lacks Android `cmdline-tools` (`ENV-03`) |
| iOS | `macos-latest` | `arm64` (device) + simulator | **Requires macOS runner + Xcode**; signing secrets protected |
| Web / PWA | `ubuntu-latest` | `wasm32` (arch selector maps `all` → WASM bundle) | Ready locally (`wasm32-unknown-unknown` + Chrome installed) |

## 4. Known Platform Edge Cases & Design Commitments
- **Windows**: Long paths (`>260` chars / `\\?\` prefix), reserved device names (`CON`, `NUL`), NTFS junctions vs symlinks, case-insensitive collisions with case-sensitive sync peers.
- **Linux**: `fs.inotify.max_user_watches` exhaustion fallback to periodic diff scan, Wayland clipboard/drag-drop quirks, Snap/Flatpak sandbox path aliasing.
- **macOS**: Case-insensitive APFS default, NFC/NFD Unicode path normalization (`EC-01`), Trash vs `rm`, security-scoped bookmark staleness across reboot.
- **Android**: SAF URI persistence expiry, slow document-tree enumeration (avoid scanning tens of thousands of files blindly via SAF without throttling).
- **iOS**: Strict jetsam termination during indexing/OCR/embeddings — always stream chunks, bound concurrency to 1–2 small jobs, persist checkpoints.
- **Web/PWA**: No raw POSIX paths; show explicit storage-grant UI and disable unsupported native-only actions rather than mocking them.
