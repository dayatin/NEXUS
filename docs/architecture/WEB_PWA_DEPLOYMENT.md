# NEXUS — Web / PWA Deployment Requirements

**Traces To**: `PLATFORM_MATRIX.md`, `FR-ARCH-01`, `FR-OPS-04`

## Browser & Security Headers
1. Serve over **HTTPS** (`localhost` exempted for local development) to enable PWA installation and service-worker caching.
2. Required headers for future multi-threaded Rust/WASM (`SharedArrayBuffer`) workloads:
   ```text
   Cross-Origin-Opener-Policy: same-origin
   Cross-Origin-Embedder-Policy: require-corp
   ```
3. Recommended baseline CSP: disallow inline script injection from untrusted previews (`default-src 'self'`, `object-src 'none'`, `frame-ancestors 'none'`).

## Honest Capability Boundaries
- Web/PWA does **not** support arbitrary OS filesystem traversal, persistent background watching, or heavy video transcoding.
- Do not advertise Web/PWA as parity with native desktop apps; surface `PlatformCapabilityProfile` honesty notices in Settings.
