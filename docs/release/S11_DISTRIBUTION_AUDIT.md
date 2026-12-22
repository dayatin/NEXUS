# NEXUS — Distribution, Packaging, Checksums & SBOM Audit (`S11-P11.1-01`)

**Date:** 2026-12-22 · **Version:** `0.1.0` (`pubspec.yaml` `0.1.0+1`) · **License:** Apache-2.0 (`LICENSE`, 201 lines)  
**Scope:** Audit of release/packaging manifests, workflows, checksum/manifest/SBOM steps, version/SPDX parity, and local Web/PWA bundle integrity.  
**Honest Signing Status:** **ALL CI/local artifacts are UNSIGNED (`"signed": false`)** — no signing certificates, notarization credentials, or Android production keystores are configured.

---

## 1. Version & License Parity (Verified)

| Surface | Path | Version | License / Notice | Parity |
|---|---|---|---|---|
| Rust workspace | [Cargo.toml](../../Cargo.toml) | `0.1.0` (`edition = "2024"`) | `Apache-2.0` (`publish = false`) | OK |
| All 21 crates | `crates/*/Cargo.toml` | `version.workspace = true` | `license.workspace = true` (`0` mismatches) | OK |
| Flutter app | [pubspec.yaml](../../apps/nexus_app/pubspec.yaml) | `0.1.0+1` | `publish_to: 'none'` | OK |
| Windows installer | [nexus.iss](../../apps/nexus_app/windows/installer/nexus.iss) | `#define MyAppVersion "0.1.0"` | No `LicenseFile=` entry yet | Minor gap |
| Build matrix metadata | [build-matrix.yml](../../.github/workflows/build-matrix.yml) | Hardcoded `"0.1.0"` in `metadata.json` & `/DMyAppVersion=0.1.0` | Honest `"signed": false` + `installability_note` | Minor drift risk |

---

## 2. Per-Platform Packaging & Signing Matrix

