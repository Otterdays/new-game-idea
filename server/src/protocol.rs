// [TRACE: protocol.md]

use std::fmt;

pub const MSG_CLIENT_INPUT: u8 = 0x01;
pub const MSG_SERVER_WELCOME: u8 = 0x10;
pub const MSG_SERVER_WORLD_SNAPSHOT: u8 = 0x11;
pub const MSG_SERVER_PLAYER_LEFT: u8 = 0x12;

pub const FLAG_SPRINT: u8 = 0x01;

const INPUT_LEN: usize = 8;
const WELCOME_LEN: usize = 7;
const SNAPSHOT_HEADER_LEN: usize = 7;
const ENTITY_STATE_LEN: usize = 20;
const PLAYER_LEFT_LEN: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    Empty,
    UnknownMsgType(u8),
    InvalidLength { expected: usize, actual: usize },
    EntityCountOverflow(usize),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty binary message"),
            Self::UnknownMsgType(t) => write!(f, "unknown message type 0x{t:02x}"),
            Self::InvalidLength { expected, actual } => {
                write!(f, "invalid length: expected {expected}, got {actual}")
            }
            Self::EntityCountOverflow(n) => {
                write!(f, "entity count {n} exceeds u16::MAX")
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientMsg {
    Input {
        seq: u32,
        move_x: i8,
        move_z: i8,
        flags: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityState {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServerMsg {
    Welcome {
        player_id: u32,
        tick_rate_hz: u16,
    },
    WorldSnapshot {
        server_tick: u32,
        entities: Vec<EntityState>,
    },
    PlayerLeft {
        player_id: u32,
    },
}

impl ClientMsg {
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        let Some(&msg_type) = bytes.first() else {
            return Err(ProtocolError::Empty);
        };
        if msg_type != MSG_CLIENT_INPUT {
            return Err(ProtocolError::UnknownMsgType(msg_type));
        }
        if bytes.len() != INPUT_LEN {
            return Err(ProtocolError::InvalidLength {
                expected: INPUT_LEN,
                actual: bytes.len(),
            });
        }
        let seq = read_u32_le(bytes, 1)?;
        let move_x = bytes[5] as i8;
        let move_z = bytes[6] as i8;
        let flags = bytes[7];
        Ok(Self::Input {
            seq,
            move_x,
            move_z,
            flags,
        })
    }

    #[cfg(test)]
    pub fn encode(&self) -> Vec<u8> {
        match *self {
            Self::Input {
                seq,
                move_x,
                move_z,
                flags,
            } => {
                let mut buf = Vec::with_capacity(INPUT_LEN);
                buf.push(MSG_CLIENT_INPUT);
                buf.extend_from_slice(&seq.to_le_bytes());
                buf.push(move_x as u8);
                buf.push(move_z as u8);
                buf.push(flags);
                buf
            }
        }
    }
}

impl ServerMsg {
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        match self {
            Self::Welcome {
                player_id,
                tick_rate_hz,
            } => {
                let mut buf = Vec::with_capacity(WELCOME_LEN);
                buf.push(MSG_SERVER_WELCOME);
                buf.extend_from_slice(&player_id.to_le_bytes());
                buf.extend_from_slice(&tick_rate_hz.to_le_bytes());
                Ok(buf)
            }
            Self::WorldSnapshot {
                server_tick,
                entities,
            } => encode_snapshot(*server_tick, entities),
            Self::PlayerLeft { player_id } => {
                let mut buf = Vec::with_capacity(PLAYER_LEFT_LEN);
                buf.push(MSG_SERVER_PLAYER_LEFT);
                buf.extend_from_slice(&player_id.to_le_bytes());
                Ok(buf)
            }
        }
    }

    #[cfg(test)]
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        let Some(&msg_type) = bytes.first() else {
            return Err(ProtocolError::Empty);
        };
        match msg_type {
            MSG_SERVER_WELCOME => {
                ensure_len(bytes, WELCOME_LEN)?;
                Ok(Self::Welcome {
                    player_id: read_u32_le(bytes, 1)?,
                    tick_rate_hz: read_u16_le(bytes, 5)?,
                })
            }
            MSG_SERVER_WORLD_SNAPSHOT => decode_snapshot(bytes),
            MSG_SERVER_PLAYER_LEFT => {
                ensure_len(bytes, PLAYER_LEFT_LEN)?;
                Ok(Self::PlayerLeft {
                    player_id: read_u32_le(bytes, 1)?,
                })
            }
            other => Err(ProtocolError::UnknownMsgType(other)),
        }
    }
}

fn encode_snapshot(server_tick: u32, entities: &[EntityState]) -> Result<Vec<u8>, ProtocolError> {
    let count = u16::try_from(entities.len())
        .map_err(|_| ProtocolError::EntityCountOverflow(entities.len()))?;
    let mut buf = Vec::with_capacity(SNAPSHOT_HEADER_LEN + entities.len() * ENTITY_STATE_LEN);
    buf.push(MSG_SERVER_WORLD_SNAPSHOT);
    buf.extend_from_slice(&server_tick.to_le_bytes());
    buf.extend_from_slice(&count.to_le_bytes());
    for e in entities {
        buf.extend_from_slice(&e.id.to_le_bytes());
        buf.extend_from_slice(&e.x.to_le_bytes());
        buf.extend_from_slice(&e.y.to_le_bytes());
        buf.extend_from_slice(&e.z.to_le_bytes());
        buf.extend_from_slice(&e.yaw.to_le_bytes());
    }
    Ok(buf)
}

#[cfg(test)]
fn decode_snapshot(bytes: &[u8]) -> Result<ServerMsg, ProtocolError> {
    if bytes.len() < SNAPSHOT_HEADER_LEN {
        return Err(ProtocolError::InvalidLength {
            expected: SNAPSHOT_HEADER_LEN,
            actual: bytes.len(),
        });
    }
    let server_tick = read_u32_le(bytes, 1)?;
    let count = read_u16_le(bytes, 5)? as usize;
    let expected = SNAPSHOT_HEADER_LEN + count * ENTITY_STATE_LEN;
    ensure_len(bytes, expected)?;
    let mut entities = Vec::with_capacity(count);
    for i in 0..count {
        let base = SNAPSHOT_HEADER_LEN + i * ENTITY_STATE_LEN;
        entities.push(EntityState {
            id: read_u32_le(bytes, base)?,
            x: read_f32_le(bytes, base + 4)?,
            y: read_f32_le(bytes, base + 8)?,
            z: read_f32_le(bytes, base + 12)?,
            yaw: read_f32_le(bytes, base + 16)?,
        });
    }
    Ok(ServerMsg::WorldSnapshot {
        server_tick,
        entities,
    })
}

fn ensure_len(bytes: &[u8], expected: usize) -> Result<(), ProtocolError> {
    if bytes.len() != expected {
        return Err(ProtocolError::InvalidLength {
            expected,
            actual: bytes.len(),
        });
    }
    Ok(())
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, ProtocolError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or(ProtocolError::InvalidLength {
            expected: offset + 4,
            actual: bytes.len(),
        })?;
    let arr: [u8; 4] = slice.try_into().map_err(|_| ProtocolError::InvalidLength {
        expected: offset + 4,
        actual: bytes.len(),
    })?;
    Ok(u32::from_le_bytes(arr))
}

#[cfg(test)]
fn read_u16_le(bytes: &[u8], offset: usize) -> Result<u16, ProtocolError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or(ProtocolError::InvalidLength {
            expected: offset + 2,
            actual: bytes.len(),
        })?;
    let arr: [u8; 2] = slice.try_into().map_err(|_| ProtocolError::InvalidLength {
        expected: offset + 2,
        actual: bytes.len(),
    })?;
    Ok(u16::from_le_bytes(arr))
}

