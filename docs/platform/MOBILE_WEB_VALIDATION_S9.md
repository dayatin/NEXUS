# NEXUS — Mobile & Web/PWA Validation Report (`S9-P9.1-02`)

**Date:** 2026-12-22 · **Host OS:** Windows 11 (`26H2`, `windows-x64`) · **Flutter:** `3.38.4` / Dart `3.10.3`

> Honest status rule: no unrun Android APK or iOS IPA local build is claimed as verified.

## 1. Local Host Toolchain Status (`flutter doctor -v`)
- **Web / Chrome `159`:** Ready — `flutter build web --release` + Wasm dry run execute locally and succeed.
- **Android toolchain (`ENV-03`):** `cmdline-tools` **missing** — local APK/AAB builds cannot run on this host until installed (CI uses `ubuntu-latest` + Temurin 17).
- **iOS toolchain:** **Unavailable** (Windows host; requires macOS + Xcode; CI uses `macos-latest` with `--no-codesign`).

## 2. Per-Platform Mobile & Web Matrix

| Platform | Config / Manifest Audit | Privacy & Sandbox | Packaging / CI (`build-matrix.yml`) | Runtime Verification | Signing |
|---|---|---|---|---|---|
| **Android (`arm64`/`x64`)** | `applicationId = dev.nexus.nexus_app`; `Java 17`; `AndroidManifest.xml` **hardened** (`allowBackup="false"`, `fullBackupContent="false"`) | **`INTERNET` absent from `main/AndroidManifest.xml`** (only in `debug/` & `profile/` for Flutter dev tooling). OS cloud backup disabled so SQLite/indexes cannot leak off-device (`DEBT-017`). Scoped storage (SAF/MediaStore) adapter pending. | CI builds per-ABI APKs (`android-arm64`, `android-x64`) | **Not run locally** (`ENV-03`); CI pending live Actions check (`ENV-04`) | **Debug keystore only** (`build.gradle.kts` `signingConfigs.getByName("debug")`) — NOT Play Store production signed |
| **iOS (`arm64`)** | `Info.plist` clean (`CFBundleDisplayName = NEXUS`); no tracking keys (`NSUserTrackingUsageDescription` absent), no arbitrary loads (`NSAllowsArbitraryLoads` absent) | App Sandbox enforced; security-scoped file URL adapter and `ITSAppUsesNonExemptEncryption` declaration pending native bridge / Stage 11 release prep | CI builds unsigned `--no-codesign` `.app` zip via `ditto` (NOT installable on stock devices) | **Not run locally** (Windows host); CI pending live Actions check (`ENV-04`) | **Unsigned** (requires Apple Developer provisioning / TestFlight / App Store) |
| **Web / PWA (`wasm32`/`js`)** | `manifest.json` (`NEXUS`, `standalone`, `#0B6E7D`) + all 4 icon PNGs (`192`, `512`, maskable `192`/`512`) + `favicon.png` verified on disk; `index.html` **hardened** (`referrer=no-referrer`, `theme-color=#0B6E7D`) | Zero external CDNs, analytics, or third-party scripts. Runs honestly unlinked (`web: false`, zero `dart:ffi` contamination). | CI stages static bundle + `LAUNCH_README.txt` (must be served over HTTP/HTTPS, not `file://`) | **Verified locally:** `flutter build web --release` (Wasm dry run succeeded); browser live-serve check deferred to `S10-P10.3-01` | N/A (HTTPS required in production) |

## 3. Web/PWA Production Deployment Header Recommendations
Serve static `build/web/` behind HTTPS with:
- `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` (required when enabling multi-threaded Rust WASM / `SharedArrayBuffer`)
- `Content-Security-Policy` restricting `default-src 'self'` (allowing `'wasm-unsafe-eval'` only if CanvasKit/Wasm build requires it, verified in a real browser)
- `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`

## 4. Concrete Fixes Applied in `S9-P9.1-02`
- **`apps/nexus_app/android/app/src/main/AndroidManifest.xml`:** Added `android:allowBackup="false"` and `android:fullBackupContent="false"` to prevent silent OS cloud/ADB backup of local SQLite databases, indexes, and recovery drafts.
- **`apps/nexus_app/web/index.html`:** Added `<meta name="referrer" content="no-referrer">` and `<meta name="theme-color" content="#0B6E7D">`.

## 5. Remaining Gaps & Honest Limitations
- Android `build.gradle.kts` still uses debug signing for `release` builds (intentional smoke-test config until production keystore secrets exist in Stage 11).
- Native Android SAF/MediaStore and iOS security-scoped URL adapters remain pending FRB bridge refresh (`DEBT-007`) and native toolchain provisioning (`ENV-03` / macOS runner).
- Web/PWA does not yet bundle a Rust WASM engine (`DEBT-007` / Stage 9–10 scope); UI honestly displays unlinked states with zero fake data.
