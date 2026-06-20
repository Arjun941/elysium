use serde::{Serialize, Deserialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Technology {
    Fire,
    Tools,
    Agriculture,
    Pottery,
    Weaving,
    Writing,
    Mathematics,
    Astronomy,
    Metallurgy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Knowledge {
    pub technologies: HashSet<Technology>,
    pub known_settlements: HashSet<String>,
}

impl Default for Knowledge {
    fn default() -> Self {
        let mut tech = HashSet::new();
        tech.insert(Technology::Tools);
        tech.insert(Technology::Fire);
        Knowledge {
            technologies: tech,
            known_settlements: HashSet::new(),
        }
    }
}

impl Knowledge {
    pub fn learn(&mut self, tech: Technology) -> bool {
        self.technologies.insert(tech)
    }

    pub fn discover_settlement(&mut self, name: &str) -> bool {
        self.known_settlements.insert(name.to_string())
    }
}

pub fn process_knowledge_exchange(
    ecs: &mut hecs::World,
    spatial: &crate::movement::SpatialHash,
    rng: &mut impl rand::Rng,
) {
    use crate::utility_ai::{CurrentAction, Action};
    use crate::movement::Position;
    use crate::culture::Culture;
    
    // Find all agents currently socializing
    let mut interactions = Vec::new();
    
    for (entity, (pos, action)) in ecs.query::<(&Position, &CurrentAction)>().iter() {
        if action.action == Action::Socialize && action.progress < 1.0 {
            // Find nearby agents
            let neighbors = spatial.query_radius(pos.x, pos.y, 2.0);
            for n in neighbors {
                if n != entity {
                    interactions.push((entity, n));
                    break; // Only interact with one person at a time
                }
            }
        }
    }

    // Process interactions (Knowledge exchange & Cultural drift)
    for (a, b) in interactions {
        // Exchange knowledge
        let mut a_techs = Vec::new();
        let mut b_techs = Vec::new();
        
        if let (Ok(k_a), Ok(k_b)) = (ecs.get::<&Knowledge>(a), ecs.get::<&Knowledge>(b)) {
            let a_unique: Vec<_> = k_a.technologies.difference(&k_b.technologies).cloned().collect();
            let b_unique: Vec<_> = k_b.technologies.difference(&k_a.technologies).cloned().collect();
            
            if !a_unique.is_empty() && rng.gen_bool(0.3) {
                b_techs.push(a_unique[rng.gen_range(0..a_unique.len())]);
            }
            if !b_unique.is_empty() && rng.gen_bool(0.3) {
                a_techs.push(b_unique[rng.gen_range(0..b_unique.len())]);
            }
        }

        if !b_techs.is_empty() {
            if let Ok(mut k_b) = ecs.query_one_mut::<&mut Knowledge>(b) {
                for t in b_techs { k_b.learn(t); }
            }
        }
        if !a_techs.is_empty() {
            if let Ok(mut k_a) = ecs.query_one_mut::<&mut Knowledge>(a) {
                for t in a_techs { k_a.learn(t); }
            }
        }
        
        // Cultural drift (assimilation)
        let mut b_culture_values = None;
        if let Ok(c_b) = ecs.get::<&Culture>(b) {
            b_culture_values = Some(c_b.values.clone());
        }
        
        if let Some(b_vals) = b_culture_values {
            if let Ok(mut c_a) = ecs.query_one_mut::<&mut Culture>(a) {
                c_a.values.martial += (b_vals.martial - c_a.values.martial) * 0.01;
                c_a.values.spiritual += (b_vals.spiritual - c_a.values.spiritual) * 0.01;
                c_a.values.communal += (b_vals.communal - c_a.values.communal) * 0.01;
                c_a.values.mercantile += (b_vals.mercantile - c_a.values.mercantile) * 0.01;
                c_a.values.exploratory += (b_vals.exploratory - c_a.values.exploratory) * 0.01;
            }
        }
    }
}