#[cfg(test)]
fn read_f32_le(bytes: &[u8], offset: usize) -> Result<f32, ProtocolError> {
    Ok(f32::from_le_bytes(read_u32_le(bytes, offset)?.to_le_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_roundtrip() {
        let msg = ClientMsg::Input {
            seq: 42,
            move_x: -1,
            move_z: 1,
            flags: FLAG_SPRINT,
        };
        let bytes = msg.encode();
        assert_eq!(bytes.len(), INPUT_LEN);
        assert_eq!(bytes[0], MSG_CLIENT_INPUT);
        assert_eq!(ClientMsg::decode(&bytes), Ok(msg));
    }

    #[test]
    fn welcome_roundtrip() {
        let msg = ServerMsg::Welcome {
            player_id: 7,
            tick_rate_hz: 20,
        };
        let bytes = msg.encode().expect("welcome encodes");
        assert_eq!(bytes.len(), WELCOME_LEN);
        assert_eq!(ServerMsg::decode(&bytes), Ok(msg));
    }

    #[test]
    fn world_snapshot_roundtrip() {
        let msg = ServerMsg::WorldSnapshot {
            server_tick: 123,
            entities: vec![
                EntityState {
                    id: 1,
                    x: 1.5,
                    y: 0.0,
                    z: -2.25,
                    yaw: 0.75,
                },
                EntityState {
                    id: 2,
                    x: -3.0,
                    y: 0.0,
                    z: 4.0,
                    yaw: -1.5,
                },
            ],
        };
        let bytes = msg.encode().expect("snapshot encodes");
        assert_eq!(bytes.len(), SNAPSHOT_HEADER_LEN + 2 * ENTITY_STATE_LEN);
        assert_eq!(ServerMsg::decode(&bytes), Ok(msg));
    }

    #[test]
    fn player_left_roundtrip() {
        let msg = ServerMsg::PlayerLeft { player_id: 99 };
        let bytes = msg.encode().expect("player_left encodes");
        assert_eq!(bytes.len(), PLAYER_LEFT_LEN);
        assert_eq!(ServerMsg::decode(&bytes), Ok(msg));
    }

    #[test]
    fn empty_and_invalid_client_messages_rejected() {
        assert_eq!(ClientMsg::decode(&[]), Err(ProtocolError::Empty));
        assert_eq!(
            ClientMsg::decode(&[0x99, 0, 0, 0, 0, 0, 0, 0]),
            Err(ProtocolError::UnknownMsgType(0x99))
        );
        assert_eq!(
            ClientMsg::decode(&[MSG_CLIENT_INPUT, 1, 2, 3]),
            Err(ProtocolError::InvalidLength {
                expected: INPUT_LEN,
                actual: 4,
            })
        );
    }

    #[test]
    fn invalid_server_snapshot_length_rejected() {
        let bad = vec![MSG_SERVER_WORLD_SNAPSHOT, 0, 0, 0, 0, 1, 0];
        assert_eq!(
            ServerMsg::decode(&bad),
            Err(ProtocolError::InvalidLength {
                expected: SNAPSHOT_HEADER_LEN + ENTITY_STATE_LEN,
                actual: SNAPSHOT_HEADER_LEN,
            })
        );
    }
}
