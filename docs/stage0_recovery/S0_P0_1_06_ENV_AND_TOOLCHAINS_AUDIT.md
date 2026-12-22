# S0-P0.1-06 — SDKs, Toolchains (`flutter doctor`, Rust Targets, Native Libs), Disk & Environment Audit

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.1 (`Repository Audit`) → `S0-P0.1-06` *(final subphase of `P0.1`)*
- **Owner:** Platform + DevOps (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close `S0-P0.1-06` and Phase `P0.1`)*
- **Date:** 2026-12-22
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: single live toolchain/disk/`flutter doctor -v` probe *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Host Hardware, OS & Disk Footprint

| Metric | Live Measured Value | Operational Impact |
|---|---|---|
| OS | Microsoft Windows 11 Pro (`10.0.26300`, 26H2) | Local runtime target for Windows desktop & Web |
| CPU | Intel Core `i7-9750H` @ 2.60GHz (6 cores / 12 threads) | Adequate for Rust builds & small local tests |
| RAM | `15.85 GB` total (`1.85 GB` free at audit time) | High active memory pressure; limit parallel Cargo/Flutter/LLM runs |
| Disk `C:` | `53.28 GB` free / `204.63 GB` used | Hosts `C:\nexus-bench` (`8,100.1 MB` / ~`8.1 GB`) |
| Disk `I:` | `15.79 GB` free / `84.21 GB` used | Too tight for Rust `target/` or 10/100 GB media fixtures |
| `i:\nexus` on disk | `133.3 MB` total (including ignored `.dart_tool/`/`build/`; tracked blobs = `1.52 MB`) | Cleanly isolated from Cargo `target/` |
| `CARGO_TARGET_DIR` env | **Unset** in default shell | Risk of filling `I:` if a command forgets to set `C:\nexus-bench\target` |

---

## 2. Rust & Flutter Toolchains

### Rust (`rustup show`)
- **Installed toolchains:** `stable-x86_64-pc-windows-gnu`, `stable-x86_64-pc-windows-gnullvm` *(active, default)*, `stable-x86_64-pc-windows-msvc`
- **Installed targets on active toolchain:** `x86_64-pc-windows-gnullvm`, `wasm32-unknown-unknown`
- **Installed Cargo plugins:** `cargo-deny`, `cargo-audit`, **`cargo-llvm-cov`** *(present!)*
- **Missing Cargo plugins:** `flutter_rust_bridge_codegen`, `cargo-fuzz`, `cargo-nextest`

### Flutter (`flutter doctor -v`)
- **`[√]` Flutter:** `3.38.4` stable (`C:\Users\daya\flutter`), Dart `3.10.3`, DevTools `2.51.1`
- **`[√]` Windows Version:** Windows 11 26H2
- **`[√]` Chrome / Connected devices:** Chrome `159.0.8154.113`, Edge `159.0.4402.55`, Windows desktop
- **`[√]` Network resources:** All reachable
- **`[X]` Android toolchain:** Only WinGet `Google.PlatformTools` (`adb`) found — **`cmdline-tools` missing**; `%LOCALAPPDATA%\Android\Sdk` does not exist
- **`[X]` Visual Studio:** **Not installed** (`vswhere.exe` & `cl.exe` missing) — blocks local `flutter build windows` & MSVC linking

---

## 3. Native, Media, AI, Packaging & CLI Tools Matrix

