mod world;
mod worldgen;
mod agents;
mod needs;
mod utility_ai;
mod movement;
mod resources;
mod climate;
mod settlements;
mod history;
mod relationships;
mod memory;
mod economy;
mod render;
pub mod culture;
pub mod knowledge;
pub mod politics;

use wasm_bindgen::prelude::*;

pub use world::*;
pub use agents::*;
pub use render::*;
pub use relationships::*;
pub use memory::*;
pub use economy::*;
pub use culture::*;
pub use knowledge::*;
pub use politics::*;

/// Root simulation state, exposed to JS
#[wasm_bindgen]
pub struct Simulation {
    world: world::World,
    ecs: hecs::World,
    tick: u64,
    spatial: movement::SpatialHash,
    history: history::HistoryLog,
    rng: rand::rngs::SmallRng,
}

#[wasm_bindgen]
impl Simulation {
    /// Create and initialize a new simulation
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, width: u32, height: u32) -> Simulation {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed as u64);
        let mut world = worldgen::generate_world(width, height, seed, &mut rng);
        let mut ecs = hecs::World::new();
        let spatial = movement::SpatialHash::new(4.0);
        let history = history::HistoryLog::new();
        
        agents::spawn_initial_agents(&mut ecs, &mut world, 400, &mut rng);
        
        Simulation { world, ecs, tick: 0, spatial, history, rng }
    }

    /// Advance simulation by one tick
    pub fn tick(&mut self) {
        self.tick += 1;
        
        // System execution order (per research)
        if self.tick % 10 == 0 {
            climate::climate_tick(&mut self.world, self.tick);
        }
        resources::resource_tick(&mut self.world, self.tick);
        needs::decay_needs(&mut self.ecs, &self.world);
        utility_ai::run_decisions(&mut self.ecs, &self.world, &self.spatial, &mut self.rng);
        knowledge::process_knowledge_exchange(&mut self.ecs, &self.spatial, &mut self.rng);
        movement::run_movement(&mut self.ecs, &mut self.world, &mut self.spatial);
        agents::process_social_interactions(&mut self.ecs, &self.spatial, &mut self.rng, &mut self.history, self.tick);
        agents::process_pregnancies(&mut self.ecs, &mut self.rng, &mut self.history, self.tick);
        agents::age_agents(&mut self.ecs, self.tick, &mut self.history);
        settlements::update_settlements(&mut self.ecs, &mut self.world, self.tick);
        politics::update_politics(&mut self.ecs, &mut self.world);
        
        if self.tick % 5 == 0 {
            self.spatial.rebuild(&self.ecs);
        }
        
        if self.tick % 50 == 0 {
            self.history.detect_events(&self.ecs, &self.world, self.tick);
        }
    }

    /// Get current tick
    pub fn get_tick(&self) -> u64 { self.tick }

    /// Get world width
    pub fn get_width(&self) -> u32 { self.world.width }

    /// Get world height
    pub fn get_height(&self) -> u32 { self.world.height }

    /// Export tile data as flat RGBA array for rendering
    /// Returns [r, g, b, biome_id, ...] per tile
    pub fn get_tile_data(&self) -> Vec<u8> {
        render::export_tile_data(&self.world)
    }

    /// Export agent positions as flat f32 array: [x, y, need_urgency, action_id, ...]
    pub fn get_agent_positions(&self) -> Vec<f32> {
        render::export_agent_positions(&self.ecs)
    }

    /// Get agent count
    pub fn get_agent_count(&self) -> u32 {
        self.ecs.query::<&agents::Identity>().iter().count() as u32
    }

    /// Get detailed agent info by index (for inspector panel)
    pub fn get_agent_info(&self, index: u32) -> JsValue {
        let mut query = self.ecs
            .query::<(&crate::agents::Identity, &crate::agents::PhysicalState, &crate::needs::Needs, 
                       &crate::agents::Personality, &crate::movement::Position, &crate::utility_ai::CurrentAction,
                       &crate::relationships::Relationships, &crate::memory::Memory,
                       &crate::culture::Culture, &crate::knowledge::Knowledge)>();
        let agents_vec: Vec<_> = query.iter().collect();
        
        if let Some((_, (id, phys, needs, _pers, pos, action, rels, mem, culture, knowledge))) = agents_vec.get(index as usize) {
            let rel_list: Vec<_> = rels.map.values().cloned().collect();
            let mem_list: Vec<_> = mem.entries.clone();
            let tech_list: Vec<_> = knowledge.technologies.iter().map(|t| format!("{:?}", t)).collect();

            let info = render::AgentInfo {
                name: id.name.clone(),
                age: id.age,
                sex: id.sex.clone(),
                occupation: id.occupation.clone(),
                health: phys.health,
                hunger: needs.hunger,
                thirst: needs.thirst,
                sleep: needs.sleep,
                energy: needs.energy,
                happiness: needs.happiness,
                social: needs.social,
                safety: needs.safety,
                shelter: needs.shelter,
                curiosity: needs.curiosity,
                x: pos.x,
                y: pos.y,
                current_action: format!("{:?}", action.action),
                action_reason: action.reason.clone(),
                relationships: rel_list,
                recent_memories: mem_list,
                culture_id: culture.culture_id.clone(),
                known_technologies: tech_list,
            };
            serde_wasm_bindgen::to_value(&info).unwrap_or(JsValue::NULL)
        } else {
            JsValue::NULL
        }
    }

    /// Get tile info at coords
    pub fn get_tile_info(&self, x: u32, y: u32) -> JsValue {
        if let Some(tile) = self.world.get_tile(x, y) {
            serde_wasm_bindgen::to_value(tile).unwrap_or(JsValue::NULL)
        } else {
            JsValue::NULL
        }
    }

    /// Get settlement list
    pub fn get_settlements(&self) -> JsValue {
        let settlements: Vec<_> = self.world.settlements.iter().map(|s| render::SettlementInfo {
            x: s.x,
            y: s.y,
            name: s.name.clone(),
            population: s.population,
            settlement_type: format!("{:?}", s.settlement_type),
            wealth: s.wealth,
            market_prices: s.market.historical_prices.clone(),
            leader_name: s.leader_name.clone(),
            influence: s.influence,
        }).collect();
        let serializer = serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true);
        serde::Serialize::serialize(&settlements, &serializer).unwrap_or(JsValue::NULL)
    }

    /// Get recent history events
    pub fn get_recent_events(&self, count: u32) -> JsValue {
        let events: Vec<_> = self.history.events.iter().rev().take(count as usize).collect();
        serde_wasm_bindgen::to_value(&events).unwrap_or(JsValue::NULL)
    }

    /// Get climate data for overlay
    pub fn get_climate_data(&self) -> JsValue {
        let data: Vec<_> = self.world.tiles.iter().map(|t| [
            t.temperature, t.rainfall, t.humidity
        ]).collect();
        serde_wasm_bindgen::to_value(&data).unwrap_or(JsValue::NULL)
    }

    // --- God Powers ---

    /// God Power: Smite
    pub fn god_smite(&mut self, x: f32, y: f32) -> bool {
        let mut target = None;
        let mut min_dist = 5.0; // Click radius
        
        for (entity, pos) in self.ecs.query::<&crate::movement::Position>().iter() {
            let dist = ((pos.x - x).powi(2) + (pos.y - y).powi(2)).sqrt();
            if dist < min_dist {
                min_dist = dist;
                target = Some(entity);
            }
        }
        
        if let Some(entity) = target {
            if let Ok(mut phys) = self.ecs.query_one_mut::<&mut crate::agents::PhysicalState>(entity) {
                phys.is_dead = true;
                phys.health = 0.0;
            }
            if let Ok(id) = self.ecs.query_one_mut::<&crate::agents::Identity>(entity) {
                self.history.log(self.tick, format!("{} was struck down by divine wrath!", id.name), crate::history::EventType::Custom);
            }
            return true;
        }
        false
    }
    
    /// God Power: Bless
    pub fn god_bless(&mut self, x: f32, y: f32) -> bool {
        let mut target = None;
        let mut min_dist = 5.0;
        
        for (entity, pos) in self.ecs.query::<&crate::movement::Position>().iter() {
            let dist = ((pos.x - x).powi(2) + (pos.y - y).powi(2)).sqrt();
            if dist < min_dist {
                min_dist = dist;
                target = Some(entity);
            }
        }
        
        if let Some(entity) = target {
            if let Ok(mut phys) = self.ecs.query_one_mut::<&mut crate::agents::PhysicalState>(entity) {
                phys.health = 1.0;
                phys.energy = 1.0;
            }
            if let Ok(mut needs) = self.ecs.query_one_mut::<&mut crate::needs::Needs>(entity) {
                needs.hunger = 0.0;
                needs.thirst = 0.0;
                needs.sleep = 0.0;
                needs.happiness = 1.0;
            }
            if let Ok(mut inv) = self.ecs.query_one_mut::<&mut crate::agents::Inventory>(entity) {
                inv.food += 10.0;
                inv.coin += 100.0;
            }
            if let Ok(id) = self.ecs.query_one_mut::<&crate::agents::Identity>(entity) {
                self.history.log(self.tick, format!("{} received a divine blessing!", id.name), crate::history::EventType::Custom);
            }
            return true;
        }
        false
    }
    
    /// God Power: Spawn Resource
    pub fn god_spawn_resource(&mut self, x: f32, y: f32, res_type: &str) {
        let radius = 3;
        let cx = x as i32;
        let cy = y as i32;
        
        let mut affected = 0;
        let w = self.world.width;
        let h = self.world.height;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let tx = cx + dx;
                let ty = cy + dy;
                if tx >= 0 && tx < w as i32 && ty >= 0 && ty < h as i32 {
                    let idx = (ty as u32 * w + tx as u32) as usize;
                    let tile = &mut self.world.tiles[idx];
                    match res_type {
                        "Gold" => tile.gold += 5.0,
                        "Iron" => tile.iron += 5.0,
                        "Forest" => {
                            tile.wood += 5.0;
                            tile.biome = crate::world::Biome::Forest;
                            tile.vegetation_density = 1.0;
                        },
                        _ => {}
                    }
                    affected += 1;
                }
            }
        }
        if affected > 0 {
            self.history.log(self.tick, format!("Divine {} manifested upon the world.", res_type), crate::history::EventType::Custom);
        }
    }
    
    /// God Power: Disaster
    pub fn god_disaster(&mut self, x: f32, y: f32, disaster_type: &str) {
        let radius = match disaster_type { "Meteor" => 10, "Drought" => 20, _ => 5 };
        let cx = x as i32;
        let cy = y as i32;
        
        let w = self.world.width;
        let h = self.world.height;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let tx = cx + dx;
                let ty = cy + dy;
                if tx >= 0 && tx < w as i32 && ty >= 0 && ty < h as i32 {
                    let idx = (ty as u32 * w + tx as u32) as usize;
                    let tile = &mut self.world.tiles[idx];
                    match disaster_type {
                        "Meteor" => {
                            tile.elevation = 0.05; // Crater
                            tile.vegetation_density = 0.0;
                            tile.wood = 0.0;
                            tile.biome = crate::world::Biome::Desert;
                        },
                        "Drought" => {
                            tile.temperature = 40.0;
                            tile.rainfall = 0.0;
                            tile.fresh_water = 0.0;
                            tile.biome = crate::world::Biome::Desert;
                        },
                        _ => {}
                    }
                }
            }
        }
        
        // Damage agents in radius
        for (entity, pos) in self.ecs.query::<&crate::movement::Position>().iter() {
            let dist = ((pos.x - x).powi(2) + (pos.y - y).powi(2)).sqrt();
            if dist < radius as f32 {
                if let Ok(mut phys) = self.ecs.query_one_mut::<&mut crate::agents::PhysicalState>(entity) {
                    phys.health -= 0.8;
                    if phys.health <= 0.0 {
                        phys.is_dead = true;
                    }
                }
            }
        }
        
        self.history.log(self.tick, format!("A catastrophic {} struck the world!", disaster_type), crate::history::EventType::Custom);
    }
}
