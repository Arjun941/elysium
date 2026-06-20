use rand::Rng;
use serde::{Serialize, Deserialize};
use crate::needs::Needs;
use crate::agents::{Personality, PhysicalState};
use crate::movement::{Position, SpatialHash};
use crate::world::World;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Idle,
    SeekFood,
    SeekWater,
    Sleep,
    Explore,
    Socialize,
    Work,
    SeekShelter,
    CourtMate,
    Reproduce,
    Trade,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentAction {
    pub action: Action,
    pub target_x: f32,
    pub target_y: f32,
    pub reason: String,
    pub progress: f32,
}

impl Default for CurrentAction {
    fn default() -> Self {
        CurrentAction { action: Action::Explore, target_x: 0.0, target_y: 0.0,
                        reason: "Starting out".to_string(), progress: 0.0 }
    }
}

/// Response curves (from GameAIPro utility AI framework)
fn linear(x: f32) -> f32 { x.clamp(0.0, 1.0) }
fn quadratic(x: f32, k: f32) -> f32 { x.powf(k).clamp(0.0, 1.0) }
fn sigmoid(x: f32, k: f32) -> f32 {
    (1.0 / (1.0 + (-k * (x - 0.5)).exp())).clamp(0.0, 1.0)
}

/// Score eating action based on hunger
fn score_seek_food(needs: &Needs, personality: &Personality) -> f32 {
    quadratic(needs.hunger, 2.0) * personality.hunger_weight
}

/// Score drinking action based on thirst
fn score_seek_water(needs: &Needs, personality: &Personality) -> f32 {
    quadratic(needs.thirst, 2.0) * personality.hunger_weight * 1.2
}

/// Score sleeping based on sleep need + energy
fn score_sleep(needs: &Needs, _personality: &Personality) -> f32 {
    let sleep_urgency = quadratic(needs.sleep, 1.5);
    let energy_urgency = linear(1.0 - needs.energy);
    (sleep_urgency * 0.7 + energy_urgency * 0.3).clamp(0.0, 1.0)
}

/// Score socializing based on loneliness
fn score_socialize(needs: &Needs, personality: &Personality) -> f32 {
    sigmoid(needs.social, 6.0) * personality.social_weight
}

/// Score exploring based on curiosity + personality
fn score_explore(needs: &Needs, personality: &Personality) -> f32 {
    linear(needs.curiosity) * personality.curiosity_weight * personality.risk_tolerance
}

/// Score seeking shelter based on exposure + weather
fn score_seek_shelter(needs: &Needs, personality: &Personality) -> f32 {
    quadratic(needs.shelter, 2.0) * personality.safety_weight
}

/// Score working based on inverse-hunger (work when fed)
fn score_work(needs: &Needs, _personality: &Personality) -> f32 {
    let fed = 1.0 - needs.hunger;
    let rested = 1.0 - needs.sleep;
    (fed * 0.5 + rested * 0.3) * 0.4
}

fn score_court_mate(needs: &Needs, id: &crate::agents::Identity, rels: &crate::relationships::Relationships) -> f32 {
    if id.age < 18.0 || id.age > 45.0 { return 0.0; }
    if rels.map.values().any(|r| r.rel_type == crate::relationships::RelationshipType::Mate) { return 0.0; }
    
    let fed = 1.0 - needs.hunger;
    let happy = 1.0 - needs.happiness;
    if fed < 0.5 || happy < 0.5 { return 0.0; } // Only court when well fed and happy
    
    0.6 // Flat score when conditions met, can be out-prioritized by hunger
}

fn score_reproduce(needs: &Needs, id: &crate::agents::Identity, rels: &crate::relationships::Relationships) -> f32 {
    if id.age < 18.0 || id.age > 45.0 { return 0.0; }
    if !rels.map.values().any(|r| r.rel_type == crate::relationships::RelationshipType::Mate) { return 0.0; }
    
    let fed = 1.0 - needs.hunger;
    let happy = 1.0 - needs.happiness;
    if fed < 0.5 || happy < 0.5 { return 0.0; }
    
    0.8 // High priority when mated and fed
}

fn score_trade(needs: &Needs, _personality: &Personality, inv: &crate::agents::Inventory, world: &World) -> f32 {
    if world.settlements.is_empty() { return 0.0; } // Can't trade without settlements
    
    // Trade if we have a lot of resources but low food, or just have surplus
    let surplus = inv.wood > 2.0 || inv.stone > 2.0 || inv.tools > 2;
    let deficit = needs.hunger > 0.5;
    
    if surplus || deficit {
        0.5
    } else {
        0.0
    }
}

