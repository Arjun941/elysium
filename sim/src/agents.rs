use serde::{Serialize, Deserialize};
use rand::Rng;
use crate::world::World;
use crate::movement::Position;
use crate::needs::Needs;
use crate::utility_ai::CurrentAction;
use crate::world::Biome;
use crate::relationships::Relationships;
use crate::memory::Memory;
use crate::culture::Culture;
use crate::knowledge::Knowledge;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pregnancy {
    pub end_tick: u64,
    pub partner_id: u64,
}

/// Unique identity of an agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub id: u64,
    pub name: String,
    pub sex: String,
    pub age: f32,
    pub birth_tick: u64,
    pub culture_id: u32,
    pub occupation: String,
}

/// Physical state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicalState {
    pub health: f32,
    pub energy: f32,
    pub body_temperature: f32,
    pub fitness: f32,
    pub is_dead: bool,
}

impl Default for PhysicalState {
    fn default() -> Self {
        PhysicalState { health: 1.0, energy: 1.0, body_temperature: 37.0, fitness: 0.5, is_dead: false }
    }
}

/// Big-Five personality (OCEAN model + extras)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    pub openness: f32,
    pub conscientiousness: f32,
    pub extraversion: f32,
    pub agreeableness: f32,
    pub neuroticism: f32,
    pub aggression: f32,
    pub empathy: f32,
    pub curiosity: f32,
    pub risk_tolerance: f32,
    // Need weights derived from personality
    pub hunger_weight: f32,
    pub social_weight: f32,
    pub safety_weight: f32,
    pub curiosity_weight: f32,
}

impl Personality {
    pub fn random(rng: &mut impl Rng) -> Self {
        let extraversion = rng.gen::<f32>();
        let neuroticism = rng.gen::<f32>();
        let curiosity = rng.gen::<f32>();
        Personality {
            openness: rng.gen(),
            conscientiousness: rng.gen(),
            extraversion,
            agreeableness: rng.gen(),
            neuroticism,
            aggression: rng.gen::<f32>() * 0.5,
            empathy: rng.gen(),
            curiosity,
            risk_tolerance: rng.gen(),
            hunger_weight: 1.0 + rng.gen::<f32>() * 0.5,
            social_weight: 0.5 + extraversion * 1.0,
            safety_weight: 0.5 + neuroticism * 0.8,
            curiosity_weight: 0.3 + curiosity * 1.0,
        }
    }
}

/// Skills that improve through use
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skills {
    pub farming: f32,
    pub hunting: f32,
    pub fishing: f32,
    pub crafting: f32,
    pub building: f32,
    pub medicine: f32,
    pub leadership: f32,
    pub trading: f32,
    pub combat: f32,
    pub research: f32,
}

impl Default for Skills {
    fn default() -> Self {
        Skills { farming: 0.0, hunting: 0.0, fishing: 0.0, crafting: 0.0,
                 building: 0.0, medicine: 0.0, leadership: 0.0, trading: 0.0,
                 combat: 0.0, research: 0.0 }
    }
}

/// Simple inventory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub food: f32,
    pub water: f32,
    pub wood: f32,
    pub stone: f32,
    pub coin: f32,
    pub tools: u32,
}

impl Default for Inventory {
    fn default() -> Self {
        Inventory { food: 0.3, water: 0.5, wood: 0.0, stone: 0.0, coin: 10.0, tools: 0 }
    }
}

static MALE_NAMES: &[&str] = &[
    "Aran", "Brek", "Cal", "Dorn", "Elan", "Falk", "Garen", "Holt", "Isen", "Jorn",
    "Kael", "Lorn", "Maren", "Nael", "Orin", "Paen", "Quin", "Rael", "Sorn", "Taren",
    "Ulan", "Vael", "Wren", "Xael", "Yorn", "Zaren",
];
static FEMALE_NAMES: &[&str] = &[
    "Ara", "Brea", "Cali", "Dara", "Ela", "Fara", "Gara", "Hara", "Ila", "Jara",
    "Kala", "Lara", "Mara", "Nara", "Ora", "Para", "Qara", "Rara", "Sara", "Tara",
    "Ula", "Vara", "Wara", "Xara", "Yara", "Zara",
];