| Target | Artifact Format in `build-matrix.yml` | Layout / Integrity Checks | Signing / Installability Status | Local Build Run? |
|---|---|---|---|---|
| **Windows x64** (`release`) | Flat folder (`nexus_app.exe`, `flutter_windows.dll`, `data\app.so`, `icudtl.dat`, `flutter_assets\`, Release VC++ CRT DLLs; `.pdb` excluded) + optional Inno Setup `.exe` | Fail-fast check verifies `data\` is **not** flattened and no `*D.dll` debug libs shipped | **Unsigned** (SmartScreen warning expected; `PrivilegesRequired=lowest`) | **No** (`ENV-02` missing) |
| **Windows x64** (`debug`) | Tagged `-NOT-PORTABLE` + `00_NOT_PORTABLE_DEBUG_BUILD.txt` | Warns MSVC Debug CRTs cannot be redistributed | Not portable / dev-only | **No** (`ENV-02`) |
| **Linux x64** | `.tar.gz` inside `out/app/` (preserves `+x` & symlinks) + `ldd` log | Double-archive risk when `release.yml` zips `out/app/` (see §4) | Unsigned (no OS gate; GTK 3 required) | **No** (no Linux host) |
| **macOS** (`arm64`/`x64`) | `ditto -c -k --keepParent` `.zip` inside `out/app/` | Double-archive risk in `release.yml` (see §4) | **Unsigned / un-notarized** (Gatekeeper blocks without `xattr` or Apple ID signing) | **No** (no macOS host) |
| **Android** (`arm64`/`x64`) | `.apk` inside `out/app/` | Copied cleanly | **Debug-keystore signed only** — NOT Play Store signed | **No** (`ENV-03` missing) |
| **iOS** (`arm64`) | `flutter build ios --no-codesign` `.zip` | Double-archive risk in `release.yml` (see §4) | **Unsigned / NOT installable on stock iOS** without Apple signing/provisioning | **No** (no macOS/Xcode) |
| **Web / PWA** | Static `build/web/*` copied flat to `out/app/` | `LAUNCH_README.txt` warns against `file://` | Ready for static HTTPS host (add CSP/COOP/COEP headers) | **Yes** (`S9-P9.2-02`) |

---

## 3. Checksums, Manifests & SBOM Pipeline

- **SBOM (`build-matrix.yml` line 360):** Uses `anchore/sbom-action@v0` generating CycloneDX JSON (`out/meta/sbom.cdx.json`) per target.
- **Per-target manifest & checksums (`build-matrix.yml` lines 396–397):** Emits `out/meta/manifest.txt`, `out/meta/metadata.json`, and `out/meta/SHA256SUMS.txt` (`sha256sum`).
- **Release checksums (`release.yml` line 57):** Emits `RELEASE_SHA256SUMS.txt` across `release-assets/*`, creates a **`--draft`** GitHub Release gated by `environment: release-approval`, and includes an explicit **Signing Notice**.
- **Local Web bundle sample hashes verified in this session** (`apps/nexus_app/build/web`, `9` top-level files):
  - `index.html` SHA-256: `285DAF4082F0A6C0370AF74811E72D2143EA4CF013283A3FA929B2E96F5C2C36`
  - `main.dart.js` SHA-256: `620A18973868EBC8336FD40B9F3ED1D37A3342A99537DD72D95BA4B89F7F5857`

---

## 4. Concrete Packaging & Release Findings (Non-Blocking for Audit, Actionable Before GA)

1. **`release.yml` double-archiving on Linux / macOS / iOS (Medium):** `build-matrix.yml` emits `*.tar.gz` / `*.zip` inside `out/app/`, and `release.yml` lines 51–53 re-zip non-`*-setup` folders (`zip -r "../../release-assets/${name}.zip" .`), causing `.zip`-inside-`.zip` / `.tar.gz`-inside-`.zip`. Only raw folder payloads (Windows portable, Web) should be zipped at release time.
2. **Hardcoded `"0.1.0"` in `build-matrix.yml` (Low):** `metadata.json` and `/DMyAppVersion=0.1.0` should read from `Cargo.toml` / input tag before bumping to `0.2.0+`.
3. **`xargs sha256sum` whitespace safety (Low):** Switch line 397 of `build-matrix.yml` to `find ... -print0 | sort -z | xargs -0 sha256sum` to be safe against future paths with spaces.
4. **Inno Setup metadata polish (Low):** [nexus.iss](../../apps/nexus_app/windows/installer/nexus.iss) omits `LicenseFile=..\..\..\..\LICENSE`, `UninstallDisplayIcon={app}\nexus_app.exe`, and `SignTool=` (acceptable for unsigned alpha).
5. **Supply-chain pinning (`SEC-003`, Medium):** `release.yml` / `build-matrix.yml` actions (`checkout@v4`, `download-artifact@v4`, `upload-artifact@v4`, `rust-toolchain@stable`, `flutter-action@v2`, `sbom-action@v0`) are tag/branch-pinned rather than 40-char commit SHAs.
6. **Live CI verification (`ENV-04` / `DEBT-005`):** GitHub Actions runs, `release-approval` environment rules, and SBOM artifact uploads were **not** verified live from this host (`gh` CLI absent).
7. **Native bridge completeness (`DEBT-007`):** Until FRB `2.13.0` codegen refresh and `cdylib` linking are completed, packaged native apps expose honest `modelUnavailable` states for newer Stage 3–9 endpoints.

---

## 5. Honest Audit Conclusion

No tag was created, no GitHub Release was published, and no artifact was claimed signed or notarized. The distribution pipeline is **transparent and draft-safe** (`--draft` + `release-approval` + honest unsigned notices + CycloneDX SBOM + SHA-256 sums), with concrete pre-GA hardening items captured above for **`S11-P11.2-01`**.
