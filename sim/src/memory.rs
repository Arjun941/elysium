use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MemoryType {
    MetAgent,
    AttackedBy,
    TradedWith,
    DiscoveredLocation,
    LearnedTech,
    FormedRelationship,
    WitnessedDeath,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub tick: u64,
    pub memory_type: MemoryType,
    pub target_id: Option<u64>,
    pub location_x: Option<f32>,
    pub location_y: Option<f32>,
    pub importance: f32, // 0.0 to 1.0 (determines decay rate)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub entries: Vec<MemoryEntry>,
}

impl Default for Memory {
    fn default() -> Self {
        Memory { entries: Vec::new() }
    }
}

impl Memory {
    pub fn add(&mut self, entry: MemoryEntry) {
        self.entries.push(entry);
        // Sort by importance descending so we can cap size easily later if needed
        self.entries.sort_by(|a, b| b.importance.partial_cmp(&a.importance).unwrap());
        
        // Cap memory to 50 most important events to avoid bloat
        if self.entries.len() > 50 {
            self.entries.truncate(50);
        }
    }
}