| Category | Tool | Status | Blocks / Notes |
|---|---|---|---|
| VCS / GitHub | `git` | FOUND (`2.56.1`) | OK |
| VCS / GitHub | `gh` | **MISSING** (`ENV-04`) | Blocks CLI GitHub Actions & branch-protection checks (`S1-P1.3`) |
| Compilers / Build | `gcc`, `clang`, `llvm-objdump` | FOUND (LLVM-MinGW) | Powers default `gnullvm` Rust toolchain |
| Compilers / Build | `cl` / VS C++ Build Tools | **MISSING** (`ENV-02`) | Blocks **local** Windows Flutter build & MSVC `cdylib` (`S2-P2.1`) |
| Compilers / Build | `cmake`, `ninja` | **MISSING** (`ENV-05`) | Needed for local native C/C++ deps (e.g., `llama.cpp`/`ort`/Flutter desktop) |
| Packaging | `iscc` (Inno Setup 6) | **MISSING** locally | Present on GitHub Actions `windows-latest` runner (confirmed) |
| Mobile / DB | `adb`, `java` (JDK 17), `sqlite3` | FOUND | Ready for sideloading/inspection once `cmdline-tools` installed |
| Scripting | `uv`, `python`, `node`, `npm` | FOUND | OK |
| Media / OCR / Docs | `ffmpeg`, `ffprobe`, `tesseract`, `pdftoppm`, `libreoffice` | **MISSING** (`ENV-05`) | Blocks **local** native media/OCR/Office runtime tests (`S4-P4.3`, `S6`) |
| AI / Relay | `ollama`, `docker` | **MISSING** | Blocks local external LLM / containerized relay tests (`S5`, `S8`) |
| Bridge | `flutter_rust_bridge_codegen` | **MISSING** | Blocks **Stage 2 `S2-P2.1-02`** binding generation |
| Testing | `cargo-fuzz`, `cargo-nextest` | **MISSING** | Blocks local fuzzing (`S10-P10.2`; `libFuzzer` runs best on Linux CI) |

---

## 4. Environment Blockers Mapped to Master Roadmap v2 (`ENV-*`)

| ID | Status | Missing / Issue | First Blocking Subphase | Mitigation / Action |
|---|---|---|---|---|
| `ENV-01` | Active Constraint | `I:` `15.79 GB` free; `C:\nexus-bench` `8.1 GB` (`C:` `53.28 GB` free) | Ongoing / `S10-P10.1` | Keep `CARGO_TARGET_DIR=C:\nexus-bench\target` (consider user-level env var `DEBT-015`) |
| `ENV-02` | `BLOCKED` (local) | VS C++ Build Tools (`cl.exe`, `vswhere.exe`) | `S2-P2.1-02` | Install VS Build Tools or rely on `windows-latest` CI until installed |
| `ENV-03` | `BLOCKED` (local) | Android `cmdline-tools` / full SDK | `S9-P9.1-02` | Install Android SDK `cmdline-tools` + set `ANDROID_HOME` (or use CI) |
| `ENV-04` | `BLOCKED` (CLI) | `gh` CLI | `S1-P1.3-01` | Install `gh` & sign in, or manage policies via GitHub web UI |
| `ENV-05` | `BLOCKED` (local) | `cmake`, `ninja`, `ffmpeg`, `tesseract`, `pdftoppm`, `libreoffice` | `S4-P4.3-01` | Provision SPDX-clean packages or pure-Rust/WASM equivalents |
| `ENV-06` | `VALIDATED` | Git init + Apache-2.0 `LICENSE` | — | Resolved in `7d472ad` |
| `ENV-07` | `VALIDATED` | Antigravity config format compatibility | — | Verified in `S0-P0.1-04` (`AGENTS.md`, `SKILL.md`, `define_subagent`) |
| `DEBT-015` | Low | `CARGO_TARGET_DIR` unset in default shell | Ongoing | Set persistent user env var or wrapper script targeting `C:\nexus-bench\target` |

---

## 5. Acceptance Criteria Verification
- [x] Ran live `flutter doctor -v`, `rustup show`, tool probe, hardware/RAM check, and disk usage check.
- [x] Mapped every missing tool/SDK directly to `ENV-*` IDs and first blocking Master Roadmap v2 subphases.
- [x] Confirmed `C:\nexus-bench` (`8.1 GB`), `i:\nexus` (`133.3 MB`), and `1.85 GB` free RAM snapshot honestly.
- [x] Logged `DEBT-015` (`CARGO_TARGET_DIR` unset in default shell).
- [x] Read-only audit: zero installs, zero code/config/CI modifications.

## 6. Limitations & Next Step
- **Limitations:** Audits **Windows host only**; Linux, macOS, Android device, and iOS Xcode environments are not directly inspectable from this host (assessed via CI in Stage 9). No tools were installed during this read-only audit.
- **Phase Gate:** `S0-P0.1-06` completes all **6/6 subphases of Phase `P0.1` (`Repository Audit`)**.
- **Next Proposed Step (NOT Started):** Close **Phase `P0.1`** and begin **Phase `P0.2` → `S0-P0.2-01` (`Requirements Traceability Audit: FR-*/NFR-*/REQ-* vs actual code`)** — awaiting explicit user approval.