pub fn run_decisions(
    ecs: &mut hecs::World,
    world: &World,
    _spatial: &SpatialHash,
    rng: &mut impl Rng,
) {
    // Collect decisions separately to avoid borrow conflicts
    let mut updates: Vec<(hecs::Entity, CurrentAction)> = Vec::new();

    for (entity, (id, needs, personality, pos, current, rels, inv)) in
        ecs.query::<(&crate::agents::Identity, &Needs, &Personality, &Position, &CurrentAction, &crate::relationships::Relationships, &crate::agents::Inventory)>().iter()
    {
        // Only re-evaluate every ~20 ticks or when action completes
        // For now, re-evaluate each time (simpler)
        
        let scores = [
            (Action::SeekFood, score_seek_food(needs, personality)),
            (Action::SeekWater, score_seek_water(needs, personality)),
            (Action::Sleep, score_sleep(needs, personality)),
            (Action::Socialize, score_socialize(needs, personality)),
            (Action::Explore, score_explore(needs, personality)),
            (Action::SeekShelter, score_seek_shelter(needs, personality)),
            (Action::Work, score_work(needs, personality)),
            (Action::CourtMate, score_court_mate(needs, id, rels)),
            (Action::Reproduce, score_reproduce(needs, id, rels)),
            (Action::Trade, score_trade(needs, personality, inv, world)),
        ];

        let best = scores.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
        let (chosen_action, _score) = best;

        // Only switch if significantly different from current
        if chosen_action == &current.action && current.progress < 1.0 {
            continue;
        }

        let (target_x, target_y, reason) = determine_target(
            chosen_action, pos, world, rng
        );

        updates.push((entity, CurrentAction {
            action: chosen_action.clone(),
            target_x,
            target_y,
            reason,
            progress: 0.0,
        }));
    }

    for (entity, action) in updates {
        if let Ok(mut current) = ecs.get::<&mut CurrentAction>(entity) {
            *current = action;
        }
    }
}

fn determine_target(action: &Action, pos: &Position, world: &World, rng: &mut impl Rng) -> (f32, f32, String) {
    match action {
        Action::SeekFood => {
            // Find nearby food tile
            find_resource_tile(pos, world, |t| t.food_availability() > 0.3 && t.is_passable(), rng,
                               "Seeking food".to_string())
        }
        Action::SeekWater => {
            find_resource_tile(pos, world, |t| t.water_access() > 0.3 && t.is_passable(), rng,
                               "Seeking water".to_string())
        }
        Action::Sleep => {
            // Sleep where you stand
            (pos.x, pos.y, "Sleeping".to_string())
        }
        Action::Explore => {
            // Random walk in unexplored direction
            let angle = rng.gen::<f32>() * std::f32::consts::TAU;
            let dist = 10.0 + rng.gen::<f32>() * 20.0;
            let tx = (pos.x + angle.cos() * dist).clamp(1.0, (world.width - 2) as f32);
            let ty = (pos.y + angle.sin() * dist).clamp(1.0, (world.height - 2) as f32);
            (tx, ty, "Exploring".to_string())
        }
        Action::Socialize => {
            // Move slightly toward center of map (where others might be)
            let cx = world.width as f32 / 2.0;
            let cy = world.height as f32 / 2.0;
            let tx = pos.x + (cx - pos.x) * 0.1 + rng.gen::<f32>() * 4.0 - 2.0;
            let ty = pos.y + (cy - pos.y) * 0.1 + rng.gen::<f32>() * 4.0 - 2.0;
            (tx.clamp(1.0, (world.width - 2) as f32),
             ty.clamp(1.0, (world.height - 2) as f32),
             "Socializing".to_string())
        }
        Action::Work => {
            find_resource_tile(pos, world, |t| t.wood > 0.3 || t.stone > 0.3, rng,
                               "Working".to_string())
        }
        Action::SeekShelter => {
            find_resource_tile(pos, world, |t| t.is_passable() && t.elevation > 0.2, rng,
                               "Finding shelter".to_string())
        }
        Action::CourtMate => {
            // Move toward center to find people
            let cx = world.width as f32 / 2.0;
            let cy = world.height as f32 / 2.0;
            let tx = pos.x + (cx - pos.x) * 0.2 + rng.gen::<f32>() * 10.0 - 5.0;
            let ty = pos.y + (cy - pos.y) * 0.2 + rng.gen::<f32>() * 10.0 - 5.0;
            (tx.clamp(1.0, (world.width - 2) as f32),
             ty.clamp(1.0, (world.height - 2) as f32),
             "Courting mate".to_string())
        }
        Action::Reproduce => {
            (pos.x, pos.y, "Reproducing".to_string())
        }
        Action::Trade => {
            // Find nearest settlement
            let mut nearest = None;
            let mut min_dist = f32::MAX;
            for s in &world.settlements {
                let dist = ((s.x - pos.x).powi(2) + (s.y - pos.y).powi(2)).sqrt();
                if dist < min_dist {
                    min_dist = dist;
                    nearest = Some((s.x, s.y));
                }
            }
            if let Some((sx, sy)) = nearest {
                (sx, sy, "Going to market".to_string())
            } else {
                (pos.x, pos.y, "Resting".to_string())
            }
        }
        Action::Idle => (pos.x, pos.y, "Resting".to_string()),
    }
}

