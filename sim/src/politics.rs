use serde::{Serialize, Deserialize};

pub fn update_politics(ecs: &mut hecs::World, world: &mut crate::world::World) {
    // Only update politics every 50 ticks to save performance
    if world.tick % 50 != 0 {
        return;
    }

    for s in &mut world.settlements {
        // Upgrade settlement type based on population
        if s.population > 200 && s.settlement_type == crate::world::SettlementType::Camp {
            s.settlement_type = crate::world::SettlementType::Village;
        } else if s.population > 500 && s.settlement_type == crate::world::SettlementType::Village {
            s.settlement_type = crate::world::SettlementType::Town;
        } else if s.population > 2000 && s.settlement_type == crate::world::SettlementType::Town {
            s.settlement_type = crate::world::SettlementType::City;
        }

        // Calculate influence radius based on type and wealth
        let base_inf = match s.settlement_type {
            crate::world::SettlementType::Camp => 15.0,
            crate::world::SettlementType::Village => 30.0,
            crate::world::SettlementType::Town => 60.0,
            crate::world::SettlementType::City => 120.0,
        };
        s.influence = base_inf + (s.wealth * 0.1).min(base_inf);

        // Find best candidate for leadership
        let mut best_score = 0.0;
        let mut best_candidate = None;
        let mut best_name = None;

        for (entity, (id, pos, inv)) in ecs.query::<(&crate::agents::Identity, &crate::movement::Position, &crate::agents::Inventory)>().iter() {
            let dist = ((pos.x - s.x).powi(2) + (pos.y - s.y).powi(2)).sqrt();
            if dist < s.influence {
                // Charisma/wealth based leadership
                let wealth_score = inv.coin + (inv.wood + inv.stone + inv.food) * 2.0;
                let age_score = if id.age > 20.0 { id.age * 0.5 } else { 0.0 };
                let score = wealth_score + age_score;

                if score > best_score {
                    best_score = score;
                    best_candidate = Some(entity.to_bits().get());
                    best_name = Some(id.name.clone());
                }
            }
        }

        s.leader_id = best_candidate;
        s.leader_name = best_name;
    }
}
