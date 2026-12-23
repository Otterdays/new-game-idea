<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Handoff Document

**Date:** 2026-12-23  
**Repo:** `https://github.com/Otterdays/new-game-idea` (private, branch `main`)  
**Status:** First multiplayer vertical slice **verified live in native WebGPU** across multiple browsers (Brave + Opera).

## What Works Right Now
- **Stack locked in:** TypeScript + Three.js (`three/webgpu` v0.188.0), Bun gateway/bundler (v1.3.10), Rust authoritative server (`game-server`, Tokio + `tokio-tungstenite`), Blender `.glb` asset plan, Binary WebSockets (abstracted via `GameTransport` for future WebTransport).
- **Binary Wire Protocol v1:** Documented in [shared/protocol.md](../shared/protocol.md) (`0x01 Input`, `0x10 Welcome`, `0x11 WorldSnapshot`, `0x12 PlayerLeft`, all little-endian).
- **Rust Authoritative Server (`server/`):**
  - 20 Hz fixed tick loop, ring spawning, normalized diagonal movement, sprint (`1.5x`), world bounds clamping (`±40 m`), graceful Ctrl+C shutdown.
  - `cargo test`: **11/11 passed**.
  - Verified live via E2E smoke test and 3 simultaneous browser tabs (`Status: open`, synced `Server Tick`, 3 player beans moving correctly).
- **Bun Gateway (`gateway/`):**
  - Zero external deps. Serves client bundle (`/dist/*`), static `/assets/*.glb`, `/api/health`, and `/api/config` (`wsUrl` from env).
- **Three.js WebGPU Client (`client/`):**
  - `client/src/engine/`: `renderer.ts` (WebGPU + auto WebGL2 fallback), `transport.ts`, `protocol.ts`, `input.ts`, `game-loop.ts`.
  - `client/src/scenes/starter-zone.ts`: Ground/grid, lighting, pillars + rotating beacon, local cyan + remote orange capsule ("bean") avatars with visors, follow camera.
  - Confirmed rendering on **native WebGPU** in both Brave and Opera.
  - `tsc --noEmit` and `bun run build:client` pass cleanly.

## How to Resume & Run
```bash
# Optional: copy .env.example to .env to customize ports/URLs
bun run build:client     # Rebuild client bundle after TS edits
bun run start:server     # Terminal 1: Rust server on ws://127.0.0.1:9001
bun run start:gateway    # Terminal 2: Bun gateway on http://127.0.0.1:3000
```
Open `http://127.0.0.1:3000` in two or more browser tabs. Controls: **WASD / Arrows** to move, **Shift** to sprint.

## Known Minor Notes
- `server/src/protocol.rs:221` has 1 non-blocking `dead_code` warning (`fn ensure_len` unused when compiling the bin target). Clean it up next time `protocol.rs` is touched.
- Background server daemons started in the previous session may still be running until stopped or session ends.

## Suggested Next Steps (Pick One)
1. **Blender `.glb` pipeline:** Load a real rigged/animated `.glb` character or plaza props from `client/public/assets/`.
2. **Movement & camera feel:** Client-side prediction/reconciliation, mouse-orbit camera, jump, obstacle collision.
3. **Core MMO slice:** Player names/chat, combat/abilities, or NPCs.
4. **Engine/server structure:** ECS layout, zone partitioning, or SQLite persistence for accounts/characters.
