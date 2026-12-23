// [TRACE: ARCHITECTURE.md]

use std::collections::HashMap;
use std::f32::consts::TAU;

use crate::protocol::{EntityState, ServerMsg, FLAG_SPRINT};

const SPAWN_RING_RADIUS_M: f32 = 2.5;
const SPAWN_RING_SLOTS: f32 = 8.0;
const SPRINT_MULTIPLIER: f32 = 1.5;

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    move_x: i8,
    move_z: i8,
    flags: u8,
}

#[derive(Debug)]
pub struct World {
    players: HashMap<u32, PlayerState>,
    next_player_id: u32,
    tick: u32,
    move_speed_mps: f32,
    world_half_extent: f32,
}

impl World {
    pub fn new(move_speed_mps: f32, world_half_extent: f32) -> Self {
        Self {
            players: HashMap::new(),
            next_player_id: 1,
            tick: 0,
            move_speed_mps,
            world_half_extent,
        }
    }

    pub fn add_player(&mut self) -> u32 {
        let id = self.next_player_id;
        self.next_player_id = self.next_player_id.wrapping_add(1).max(1);

        // Spread new players on a small ring so concurrent joins do not stack at origin.
        let slot = ((id - 1) as f32) % SPAWN_RING_SLOTS;
        let angle = (slot / SPAWN_RING_SLOTS) * TAU;
        let radius = SPAWN_RING_RADIUS_M.min(self.world_half_extent);
        let x = (angle.cos() * radius).clamp(-self.world_half_extent, self.world_half_extent);
        let z = (angle.sin() * radius).clamp(-self.world_half_extent, self.world_half_extent);

        self.players.insert(
            id,
            PlayerState {
                id,
                x,
                y: 0.0,
                z,
                yaw: (-x).atan2(-z),
                move_x: 0,
                move_z: 0,
                flags: 0,
            },
        );
        id
    }

    pub fn remove_player(&mut self, id: u32) -> bool {
        self.players.remove(&id).is_some()
    }

    pub fn apply_input(&mut self, id: u32, move_x: i8, move_z: i8, flags: u8) {
        if let Some(player) = self.players.get_mut(&id) {
            player.move_x = move_x.clamp(-1, 1);
            player.move_z = move_z.clamp(-1, 1);
            player.flags = flags;
        }
    }

    pub fn step(&mut self, dt: f32) {
        let limit = self.world_half_extent;
        for player in self.players.values_mut() {
            let ix = f32::from(player.move_x);
            let iz = f32::from(player.move_z);
            let len_sq = ix * ix + iz * iz;
            if len_sq > 0.0 {
                let len = len_sq.sqrt();
                let sprint = if (player.flags & FLAG_SPRINT) != 0 {
                    SPRINT_MULTIPLIER
                } else {
                    1.0
                };
                let speed = self.move_speed_mps * sprint;
                let dx = (ix / len) * speed * dt;
                let dz = (iz / len) * speed * dt;
                player.x = (player.x + dx).clamp(-limit, limit);
                player.z = (player.z + dz).clamp(-limit, limit);
                player.yaw = dx.atan2(dz);
            }
        }
        self.tick = self.tick.wrapping_add(1);
    }

    pub fn snapshot(&self) -> ServerMsg {
        let mut entities: Vec<EntityState> = self
            .players
            .values()
            .map(|p| EntityState {
                id: p.id,
                x: p.x,
                y: p.y,
                z: p.z,
                yaw: p.yaw,
            })
            .collect();
        entities.sort_by_key(|e| e.id);
        ServerMsg::WorldSnapshot {
            server_tick: self.tick,
            entities,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_entity(world: &World, id: u32) -> EntityState {
        match world.snapshot() {
            ServerMsg::WorldSnapshot { entities, .. } => entities
                .into_iter()
                .find(|e| e.id == id)
                .expect("entity should exist"),
            other => panic!("expected WorldSnapshot, got {other:?}"),
        }
    }

    #[test]
    fn spawn_places_players_on_ring_without_stacking() {
        let mut world = World::new(7.0, 40.0);
        let p1 = world.add_player();
        let p2 = world.add_player();
        let e1 = find_entity(&world, p1);
        let e2 = find_entity(&world, p2);
        let dist = ((e1.x - e2.x).powi(2) + (e1.z - e2.z).powi(2)).sqrt();
        assert!(dist > 1.0, "expected players separated, dist={dist}");
    }

    #[test]
    fn diagonal_movement_is_normalized() {
        let mut world = World::new(10.0, 40.0);
        let p1 = world.add_player();
        let start = find_entity(&world, p1);

        world.apply_input(p1, 1, 1, 0);
        world.step(1.0);
        let after = find_entity(&world, p1);

        let dist = ((after.x - start.x).powi(2) + (after.z - start.z).powi(2)).sqrt();
        assert!((dist - 10.0).abs() < 1e-4, "expected distance 10.0, got {dist}");
        let expected_yaw = (1.0_f32).atan2(1.0);
        assert!((after.yaw - expected_yaw).abs() < 1e-4);
    }

    #[test]
    fn input_values_are_clamped_and_sprint_scales_speed() {
        let mut world = World::new(10.0, 40.0);
        let p1 = world.add_player();
        let start = find_entity(&world, p1);

        world.apply_input(p1, 5, 0, FLAG_SPRINT);
        world.step(1.0);
        let after = find_entity(&world, p1);

        let dx = after.x - start.x;
        assert!((dx - 15.0).abs() < 1e-4, "expected sprint dx 15.0, got {dx}");
    }

    #[test]
    fn movement_clamps_to_world_bounds() {
        let mut world = World::new(100.0, 10.0);
        let p1 = world.add_player();

        world.apply_input(p1, 1, -1, 0);
        world.step(1.0);
        let after = find_entity(&world, p1);

        assert!((after.x - 10.0).abs() < 1e-4);
        assert!((after.z - (-10.0)).abs() < 1e-4);
    }

    #[test]
    fn remove_player_removes_from_snapshot() {
        let mut world = World::new(7.0, 40.0);
        let p1 = world.add_player();
        assert!(world.remove_player(p1));
        assert!(!world.remove_player(p1));
        match world.snapshot() {
            ServerMsg::WorldSnapshot { entities, .. } => assert!(entities.is_empty()),
            other => panic!("expected WorldSnapshot, got {other:?}"),
        }
    }
}
