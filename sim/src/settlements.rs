use crate::world::{World, Settlement, SettlementType};
use crate::movement::Position;

static SETTLEMENT_NAMES: &[&str] = &[
    "Ashford", "Brookhaven", "Caldwell", "Dawnrock", "Ember Creek",
    "Frostmere", "Goldvale", "Harrow", "Ironhold", "Jasper Falls",
    "Kel'mara", "Linden", "Moorgate", "Northwick", "Overton",
    "Pale Crest", "Quarrystone", "Ravenshore", "Silverfen", "Thornwall",
    "Underholm", "Veldthorn", "Westgate", "Xandor", "Yew Hollow", "Zephyrhaven",
];

static NAME_IDX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn next_settlement_name() -> String {
    let idx = NAME_IDX.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    SETTLEMENT_NAMES[idx % SETTLEMENT_NAMES.len()].to_string()
}

pub fn update_settlements(ecs: &mut hecs::World, world: &mut World, tick: u64) {
    // Count agents per region
    let mut region_counts: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    
    for (_, pos) in ecs.query::<&Position>().iter() {
        let rx = (pos.x as u32) / 10;
        let ry = (pos.y as u32) / 10;
        *region_counts.entry((rx, ry)).or_insert(0) += 1;
    }

    // Form new camps where many agents gather
    for ((rx, ry), count) in &region_counts {
        if *count >= 5 {
            let cx = (*rx * 10 + 5) as f32;
            let cy = (*ry * 10 + 5) as f32;

            // Check if settlement already exists nearby
            let already_exists = world.settlements.iter().any(|s| {
                let dx = s.x - cx;
                let dy = s.y - cy;
                (dx * dx + dy * dy).sqrt() < 15.0
            });

            if !already_exists {
                // Check tile suitability
                if let Some(tile) = world.tile_at(cx, cy) {
                    if tile.is_passable() && tile.fertility > 0.3 {
                        world.settlements.push(Settlement {
                            x: cx,
                            y: cy,
                            name: next_settlement_name(),
                            population: *count,
                            settlement_type: SettlementType::Camp,
                            food_supply: 0.5,
                            wealth: 0.0,
                            founded_tick: tick,
                            market: crate::economy::Market::default(),
                            leader_id: None,
                            leader_name: None,
                            influence: 10.0,
                        });
                    }
                }
            }
        }
    }

    // Update existing settlement populations + upgrade types
    for settlement in world.settlements.iter_mut() {
        let rx = (settlement.x as u32) / 10;
        let ry = (settlement.y as u32) / 10;
        let pop = region_counts.get(&(rx, ry)).copied().unwrap_or(0);
        settlement.population = pop;

        settlement.settlement_type = match pop {
            0..=4 => SettlementType::Camp,
            5..=19 => SettlementType::Village,
            20..=49 => SettlementType::Town,
            _ => SettlementType::City,
        };

        // Agent market interactions
        // Find agents near this settlement who are trading
        let mut orders = Vec::new();
        for (entity, (id, pos, action, inv)) in ecs.query::<(&crate::agents::Identity, &Position, &crate::utility_ai::CurrentAction, &crate::agents::Inventory)>().iter() {
            if action.action == crate::utility_ai::Action::Trade {
                let dist = ((pos.x - settlement.x).powi(2) + (pos.y - settlement.y).powi(2)).sqrt();
                if dist < 5.0 {
                    // Place orders based on inventory
                    if inv.wood > 2.0 {
                        orders.push((crate::economy::ResourceType::Wood, id.id, inv.wood - 1.0, 2.0, false));
                    }
                    if inv.stone > 2.0 {
                        orders.push((crate::economy::ResourceType::Stone, id.id, inv.stone - 1.0, 3.0, false));
                    }
                    if inv.food < 1.0 && inv.coin > 1.0 {
                        orders.push((crate::economy::ResourceType::Food, id.id, 2.0, 1.5, true));
                    }
                }
            }
        }
        
        for (res, agent_id, qty, price, is_buy) in orders {
            let order = crate::economy::Order { agent_id, resource: res.clone(), quantity: qty, price };
            if is_buy {
                settlement.market.buy_orders.entry(res).or_default().push(order);
            } else {
                settlement.market.sell_orders.entry(res).or_default().push(order);
            }
        }

        // Resolve trades every 10 ticks to avoid doing it constantly
        if tick % 10 == 0 {
            settlement.market.resolve_trades(ecs);
        }
    }

    // Remove abandoned settlements
    world.settlements.retain(|s| s.population > 0);
}
