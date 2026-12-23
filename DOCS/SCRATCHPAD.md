<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Scratchpad

## Active Tasks
- [x] Lock in core tech stack (Bun, Rust, Three.js WebGPU, Blender `.glb`, Binary WebSockets, Hub/Zoned MVP)
- [x] Initialize `DOCS/` structure and `README.md`
- [x] Push initial documentation commit to new private GitHub repository
- [x] Scaffold shared binary protocol (`shared/protocol.md`) and `.env.example`
- [x] Build Rust authoritative game server MVP (`server/`) with 11/11 unit tests passing
- [x] Build Bun HTTP gateway (`gateway/`) and Three.js WebGPU client engine + Starter Zone scene (`client/`)
- [ ] User playtest in browser (and decide next feature: Blender `.glb` character, client prediction, or world props)

## Blockers
- None

## Last 5 Actions
1. **2026-12-23:** Updated `SBOM.md`, `SCRATCHPAD.md`, `CHANGELOG.md`, and `README.md` for MVP working example.
2. **2026-12-23:** Helium subagent completed Rust authoritative server (`server/`) with `cargo test` 11/11 passed, 0 warnings.
3. **2026-12-23:** Built Bun gateway (`gateway/`), Three.js WebGPU engine (`client/src/engine/`), and Starter Zone scene (`client/src/scenes/starter-zone.ts`); `tsc --noEmit` and `bun build` passed.
4. **2026-12-23:** Defined Binary Wire Protocol v1 (`shared/protocol.md`) and `.env.example`.
5. **2026-12-16:** Pushed initial docs to private GitHub repo `Otterdays/new-game-idea`.

## Out-of-Scope Observations
- None yet.
