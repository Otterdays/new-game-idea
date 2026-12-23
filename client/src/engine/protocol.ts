// [TRACE: shared/protocol.md]
// Binary wire protocol v1 (little-endian) shared with server/src/protocol.rs.

export const MSG_CLIENT_INPUT = 0x01;
export const MSG_SERVER_WELCOME = 0x10;
export const MSG_SERVER_SNAPSHOT = 0x11;
export const MSG_SERVER_PLAYER_LEFT = 0x12;

export const FLAG_SPRINT = 0x01;

export interface EntityState {
  id: number;
  x: number;
  y: number;
  z: number;
  yaw: number;
}

export interface ClientInput {
  seq: number;
  moveX: number; // -1, 0, 1
  moveZ: number; // -1, 0, 1
  flags: number;
}

export type ServerMessage =
  | { type: "welcome"; playerId: number; tickRateHz: number }
  | { type: "snapshot"; serverTick: number; entities: EntityState[] }
  | { type: "playerLeft"; playerId: number };

const INPUT_BYTE_LEN = 8;
const WELCOME_BYTE_LEN = 7;
const SNAPSHOT_HEADER_LEN = 7;
const SNAPSHOT_ENTITY_LEN = 20;
const PLAYER_LEFT_BYTE_LEN = 5;

export function encodeClientInput(input: ClientInput): ArrayBuffer {
  const buf = new ArrayBuffer(INPUT_BYTE_LEN);
  const view = new DataView(buf);
  view.setUint8(0, MSG_CLIENT_INPUT);
  view.setUint32(1, input.seq >>> 0, true);
  view.setInt8(5, Math.max(-1, Math.min(1, Math.trunc(input.moveX))));
  view.setInt8(6, Math.max(-1, Math.min(1, Math.trunc(input.moveZ))));
  view.setUint8(7, input.flags & 0xff);
  return buf;
}

export function decodeServerMessage(buffer: ArrayBuffer): ServerMessage | null {
  if (buffer.byteLength < 1) return null;
  const view = new DataView(buffer);
  const msgType = view.getUint8(0);

  if (msgType === MSG_SERVER_WELCOME) {
    if (buffer.byteLength !== WELCOME_BYTE_LEN) return null;
    return {
      type: "welcome",
      playerId: view.getUint32(1, true),
      tickRateHz: view.getUint16(5, true),
    };
  }

  if (msgType === MSG_SERVER_SNAPSHOT) {
    if (buffer.byteLength < SNAPSHOT_HEADER_LEN) return null;
    const serverTick = view.getUint32(1, true);
    const entityCount = view.getUint16(5, true);
    const expectedLen = SNAPSHOT_HEADER_LEN + entityCount * SNAPSHOT_ENTITY_LEN;
    if (buffer.byteLength !== expectedLen) return null;

    const entities: EntityState[] = new Array(entityCount);
    let offset = SNAPSHOT_HEADER_LEN;
    for (let i = 0; i < entityCount; i++) {
      entities[i] = {
        id: view.getUint32(offset, true),
        x: view.getFloat32(offset + 4, true),
        y: view.getFloat32(offset + 8, true),
        z: view.getFloat32(offset + 12, true),
        yaw: view.getFloat32(offset + 16, true),
      };
      offset += SNAPSHOT_ENTITY_LEN;
    }
    return { type: "snapshot", serverTick, entities };
  }

  if (msgType === MSG_SERVER_PLAYER_LEFT) {
    if (buffer.byteLength !== PLAYER_LEFT_BYTE_LEN) return null;
    return {
      type: "playerLeft",
      playerId: view.getUint32(1, true),
    };
  }

  return null;
}
