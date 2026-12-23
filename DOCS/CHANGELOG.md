<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Changelog

All notable changes to this project will be documented in this file.  
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- **2026-12-23:** First working vertical slice: shared binary wire protocol v1 (`shared/protocol.md`), Rust authoritative WebSocket game server (`server/`, 11 unit tests), Bun HTTP gateway (`gateway/`), and Three.js WebGPU client engine (`client/src/engine/`) with Starter Zone 3D scene (`client/src/scenes/starter-zone.ts`).
- **2026-12-16:** Initialized project documentation (`DOCS/`), `README.md`, and `.gitignore`.
- **2026-12-16:** Defined core architecture stack (TypeScript + Three.js WebGPU, Bun gateway, Rust game server, Blender `.glb` pipeline, binary WebSockets).
