use serde::{Serialize, Deserialize};
use crate::world::{World, Biome};
use crate::agents::Identity;
use crate::needs::Needs;
use crate::movement::Position;
use crate::utility_ai::CurrentAction;

/// Flat tile data for renderer: [r, g, b, biome_id, rainfall, temperature, is_river] per tile
pub fn export_tile_data(world: &World) -> Vec<u8> {
    let mut out = Vec::with_capacity(world.tiles.len() * 7);
    for tile in &world.tiles {
        let (r, g, b) = biome_color(&tile.biome, tile.elevation, tile.vegetation_density);
        out.push(r);
        out.push(g);
        out.push(b);
        out.push(tile.biome as u8);
        
        let rain = (tile.rainfall * 255.0).clamp(0.0, 255.0) as u8;
        let temp = (((tile.temperature + 10.0) / 40.0) * 255.0).clamp(0.0, 255.0) as u8;
        out.push(rain);
        out.push(temp);
        out.push(if tile.is_river { 1 } else { 0 });
    }
    out
}

fn biome_color(biome: &Biome, elevation: f32, veg: f32) -> (u8, u8, u8) {
    match biome {
        Biome::Ocean => {
            let depth = (1.0 - elevation / 0.1).clamp(0.0, 1.0);
            let b = (180.0 + depth * 60.0) as u8;
            (20, 60, b)
        }
        Biome::Coast => (194, 178, 128),
        Biome::Plains => {
            let g = (120.0 + veg * 80.0) as u8;
            (100, g, 60)
        }
        Biome::Forest => {
            let g = (80.0 + veg * 60.0) as u8;
            (34, g, 34)
        }
        Biome::Jungle => (20, 100, 30),
        Biome::Wetlands => (80, 110, 70),
        Biome::Desert => (210, 180, 90),
        Biome::Mountains => {
            let v = (100.0 + elevation * 120.0) as u8;
            (v, v, v)
        }
        Biome::Tundra => (180, 200, 210),
        Biome::River => (60, 120, 200),
    }
}

/// Flat agent position data: [x, y, r, g, b] as f32
pub fn export_agent_positions(ecs: &hecs::World) -> Vec<f32> {
    let mut out = Vec::new();
    for (_, (pos, needs, _action)) in
        ecs.query::<(&Position, &Needs, &CurrentAction)>().iter()
    {
        let (r, g, b) = needs.urgency_color();
        out.push(pos.x);
        out.push(pos.y);
        out.push(r as f32 / 255.0);
        out.push(g as f32 / 255.0);
        out.push(b as f32 / 255.0);
    }
    out
}

fn action_to_id(action: &crate::utility_ai::Action) -> u8 {
    use crate::utility_ai::Action::*;
    match action {
        Idle => 0,
        SeekFood => 1,
        SeekWater => 2,
        Sleep => 3,
        Explore => 4,
        Socialize => 5,
        Work => 6,
        SeekShelter => 7,
        CourtMate => 8,
        Reproduce => 9,
        Trade => 10,
    }
}

/// Detailed agent info for inspector panel
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInfo {
    pub name: String,
    pub age: f32,
    pub sex: String,
    pub occupation: String,
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub sleep: f32,
    pub energy: f32,
    pub happiness: f32,
    pub social: f32,
    pub safety: f32,
    pub shelter: f32,
    pub curiosity: f32,
    pub x: f32,
    pub y: f32,
    pub current_action: String,
    pub action_reason: String,
    pub relationships: Vec<crate::relationships::Relationship>,
    pub recent_memories: Vec<crate::memory::MemoryEntry>,
    pub culture_id: String,
    pub known_technologies: Vec<String>,
}

/// Settlement info for UI overlay
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementInfo {
    pub x: f32,
    pub y: f32,
    pub name: String,
    pub population: u32,
    pub settlement_type: String,
    pub wealth: f32,
    pub market_prices: std::collections::HashMap<crate::economy::ResourceType, f32>,
    pub leader_name: Option<String>,
    pub influence: f32,
}
