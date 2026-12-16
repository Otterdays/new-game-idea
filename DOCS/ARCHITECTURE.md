<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Architecture

**Last Updated:** 2026-12-16

## High-Level System Overview

```mermaid
flowchart TD
    Client["Browser Client (TS + Three.js WebGPU)\nBlender .glb Assets + HTML/CSS HUD"]
    Gateway["Bun Web Gateway\nClient Bundle, .glb Static Assets, Auth/REST API"]
    GameServer["Rust Authoritative Game Server\nFixed Tick Loop (20-30 Hz), Spatial Interest, Validation"]
    DB["Database (SQLite MVP -> Postgres)\nAccounts, Characters, Inventory"]

    Client -- "HTTP / REST" --> Gateway
    Client <-- "Binary WebSockets (20-30 Hz)" --> GameServer
    Gateway --> DB
    GameServer --> DB
```

## Core Stack

| Layer | Technology | Responsibility |
| :--- | :--- | :--- |
| **3D Client** | TypeScript + **Three.js (WebGPU)** | WebGPU rendering, skeletal animation, `.glb` loading, HTML/CSS HUD |
| **3D Assets** | **Blender** -> `.glb` (glTF 2.0) | Models, rigs, animations (Meshopt/Draco + KTX2 compression) |
| **Web / Gateway** | **Bun** | Frontend bundling/dev server, static `.glb` hosting, auth & REST endpoints |
| **Game Server** | **Rust** (Tokio) | Authoritative simulation, fixed-timestep loop, movement/combat validation, spatial interest management |
| **Transport** | **Binary WebSockets** | Real-time state sync; abstracted so WebTransport can be added later without gameplay rewrites |
| **Serialization** | Binary Schema (TBD: FlatBuffers / Protobuf / custom) | Shared compact wire format between Rust server and TS client (no JSON in the tick loop) |
| **Persistence** | SQLite (MVP) -> Postgres | Accounts, characters, inventory, persistent world state |

## Scale Target (MVP)
- **Model:** Hub / Zoned MMO
- **Target Concurrency:** 50–200 concurrent players per zone on a single Rust server instance
- **Upgrade Path:** Clean zone/transport boundaries allow sharding or WebTransport later without rewriting core simulation logic.

## Open Architecture Topics (Next Up)
- Gameplay & movement model (client-side prediction, reconciliation, interpolation)
- Server entity/ECS layout
- Shared binary protocol schema choice
- Blender export & asset pipeline conventions
- Monorepo folder structure (`client/`, `gateway/`, `server/`, `shared/`)
