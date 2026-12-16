<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# My Thoughts — Decisions & Rationale

## 2026-12-16: Core Stack & Architecture Decisions
- **Three.js (WebGPU) over Rust/WASM or Babylon.js:**
  - Faster client iteration and hot-reload with TypeScript + Bun.
  - Mature `.glb` (Blender) pipeline and straightforward HTML/CSS HUD overlays.
  - Lighter and more modular than Babylon.js while supporting modern WebGPU rendering.
- **Rust for Game Server + Bun for Gateway/Tooling:**
  - Rust provides predictable latency, low memory overhead, and safe concurrency for the authoritative 20–30 Hz tick loop.
  - Bun handles bundling, static asset delivery, and auth/REST APIs quickly without slowing down gameplay server compiles.
- **Binary WebSockets (abstracted for future WebTransport):**
  - Zero TLS/certificate headaches during local dev and universal browser support today.
  - Keeping transport behind a clean interface allows adding unreliable WebTransport channels later if needed.
- **Hub / Zoned MVP (50–200 CCU per zone):**
  - Keeps initial server architecture simple (single Rust instance) so we can ship playable gameplay fast, while leaving room to shard zones later.
