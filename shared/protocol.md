<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Binary Wire Protocol v1

All multi-byte values are **little-endian**.
This document is the single source of truth shared by `server/src/protocol.rs` and `client/src/engine/protocol.ts`.

## Client → Server

### `0x01` — `Input` (8 bytes)
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| 0 | `u8` | `msg_type` | Always `0x01` |
| 1 | `u32` | `seq` | Monotonic client input sequence |
| 5 | `i8` | `move_x` | `-1` left, `0` none, `+1` right |
| 6 | `i8` | `move_z` | `-1` forward (`-Z`), `0` none, `+1` back (`+Z`) |
| 7 | `u8` | `flags` | Bit 0: sprint |

## Server → Client

### `0x10` — `Welcome` (7 bytes)
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| 0 | `u8` | `msg_type` | Always `0x10` |
| 1 | `u32` | `player_id` | Server-assigned unique entity ID |
| 5 | `u16` | `tick_rate_hz` | Authoritative server tick rate (default 20) |

### `0x11` — `WorldSnapshot` (7 + `20 * N` bytes)
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| 0 | `u8` | `msg_type` | Always `0x11` |
| 1 | `u32` | `server_tick` | Monotonic server tick number |
| 5 | `u16` | `entity_count` | Number of entities (`N`) |

Repeated `N` times (20 bytes each):
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| +0 | `u32` | `id` | Entity/player ID |
| +4 | `f32` | `x` | World X position (meters) |
| +8 | `f32` | `y` | World Y position (meters) |
| +12 | `f32` | `z` | World Z position (meters) |
| +16 | `f32` | `yaw` | Facing angle in radians around Y |

### `0x12` — `PlayerLeft` (5 bytes)
| Offset | Type | Field | Notes |
| ---: | :--- | :--- | :--- |
| 0 | `u8` | `msg_type` | Always `0x12` |
| 1 | `u32` | `player_id` | Disconnected entity ID |