pub fn spawn_initial_agents(ecs: &mut hecs::World, world: &mut World, count: u32, rng: &mut impl Rng) {
    // Find good starting tiles (plains/forest near water)
    let good_starts: Vec<(u32, u32)> = (0..world.height)
        .flat_map(|y| (0..world.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let tile = world.get_tile(x, y).unwrap();
            matches!(tile.biome, Biome::Plains | Biome::Forest | Biome::Coast)
                && tile.fresh_water > 0.1
                && tile.is_passable()
        })
        .collect();

    // Pick up to 40 distinct clusters for starting tribes
    let num_tribes = 40.min(good_starts.len().max(1));
    let mut tribe_centers = Vec::new();
    for _ in 0..num_tribes {
        if good_starts.is_empty() {
            tribe_centers.push((world.width / 2, world.height / 2));
        } else {
            let idx = rng.gen_range(0..good_starts.len());
            tribe_centers.push(good_starts[idx]);
        }
    }

    for i in 0..num_tribes {
        let (cx, cy) = tribe_centers[i];
        world.settlements.push(crate::world::Settlement {
            x: cx as f32,
            y: cy as f32,
            name: format!("Tribe Camp {}", i + 1),
            population: 10,
            settlement_type: crate::world::SettlementType::Camp,
            food_supply: 5.0,
            wealth: 0.0,
            founded_tick: 0,
            market: crate::economy::Market::default(),
            leader_id: None,
            leader_name: None,
            influence: 10.0,
        });
    }

    for i in 0..count {
        let (start_x, start_y) = tribe_centers[(i as usize) % num_tribes as usize];

        let sex = if rng.gen_bool(0.5) { "Male" } else { "Female" };
        let name = if sex == "Male" {
            MALE_NAMES[rng.gen_range(0..MALE_NAMES.len())].to_string()
        } else {
            FEMALE_NAMES[rng.gen_range(0..FEMALE_NAMES.len())].to_string()
        };

        let spread = 8.0f32; // Tighter local clustering per tribe
        let x = (start_x as f32 + rng.gen::<f32>() * spread - spread / 2.0)
            .clamp(1.0, (world.width - 2) as f32);
        let y = (start_y as f32 + rng.gen::<f32>() * spread - spread / 2.0)
            .clamp(1.0, (world.height - 2) as f32);

        let occupations = ["Hunter", "Gatherer", "Fisher", "Builder", "Elder"];
        let occupation = occupations[rng.gen_range(0..occupations.len())].to_string();

        ecs.spawn((
            Identity { id: i as u64, name, sex: sex.to_string(),
                       age: rng.gen_range(18.0..45.0), birth_tick: 0, culture_id: 0, occupation },
            PhysicalState::default(),
            Personality::random(rng),
            Skills::default(),
            Inventory::default(),
            Position { x, y, vx: 0.0, vy: 0.0 },
            Needs::default(),
            CurrentAction::default(),
            Relationships::default(),
            Memory::default(),
            Culture::new("Proto-Culture".to_string()),
            Knowledge::default(),
        ));
    }
}

pub fn age_agents(ecs: &mut hecs::World, tick: u64, history: &mut crate::history::HistoryLog) {
    let ticks_per_year = 365 * 24; // 1 sim year = 8760 ticks
    let deaths: Vec<hecs::Entity> = ecs
        .query::<(&mut Identity, &PhysicalState)>()
        .iter()
        .filter_map(|(entity, (id, phys))| {
            if tick % ticks_per_year == 0 {
                // Age increment handled by tick
            }
            if phys.is_dead || id.age > 80.0 + (tick % 20) as f32 {
                Some(entity)
            } else {
                None
            }
        })
        .collect();

    for entity in deaths {
        if let Ok(id) = ecs.get::<&Identity>(entity) {
            history.log(tick, format!("Agent {} died at age {:.0}", id.name, id.age),
                        crate::history::EventType::AgentDeath);
        }
        let _ = ecs.despawn(entity);
    }

    // Increment ages
    let year_fraction = 1.0 / ticks_per_year as f32;
    for (_, id) in ecs.query_mut::<&mut Identity>() {
        id.age += year_fraction;
    }
}

