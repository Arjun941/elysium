use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Biome {
    Ocean = 0,
    Coast = 1,
    Plains = 2,
    Forest = 3,
    Jungle = 4,
    Wetlands = 5,
    Desert = 6,
    Mountains = 7,
    Tundra = 8,
    River = 9,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tile {
    pub elevation: f32,
    pub temperature: f32,
    pub rainfall: f32,
    pub humidity: f32,
    pub soil_quality: f32,
    pub vegetation_density: f32,
    pub water_availability: f32,
    pub fertility: f32,
    pub biome: Biome,
    // Resources
    pub wood: f32,
    pub stone: f32,
    pub clay: f32,
    pub iron: f32,
    pub copper: f32,
    pub gold: f32,
    pub coal: f32,
    pub fish: f32,
    pub wildlife: f32,
    pub fresh_water: f32,
    // State
    pub is_river: bool,
    pub pollution: f32,
    pub agent_count: u32,
}

impl Default for Tile {
    fn default() -> Self {
        Tile {
            elevation: 0.0, temperature: 20.0, rainfall: 0.5,
            humidity: 0.5, soil_quality: 0.5, vegetation_density: 0.5,
            water_availability: 0.5, fertility: 0.5,
            biome: Biome::Plains,
            wood: 0.0, stone: 0.0, clay: 0.0, iron: 0.0,
            copper: 0.0, gold: 0.0, coal: 0.0, fish: 0.0,
            wildlife: 0.0, fresh_water: 0.0,
            is_river: false, pollution: 0.0, agent_count: 0,
        }
    }
}

impl Tile {
    pub fn is_passable(&self) -> bool {
        self.biome != Biome::Ocean && self.elevation > 0.05
    }
    
    pub fn movement_cost(&self) -> f32 {
        match self.biome {
            Biome::Plains => 1.0,
            Biome::Forest => 1.5,
            Biome::Jungle => 2.0,
            Biome::Wetlands => 2.0,
            Biome::Desert => 1.3,
            Biome::Mountains => 3.0,
            Biome::Tundra => 1.8,
            Biome::Coast => 1.2,
            Biome::River => 1.4,
            Biome::Ocean => 999.0,
        }
    }

    pub fn food_availability(&self) -> f32 {
        (self.wildlife * 0.4 + self.fish * 0.3 + self.fertility * 0.3).clamp(0.0, 1.0)
    }

    pub fn water_access(&self) -> f32 {
        if self.is_river || self.biome == Biome::River {
            1.0
        } else {
            self.fresh_water
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SettlementType { Camp = 0, Village = 1, Town = 2, City = 3 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    pub x: f32,
    pub y: f32,
    pub name: String,
    pub population: u32,
    pub settlement_type: SettlementType,
    pub food_supply: f32,
    pub wealth: f32,
    pub founded_tick: u64,
    pub market: crate::economy::Market,
    pub leader_id: Option<u64>,
    pub leader_name: Option<String>,
    pub influence: f32,
}

#[derive(Debug)]
pub struct World {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
    pub settlements: Vec<Settlement>,
    pub tick: u64,
}

impl World {
    pub fn new(width: u32, height: u32) -> Self {
        World {
            width, height,
            tiles: vec![Tile::default(); (width * height) as usize],
            settlements: Vec::new(),
            tick: 0,
        }
    }

    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        if x < self.width && y < self.height {
            Some(&self.tiles[(y * self.width + x) as usize])
        } else {
            None
        }
    }

    pub fn get_tile_mut(&mut self, x: u32, y: u32) -> Option<&mut Tile> {
        if x < self.width && y < self.height {
            Some(&mut self.tiles[(y * self.width + x) as usize])
        } else {
            None
        }
    }

    pub fn tile_at(&self, x: f32, y: f32) -> Option<&Tile> {
        if x >= 0.0 && y >= 0.0 {
            self.get_tile(x as u32, y as u32)
        } else {
            None
        }
    }

    pub fn neighbors_4(&self, x: u32, y: u32) -> Vec<(u32, u32)> {
        let mut result = Vec::new();
        if x > 0 { result.push((x-1, y)); }
        if y > 0 { result.push((x, y-1)); }
        if x + 1 < self.width { result.push((x+1, y)); }
        if y + 1 < self.height { result.push((x, y+1)); }
        result
    }

    pub fn neighbors_8(&self, x: u32, y: u32) -> Vec<(u32, u32)> {
        let mut result = Vec::new();
        for dx in [-1i32, 0, 1] {
            for dy in [-1i32, 0, 1] {
                if dx == 0 && dy == 0 { continue; }
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as u32) < self.width && (ny as u32) < self.height {
                    result.push((nx as u32, ny as u32));
                }
            }
        }
        result
    }
}
