<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Software Bill of Materials (SBOM)

Track all installed packages, versions, licenses, and security audit notes here. Update immediately on every package install or removal.

## Client (`client/` — TypeScript / Bun)
- `three` `0.188.0` (MIT) — 3D rendering engine (`three/webgpu` with WebGL2 fallback)
- `@types/three` `0.188.0` (MIT, dev) — TypeScript definitions for Three.js
- `typescript` `7.1.2` (Apache-2.0, dev) — Type checking

## Gateway (`gateway/` — Bun)
*Built-in Bun runtime APIs only (no external packages).*

## Game Server (`server/` — Rust / Cargo)
- `tokio` `1.55.0` (MIT) — Async runtime, TCP listener, timers, signals
- `tokio-tungstenite` `0.24.0` (MIT) — Async WebSocket server (binary frames)
- `futures-util` `0.3.34` (MIT / Apache-2.0) — Stream/sink combinators
- `dotenvy` `0.15.7` (MIT) — `.env` loader

## Audit Log
- **2026-12-23:** Added `three`, `@types/three`, `typescript` to `client/`; `tokio`, `tokio-tungstenite`, `futures-util`, `dotenvy` to `server/`. Zero external deps in `gateway/`.
- **2026-12-16:** Initialized SBOM prior to scaffolding code.
