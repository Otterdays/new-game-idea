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

## Status
Currently in initial architecture and design phase.
