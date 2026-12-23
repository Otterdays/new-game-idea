// [TRACE: ARCHITECTURE.md]
// [TRACE: protocol.md]

mod config;
mod protocol;
mod world;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use tokio::time::{interval, MissedTickBehavior};
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

use crate::config::Config;
use crate::protocol::{ClientMsg, ServerMsg};
use crate::world::World;

const BROADCAST_CAPACITY: usize = 64;

#[derive(Clone)]
struct SharedState {
    world: Arc<Mutex<World>>,
    tx: broadcast::Sender<Vec<u8>>,
    tick_rate_hz: u16,
}

#[tokio::main]
async fn main() {
    let config = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("config error: {err}");
            std::process::exit(1);
        }
    };

    let bind_addr = config.bind_addr();
    let listener = match TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("failed to bind {bind_addr}: {err}");
            std::process::exit(1);
        }
    };

    let (tx, _rx) = broadcast::channel::<Vec<u8>>(BROADCAST_CAPACITY);
    let state = SharedState {
        world: Arc::new(Mutex::new(World::new(
            config.move_speed_mps,
            config.world_half_extent,
        ))),
        tx,
        tick_rate_hz: config.tick_rate_hz,
    };

    println!(
        "game-server listening on ws://{bind_addr} (tick={}Hz, speed={}m/s, extent=+/-{}m)",
        config.tick_rate_hz, config.move_speed_mps, config.world_half_extent
    );

    let tick_handle = tokio::spawn(run_tick_loop(state.clone()));
    accept_loop(listener, state).await;
    tick_handle.abort();
    println!("game-server shut down");
}

async fn accept_loop(listener: TcpListener, state: SharedState) {
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                println!("shutdown signal received");
                break;
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, addr)) => {
                        tokio::spawn(handle_connection(stream, addr, state.clone()));
                    }
                    Err(err) => eprintln!("accept error: {err}"),
                }
            }
        }
    }
}

async fn run_tick_loop(state: SharedState) {
    let dt = 1.0 / f32::from(state.tick_rate_hz);
    let mut ticker = interval(Duration::from_secs_f64(1.0 / f64::from(state.tick_rate_hz)));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        ticker.tick().await;
        let snapshot = {
            let mut world = state.world.lock().await;
            world.step(dt);
            world.snapshot()
        };

        if state.tx.receiver_count() == 0 {
            continue;
        }
        match snapshot.encode() {
            Ok(bytes) => {
                let _ = state.tx.send(bytes);
            }
            Err(err) => eprintln!("snapshot encode error: {err}"),
        }
    }
}

async fn handle_connection(stream: TcpStream, addr: SocketAddr, state: SharedState) {
    let ws = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(err) => {
            eprintln!("websocket handshake failed for {addr}: {err}");
            return;
        }
    };

    let (mut writer, mut reader) = ws.split();
    let player_id = state.world.lock().await.add_player();
    let welcome = ServerMsg::Welcome {
        player_id,
        tick_rate_hz: state.tick_rate_hz,
    };

    if let Ok(bytes) = welcome.encode() {
        if let Err(err) = writer.send(Message::Binary(bytes)).await {
            eprintln!("failed to send welcome to player {player_id} ({addr}): {err}");
            cleanup_player(&state, player_id).await;
            return;
        }
    }

    println!("player {player_id} connected from {addr}");
    let mut rx = state.tx.subscribe();

    loop {
        tokio::select! {
            broadcast_msg = rx.recv() => {
                match broadcast_msg {
                    Ok(bytes) => {
                        if writer.send(Message::Binary(bytes)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = reader.next() => {
                match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        handle_client_binary(&state, player_id, &bytes).await;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => continue,
                    Some(Err(err)) => {
                        eprintln!("ws read error for player {player_id}: {err}");
                        break;
                    }
                }
            }
        }
    }

    cleanup_player(&state, player_id).await;
    println!("player {player_id} disconnected");
}

async fn handle_client_binary(state: &SharedState, player_id: u32, bytes: &[u8]) {
    match ClientMsg::decode(bytes) {
        Ok(ClientMsg::Input {
            seq: _,
            move_x,
            move_z,
            flags,
        }) => {
            state
                .world
                .lock()
                .await
                .apply_input(player_id, move_x, move_z, flags);
        }
        Err(err) => eprintln!("malformed message from player {player_id}: {err}"),
    }
}

async fn cleanup_player(state: &SharedState, player_id: u32) {
    state.world.lock().await.remove_player(player_id);
    if let Ok(bytes) = (ServerMsg::PlayerLeft { player_id }).encode() {
        let _ = state.tx.send(bytes);
    }
}