pub fn process_social_interactions(ecs: &mut hecs::World, spatial: &crate::movement::SpatialHash, rng: &mut impl Rng, history: &mut crate::history::HistoryLog, tick: u64) {
    let mut mates_formed = Vec::new();
    let mut new_pregnancies = Vec::new();

    let mut courters = Vec::new();

    // Pass 1: find pairs and potential pregnancies
    for (entity1, (id1, pos1, action1, rels1, inv1)) in ecs.query::<(&Identity, &Position, &CurrentAction, &Relationships, &crate::agents::Inventory)>().iter() {
        if action1.action == crate::utility_ai::Action::CourtMate {
            if !rels1.map.values().any(|r| r.rel_type == crate::relationships::RelationshipType::Mate) {
                courters.push((entity1, id1.id, id1.sex.clone(), pos1.x, pos1.y));
            }
        } else if action1.action == crate::utility_ai::Action::Reproduce && id1.sex == "Female" {
            // Chance to reproduce if food is sufficient
            if inv1.food > 0.5 && rng.gen_bool(0.05) {
                // Determine partner (mate)
                let mate = rels1.map.values().find(|r| r.rel_type == crate::relationships::RelationshipType::Mate);
                let partner_id = if let Some(m) = mate { m.target_id } else { 0 };
                new_pregnancies.push((entity1, partner_id));
            }
        }
    }

    let mut matched = std::collections::HashSet::new();
    for i in 0..courters.len() {
        if matched.contains(&i) { continue; }
        for j in i+1..courters.len() {
            if matched.contains(&j) { continue; }
            let (e1, id1, sex1, x1, y1) = &courters[i];
            let (e2, id2, sex2, x2, y2) = &courters[j];
            if sex1 != sex2 {
                let dist = ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt();
                if dist < 5.0 {
                    mates_formed.push((*e1, *id1, *e2, *id2));
                    matched.insert(i);
                    matched.insert(j);
                    break;
                }
            }
        }
    }

    // Apply mates
    for (e1, id1, e2, id2) in mates_formed {
        if let Ok(mut rels1) = ecs.get::<&mut Relationships>(e1) {
            let r = rels1.get_or_create(id2);
            r.rel_type = crate::relationships::RelationshipType::Mate;
            r.love = 1.0;
        }
        if let Ok(mut rels2) = ecs.get::<&mut Relationships>(e2) {
            let r = rels2.get_or_create(id1);
            r.rel_type = crate::relationships::RelationshipType::Mate;
            r.love = 1.0;
        }
    }

    // Apply pregnancies (make sure not already pregnant)
    for (entity, partner_id) in new_pregnancies {
        if ecs.get::<&Pregnancy>(entity).is_err() {
            let gestation = 270; // 9 months if 1 tick = 1 day
            let _ = ecs.insert_one(entity, Pregnancy { end_tick: tick + gestation, partner_id });
        }
    }
}

pub fn process_pregnancies(ecs: &mut hecs::World, rng: &mut impl Rng, history: &mut crate::history::HistoryLog, tick: u64) {
    let mut births = Vec::new();
    let mut finished = Vec::new();

    for (entity, (id, pos, preg)) in ecs.query::<(&Identity, &Position, &Pregnancy)>().iter() {
        if tick >= preg.end_tick {
            births.push((pos.x, pos.y, id.name.clone(), preg.partner_id, id.culture_id));
            finished.push(entity);
        }
    }

    for entity in finished {
        let _ = ecs.remove_one::<Pregnancy>(entity);
    }

    for (x, y, mother_name, father_id, culture_id) in births {
        let sex = if rng.gen_bool(0.5) { "Male" } else { "Female" };
        let name = format!("Child of {}", mother_name); // Simple naming
        let new_id = rng.gen::<u64>();
        
        ecs.spawn((
            Identity { id: new_id, name: name.clone(), sex: sex.to_string(),
                       age: 0.0, birth_tick: tick, culture_id, occupation: "Child".to_string() },
            crate::agents::PhysicalState::default(),
            crate::agents::Personality::random(rng),
            crate::agents::Skills::default(),
            crate::agents::Inventory::default(),
            Position { x, y, vx: 0.0, vy: 0.0 },
            crate::needs::Needs::default(),
            crate::utility_ai::CurrentAction::default(),
            crate::relationships::Relationships::default(),
            crate::memory::Memory::default(),
            crate::culture::Culture::new("Proto-Culture".to_string()),
            crate::knowledge::Knowledge::default(),
        ));
        
        history.log(tick, format!("{} was born", name), crate::history::EventType::AgentDeath);
    }
}
