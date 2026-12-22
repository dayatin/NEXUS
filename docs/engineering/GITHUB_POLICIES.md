# NEXUS — GitHub Repository Policies & Remote Activation Checklist

**Status**: Local workflows & `deny.toml` authored (`P1.3/S1`). Remote `origin` is configured and pushed (`https://github.com/dayatin/NEXUS.git`, `1530976`). Branch protection verification, security alerts, and live `6073bae` Actions re-run remain pending (`gh` CLI `ENV-04` not installed locally).

## 1. Repository Creation & Branch Protection (`main`)
1. Create the GitHub repository (private or public per `OQ-07` license decision).
2. Add remote and push `main`:
   ```powershell
   git remote add origin <YOUR_REPO_URL>
   git push -u origin main
   ```
3. Configure **Branch Protection / Ruleset** on `main`:
   - Require Pull Request with ≥ 1 approving review (Security + QA required on sensitive paths).
   - Require status checks to pass: `Rust Check, Clippy, Test & WASM32`, `Flutter Analyze, Test & Web Release Build`, `Repo Hygiene & Skill/Rule Sanity`, `Cargo Deny & Cargo Audit`.
   - Block force-pushes and branch deletion; require signed commits where configured.

## 2. Security Settings
- Enable **Private Vulnerability Reporting** (matches [SECURITY.md](../../SECURITY.md)).
- Enable **Dependabot alerts** and **Secret scanning + push protection**.
- Keep GitHub Actions workflow permissions defaulted to **Read repository contents** (`contents: read`).

## 3. Protected Signing Secrets & Environments
Create a GitHub Environment named **`release-approval`** with required human reviewers before `release.yml` can draft/publish releases. Store signing material ONLY in protected environment secrets:
- **Windows**: `WINDOWS_CERT_PFX_BASE64`, `WINDOWS_CERT_PASSWORD`
- **macOS / iOS**: `APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_PROVISIONING_PROFILE_BASE64`, `APPLE_NOTARY_KEY_ID`, `APPLE_NOTARY_ISSUER_ID`, `APPLE_NOTARY_PRIVATE_KEY`
- **Android**: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`

Until these secrets are configured and wired, CI outputs carry `signed: false` and explicit unsigned warnings per `FR-OPS-04`.

## 4. P1.3/S2 Live Validation Checklist
- [ ] Run `CI` on `main` push (all 3 jobs green).
- [ ] Run `Security & Dependency Audit` (`cargo-deny` + `cargo-audit` + CycloneDX SBOM).
- [ ] Run `Platform Build Matrix` with selective input (e.g. `platform=web`, `arch=all`, `build_type=release`) verifying **only 1 target** runs.
- [ ] Run `Platform Build Matrix` with `platform=all`, `arch=all`, `build_type=release` verifying separate per-platform artifacts + checksums + manifests + SBOMs.