fn find_resource_tile(
    pos: &Position,
    world: &World,
    predicate: impl Fn(&crate::world::Tile) -> bool,
    rng: &mut impl Rng,
    reason: String,
) -> (f32, f32, String) {
    let search_radius = 20u32;
    let cx = pos.x as u32;
    let cy = pos.y as u32;
    
    let mut candidates = Vec::new();
    for dy in 0..search_radius * 2 {
        for dx in 0..search_radius * 2 {
            let tx = cx.saturating_add(dx).saturating_sub(search_radius);
            let ty = cy.saturating_add(dy).saturating_sub(search_radius);
            if tx < world.width && ty < world.height {
                if let Some(tile) = world.get_tile(tx, ty) {
                    if predicate(tile) {
                        candidates.push((tx as f32, ty as f32));
                    }
                }
            }
        }
    }

    if candidates.is_empty() {
        // Fallback: random wander
        let angle = rng.gen::<f32>() * std::f32::consts::TAU;
        let dist = 5.0 + rng.gen::<f32>() * 10.0;
        return (
            (pos.x + angle.cos() * dist).clamp(1.0, (world.width - 2) as f32),
            (pos.y + angle.sin() * dist).clamp(1.0, (world.height - 2) as f32),
            format!("{} (wandering)", reason),
        );
    }

    let chosen = candidates[rng.gen_range(0..candidates.len())];
    (chosen.0, chosen.1, reason)
}

/// After arriving at target, apply need satisfaction
pub fn apply_action_effects(ecs: &mut hecs::World, world: &World) {
    let eat_amount = 0.3;
    let drink_amount = 0.4;
    let sleep_restore = 0.2;

    for (_, (action, needs, pos, phys, inv)) in
        ecs.query_mut::<(&mut CurrentAction, &mut Needs, &Position, &mut PhysicalState, &mut crate::agents::Inventory)>()
    {
        let dist = ((action.target_x - pos.x).powi(2) + (action.target_y - pos.y).powi(2)).sqrt();
        
        if dist < 0.6 {
            // Arrived at target — apply effects
            match &action.action {
                Action::SeekFood => {
                    if let Some(tile) = world.tile_at(pos.x, pos.y) {
                        let food_avail = tile.food_availability();
                        needs.hunger = (needs.hunger - eat_amount * food_avail).clamp(0.0, 1.0);
                        needs.energy = (needs.energy - 0.1).clamp(0.0, 1.0);
                        inv.food += food_avail * 0.5; // Gain food for reproduction/trade
                    }
                    action.progress = 1.0;
                }
                Action::SeekWater => {
                    if let Some(tile) = world.tile_at(pos.x, pos.y) {
                        if tile.water_access() > 0.2 {
                            needs.thirst = (needs.thirst - drink_amount).clamp(0.0, 1.0);
                        }
                    }
                    action.progress = 1.0;
                }
                Action::Sleep => {
                    needs.sleep = (needs.sleep - sleep_restore).clamp(0.0, 1.0);
                    needs.energy = (needs.energy + 0.1).clamp(0.0, 1.0);
                    needs.happiness = (needs.happiness - 0.05).clamp(0.0, 1.0);
                    if needs.sleep < 0.05 { action.progress = 1.0; }
                }
                Action::Socialize => {
                    needs.social = (needs.social - 0.2).clamp(0.0, 1.0);
                    needs.happiness = (needs.happiness - 0.1).clamp(0.0, 1.0);
                    action.progress = 1.0;
                }
                Action::Explore => {
                    needs.curiosity = (needs.curiosity - 0.3).clamp(0.0, 1.0);
                    needs.energy = (needs.energy + 0.05).clamp(0.0, 1.0);
                    action.progress = 1.0;
                }
                Action::CourtMate => {
                    action.progress = 1.0; // Handled in a separate mating system or interaction system
                }
                Action::Reproduce => {
                    action.progress = 1.0; // Handled in birth system
                }
                Action::Trade => {
                    action.progress = 1.0; // Handled in market logic (we'll implement this later)
                }
                Action::Work => {
                    if let Some(tile) = world.tile_at(pos.x, pos.y) {
                        inv.wood += tile.wood * 0.5;
                        inv.stone += tile.stone * 0.5;
                    }
                    action.progress = 1.0;
                }
                _ => { action.progress = 1.0; }
            }
        }
    }
}
