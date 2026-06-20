use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use crate::world::World;
use crate::utility_ai::{CurrentAction, Action};
use crate::needs::Needs;
use crate::agents::Inventory;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

#[derive(Debug)]
pub struct SpatialHash {
    pub cell_size: f32,
    pub cells: HashMap<(i32, i32), Vec<hecs::Entity>>,
}

impl SpatialHash {
    pub fn new(cell_size: f32) -> Self {
        SpatialHash { cell_size, cells: HashMap::new() }
    }

    fn cell_for(&self, x: f32, y: f32) -> (i32, i32) {
        ((x / self.cell_size) as i32, (y / self.cell_size) as i32)
    }

    pub fn insert(&mut self, entity: hecs::Entity, x: f32, y: f32) {
        self.cells.entry(self.cell_for(x, y)).or_default().push(entity);
    }

    pub fn query_radius(&self, x: f32, y: f32, radius: f32) -> Vec<hecs::Entity> {
        let r_cells = (radius / self.cell_size).ceil() as i32;
        let (cx, cy) = self.cell_for(x, y);
        let mut result = Vec::new();
        for dx in -r_cells..=r_cells {
            for dy in -r_cells..=r_cells {
                if let Some(es) = self.cells.get(&(cx + dx, cy + dy)) {
                    result.extend_from_slice(es);
                }
            }
        }
        result
    }

    pub fn rebuild(&mut self, ecs: &hecs::World) {
        self.cells.clear();
        for (entity, pos) in ecs.query::<&Position>().iter() {
            self.insert(entity, pos.x, pos.y);
        }
    }
}

const AGENT_SPEED: f32 = 0.08; // tiles per tick

pub fn run_movement(ecs: &mut hecs::World, world: &mut World, spatial: &mut SpatialHash) {
    let mut effects: Vec<(hecs::Entity, f32, f32)> = Vec::new();

    for (entity, (pos, action, needs)) in
        ecs.query::<(&Position, &CurrentAction, &Needs)>().iter()
    {
        if action.action == Action::Sleep {
            // Don't move while sleeping
            continue;
        }

        let dx = action.target_x - pos.x;
        let dy = action.target_y - pos.y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist < 0.5 {
            continue; // Already at target
        }

        // Speed modulated by energy
        let energy_factor = 1.0 - needs.sleep * 0.3;
        let speed = AGENT_SPEED * energy_factor;

        let nx = pos.x + (dx / dist) * speed;
        let ny = pos.y + (dy / dist) * speed;

        // Terrain movement cost check
        let cost = world.tile_at(nx, ny)
            .map(|t| t.movement_cost())
            .unwrap_or(999.0);

        if cost < 5.0 {
            effects.push((entity, nx, ny));
        } else {
            // Blocked — try slight detour
            let angle_offset: f32 = 0.5;
            let alt_nx = pos.x + ((dx / dist) * angle_offset.cos() - (dy / dist) * angle_offset.sin()) * speed;
            let alt_ny = pos.y + ((dx / dist) * angle_offset.sin() + (dy / dist) * angle_offset.cos()) * speed;
            let alt_cost = world.tile_at(alt_nx, alt_ny)
                .map(|t| t.movement_cost())
                .unwrap_or(999.0);
            if alt_cost < 5.0 {
                effects.push((entity, alt_nx, alt_ny));
            }
        }
    }

    for (entity, nx, ny) in effects {
        if let Ok(mut pos) = ecs.get::<&mut Position>(entity) {
            // Update agent count on tiles
            let old_tx = pos.x as u32;
            let old_ty = pos.y as u32;
            let new_tx = nx as u32;
            let new_ty = ny as u32;
            
            if let Some(t) = world.get_tile_mut(old_tx, old_ty) {
                t.agent_count = t.agent_count.saturating_sub(1);
            }
            if let Some(t) = world.get_tile_mut(new_tx, new_ty) {
                t.agent_count += 1;
            }

            pos.x = nx;
            pos.y = ny;
        }
    }

    // Apply action effects when agent arrives
    crate::utility_ai::apply_action_effects(ecs, world);
}
