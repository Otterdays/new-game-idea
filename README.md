# New Game Idea

A 3D browser-based MMO built with **Three.js (WebGPU)**, **Bun**, **Rust**, and **Blender** (`.glb`).

## Stack
- **Client:** TypeScript + Three.js (WebGPU) + HTML/CSS UI
- **Assets:** Blender exported to `.glb` (glTF 2.0)
- **Web Gateway & Tooling:** Bun (bundler, static asset hosting, auth/REST API)
- **Game Server:** Rust authoritative server (fixed tick loop, binary WebSockets)

## Documentation
- [Project Summary](DOCS/SUMMARY.md)
- [Architecture](DOCS/ARCHITECTURE.md)
- [Style Guide](DOCS/STYLE_GUIDE.md)
- [Changelog](DOCS/CHANGELOG.md)

## Quick Start

1. Copy `.env.example` to `.env` (optional — defaults work locally out of the box).
2. Build the client bundle:
   ```bash
   bun run build:client
   ```
3. Run the Rust authoritative game server (Terminal 1):
   ```bash
   bun run start:server
   ```
4. Run the Bun web gateway (Terminal 2):
   ```bash
   bun run start:gateway
   ```
5. Open `http://127.0.0.1:3000` in two browser tabs to see two players moving in sync with **WASD / Arrow keys** (+ **Shift** to sprint).

## Status
First working multiplayer vertical slice is ready (engine structure + Starter Zone scene + binary WebSocket sync).
