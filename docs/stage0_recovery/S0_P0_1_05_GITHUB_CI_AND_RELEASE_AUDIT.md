# S0-P0.1-05 — GitHub Repo, 5 CI Workflows, Packaging, Security Policies & Release Gates Audit

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.1 (`Repository Audit`) → `S0-P0.1-05`
- **Owner:** DevOps (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Baseline Commit:** `6073bae` (`origin = https://github.com/dayatin/NEXUS.git`)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: single read-only audit of all 5 workflows, 5 templates, and `GITHUB_POLICIES.md` *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Workflow Syntax & Least-Privilege Matrix

All 5 workflows under `.github/workflows/` pass `pyyaml` parsing with **zero tabs** and default to **`permissions: { contents: read }`**:

| Workflow | Lines | YAML / Tabs | Top Permissions | Flutter Pin | Rust Pin | Actions `uses:` (Tag / SHA) | Secrets Used |
|---|---:|---|---|---|---|---|---|
| `ci.yml` | 95 | OK / `False` | `contents: read` | `"3.38.4"` | `@stable` (floating) | 6 / 0 | *(none)* |
| `build-matrix.yml` | 431 | OK / `False` | `contents: read` | `"3.38.4"` | *(matrix — not checked here)* | 8 / 0 | *(none)* |
| `security-audit.yml` | 46 | OK / `False` | `contents: read` | — | `@stable` (floating) | 4 / 0 | *(none)* |
| `performance.yml` | 31 | OK / `False` | `contents: read` | — | `@stable` (floating) | 3 / 0 | *(none)* |
| `release.yml` | 58 | OK / `False` | `contents: read` (`draft_release`: `contents: write` + `environment: release-approval`) | via `build-matrix.yml` | via `build-matrix.yml` | 3 / 0 | *(none — `GITHUB_TOKEN` only)* |

## 2. `.github/` Templates & Policies
- **Present (`5/5`):** `PULL_REQUEST_TEMPLATE.md`, `ISSUE_TEMPLATE/{bug_report,config,feature_request,security_note}.yml`.
- **`docs/engineering/GITHUB_POLICIES.md`:** Documents branch protection, security settings, protected `release-approval` environment, and signing secrets — **stale line 3** still states remote repo activation is `blocked` awaiting a GitHub URL (already pushed at `1530976`).
- **Live GitHub status:** Cannot be queried directly from CLI because `gh` CLI is missing (`ENV-04`). Branch protection, secret scanning, Dependabot alerts, and private vulnerability reporting remain **unverified** live.

## 3. Packaging & Release Gate Review
- **Windows (`build-matrix.yml` + `nexus.iss`):** `6073bae` fixed the flattened `data/` directory copy and added fail-fast layout assertions (`nexus_app.exe`, `flutter_windows.dll`, `data/icudtl.dat`, `data/flutter_assets`, plus `data/app.so` and Release VC++ CRT DLLs on `release`). **Not yet re-run live on GitHub Actions (`DEBT-005`).**
- **`release.yml`:**
  - Appropriately gated behind `workflow_dispatch` and `environment: release-approval`.
  - Honest signing notice included (warns assets are unsigned).
  - **Gaps:** No signing steps wired yet (`secrets=[]`), no gate verifying `ci.yml` + `security-audit.yml` passed on the tagged commit, no `concurrency` group, and `zip -r` wraps already-single-file `*-setup` executables into a redundant `.zip`.
- **`ci.yml` governance hygiene grep:** Covers `target`, `.dart_tool`, `build`, `.dll/.so/.dylib/.exe/.sqlite*/.nxv/.gguf/.onnx/.env/.key/.pem/.p12/.jks/.keystore`, but omits `.pdb`, `.zip/.tar/.gz`, `.apk/.aab/.ipa`, `.db/.sqlite3`, `.pfx`, `.bin`, `.safetensors`, `.pt`.
- **`security-audit.yml`:** Runs `cargo install --locked cargo-deny cargo-audit` uncached on every run (slower CI).
- **No cross-OS signing certs configured**; unsigned outputs correctly disclosed (`signed: false`).

---

## 4. Findings & Defects Logged (`SEC-*`, `DEBT-*`)

| ID | Severity | Type | Description | Evidence | Target Fix |
|---|---|---|---|---|---|
| `SEC-003` | Medium | Supply-Chain Hardening | All `24/24` GitHub Actions `uses:` references are tag-pinned (`@v4`, `@v2`, `@v0`, `@stable`) instead of full 40-char commit SHAs. | Section 1 | Stage 1 (`P1.3`) |
| `DEBT-013` | Medium | CI Reproducibility | `dtolnay/rust-toolchain@stable` floats (unlike pinned Flutter `"3.38.4"`), risking sudden `-D warnings` CI breaks; `security-audit.yml` compiles `cargo-deny`/`cargo-audit` uncached on every run. | `ci.yml`, `security-audit.yml`, `performance.yml` | Stage 1 (`P1.3`) |
| `DEBT-014` | Medium | Release Gate & Policy Drift | `release.yml` lacks code-signing wiring, CI/security pass gate, and `concurrency`, and re-zips `*-setup.exe`; `ci.yml` artifact grep misses `.pdb/.apk/.db/.zip/.pfx`; `GITHUB_POLICIES.md:3` is stale (`blocked` despite push at `1530976`). Live GitHub branch protection & alerts remain unverified (`gh` missing). | `release.yml`, `ci.yml:76`, `GITHUB_POLICIES.md:3` | Stage 1 (`P1.3`) & Stage 11 (`P11.1`) |

*(Existing cross-referenced IDs: `DEBT-001` `pubspec.yaml` vs `nexus.iss` version drift; `DEBT-005` `6073bae` live CI re-run pending.)*

---

## 5. Acceptance Criteria Verification
- [x] Validated YAML syntax, zero tabs, and least-privilege `permissions` across all `5/5` workflows.
- [x] Inventoried all `.github/` templates and audited `GITHUB_POLICIES.md`.
- [x] Reviewed `release.yml` gating, supply-chain pinning, toolchain pins, signing assumptions, and `ci.yml` hygiene checks.
- [x] Logged concrete findings (`SEC-003`, `DEBT-013`, `DEBT-014`).
- [x] Read-only audit: zero workflow/policy/code modifications.

## 6. Limitations & Next Step
- **Limitations:** Did not query live GitHub API/Actions runs, branch protection, Dependabot, or secret-scanning settings (`gh` CLI not installed; `ENV-04`). Did not execute `build-matrix.yml` line-by-line Rust toolchain pin inspection (first 230 lines checked for YAML/pins via script only; full matrix job checked in `S0-P0.1-01`).
- **Next Proposed Subphase:** **`S0-P0.1-06` — SDKs, Toolchains (`flutter doctor`, Rust Targets, Native Libs), Disk & Environment Audit** (`READY`, **not started** — awaiting explicit user approval). This will be the final subphase of **Phase P0.1**!
