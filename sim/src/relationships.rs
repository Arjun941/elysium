use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationshipType {
    Kin,
    Mate,
    Friend,
    Enemy,
    Acquaintance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub target_id: u64,
    pub rel_type: RelationshipType,
    pub trust: f32,    // -1.0 to 1.0
    pub respect: f32,  // -1.0 to 1.0
    pub love: f32,     // -1.0 to 1.0
    pub fear: f32,     // 0.0 to 1.0
}

impl Default for Relationship {
    fn default() -> Self {
        Relationship {
            target_id: 0,
            rel_type: RelationshipType::Acquaintance,
            trust: 0.0,
            respect: 0.0,
            love: 0.0,
            fear: 0.0,
        }
    }
}

/// Component holding all relationships an agent has
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationships {
    pub map: HashMap<u64, Relationship>,
}

impl Default for Relationships {
    fn default() -> Self {
        Relationships {
            map: HashMap::new(),
        }
    }
}

impl Relationships {
    pub fn get_or_create(&mut self, target_id: u64) -> &mut Relationship {
        self.map.entry(target_id).or_insert_with(|| Relationship {
            target_id,
            rel_type: RelationshipType::Acquaintance,
            trust: 0.0,
            respect: 0.0,
            love: 0.0,
            fear: 0.0,
        })
    }
}
