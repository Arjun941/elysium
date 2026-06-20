use serde::{Serialize, Deserialize};
use crate::agents::PhysicalState;
use crate::world::World;
use crate::movement::Position;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Needs {
    // Basic
    pub hunger: f32,       // 0=full, 1=starving
    pub thirst: f32,       // 0=hydrated, 1=dehydrated
    pub sleep: f32,        // 0=rested, 1=exhausted
    pub energy: f32,       // 0=depleted, 1=full
    pub warmth: f32,       // 0=cold, 1=warm
    // Safety
    pub safety: f32,       // 0=safe, 1=in danger
    pub shelter: f32,      // 0=sheltered, 1=exposed
    // Social
    pub social: f32,       // 0=connected, 1=lonely
    pub happiness: f32,    // 0=happy, 1=miserable
    // Personal
    pub curiosity: f32,    // 0=satisfied, 1=bored
}

impl Default for Needs {
    fn default() -> Self {
        Needs {
            hunger: 0.2,
            thirst: 0.2,
            sleep: 0.1,
            energy: 0.1,
            warmth: 0.2,
            safety: 0.1,
            shelter: 0.3,
            social: 0.4,
            happiness: 0.2,
            curiosity: 0.5,
        }
    }
}

impl Needs {
    /// Compute overall urgency (0=fine, 1=crisis)
    pub fn urgency(&self) -> f32 {
        let critical = [self.hunger, self.thirst, self.sleep].iter()
            .cloned().fold(0.0f32, f32::max);
        let social = [self.social, self.happiness].iter()
            .cloned().sum::<f32>() / 2.0;
        critical * 0.7 + social * 0.3
    }

    /// Color urgency for rendering: green (fine) -> yellow -> red (crisis)
    pub fn urgency_color(&self) -> (u8, u8, u8) {
        let u = self.urgency();
        if u < 0.3 { (100, 220, 100) }
        else if u < 0.6 { (220, 220, 60) }
        else if u < 0.8 { (220, 140, 40) }
        else { (220, 60, 60) }
    }
}

/// Per-tick need decay rates
pub fn decay_needs(ecs: &mut hecs::World, world: &World) {
    let hunger_rate = 0.0001;
    let thirst_rate = 0.00015;
    let sleep_rate = 0.00005;
    let social_rate = 0.00003;
    let curiosity_rate = 0.00002;

    for (_, (needs, pos, phys)) in ecs.query_mut::<(&mut Needs, &Position, &mut PhysicalState)>() {
        needs.hunger = (needs.hunger + hunger_rate).clamp(0.0, 1.0);
        needs.thirst = (needs.thirst + thirst_rate).clamp(0.0, 1.0);
        needs.sleep = (needs.sleep + sleep_rate).clamp(0.0, 1.0);
        needs.social = (needs.social + social_rate).clamp(0.0, 1.0);
        needs.curiosity = (needs.curiosity + curiosity_rate).clamp(0.0, 1.0);

        // Environment effects
        if let Some(tile) = world.tile_at(pos.x, pos.y) {
            // Temperature effect on warmth
            let ambient_temp = tile.temperature;
            if ambient_temp < 5.0 {
                needs.warmth = (needs.warmth + 0.0002).clamp(0.0, 1.0);
            } else if ambient_temp > 25.0 {
                needs.warmth = (needs.warmth - 0.0001).clamp(0.0, 1.0);
            } else {
                needs.warmth = (needs.warmth - 0.0001).clamp(0.0, 1.0);
            }

            // Water proximity helps thirst passively
            if tile.water_access() > 0.5 {
                // don't auto-drink, but make water need grow slower
                needs.thirst = (needs.thirst + thirst_rate * 0.3).clamp(0.0, 1.0);
            }
        }

        // Health deterioration if critical needs not met
        if needs.hunger > 0.85 {
            phys.health = (phys.health - 0.0005).clamp(0.0, 1.0);
        } else if needs.thirst > 0.9 {
            phys.health = (phys.health - 0.001).clamp(0.0, 1.0);
        } else if needs.hunger < 0.3 && needs.thirst < 0.3 && needs.sleep < 0.3 {
            phys.health = (phys.health + 0.0005).clamp(0.0, 1.0);
        }

        if phys.health < 0.05 {
            phys.is_dead = true;
        }
    }
}
