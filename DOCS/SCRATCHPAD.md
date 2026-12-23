<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Scratchpad

## Active Tasks
- [x] Lock in core tech stack (Bun, Rust, Three.js WebGPU, Blender `.glb`, Binary WebSockets, Hub/Zoned MVP)
- [x] Initialize `DOCS/` structure and `README.md`
- [x] Push initial documentation commit to new private GitHub repository
- [x] Scaffold shared binary protocol (`shared/protocol.md`) and `.env.example`
- [x] Build Rust authoritative game server MVP (`server/`) with 11/11 unit tests passing
- [x] Build Bun HTTP gateway (`gateway/`) and Three.js WebGPU client engine + Starter Zone scene (`client/`)
- [x] User playtest verified in Brave + Opera (`Backend: WebGPU`, 3 synced players, live tick)
- [ ] Next feature (see `DOCS/HANDOFF.md`: Blender `.glb`, prediction/camera, MMO features, or ECS/persistence)

## Blockers
- None

## MID-TASK CHECKPOINT [2026-12-23]
- **Done:** Full first multiplayer vertical slice committed (`269069f`), pushed to `origin/main`, run locally, and visually verified in native WebGPU across Brave and Opera (3 connected players, synced server tick). Created `DOCS/HANDOFF.md`.
- **In Progress:** None (clean handoff point).
- **Next Action:** Read `DOCS/HANDOFF.md`, pick the next pillar with the user, and keep `server/src/protocol.rs` `ensure_len` dead_code cleanup in mind when touching protocol code.

## Last 5 Actions
1. **2026-12-23:** Created `DOCS/HANDOFF.md`, updated `SCRATCHPAD.md` and `SUMMARY.md`, preparing handoff commit & push.
2. **2026-12-23:** User verified live multiplayer playtest in Brave + Opera (native WebGPU, 3 synced player beans on tick 1674).
3. **2026-12-23:** Started Rust server (`127.0.0.1:9001`) and Bun gateway (`127.0.0.1:3000`) daemons.
4. **2026-12-23:** Committed and pushed MVP slice (`269069f`) to `origin/main`.
5. **2026-12-23:** Completed E2E binary WebSocket smoke test (+0.350 m per 50 ms tick verified).

## Out-of-Scope Observations
- None yet.
