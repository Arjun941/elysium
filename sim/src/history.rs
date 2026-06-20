use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    AgentDeath,
    AgentBirth,
    SettlementFounded,
    SettlementUpgraded,
    ResourceDepleted,
    ClimateShift,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub tick: u64,
    pub description: String,
    pub event_type: EventType,
}

#[derive(Debug)]
pub struct HistoryLog {
    pub events: Vec<HistoryEvent>,
    pub max_events: usize,
}

impl HistoryLog {
    pub fn new() -> Self {
        HistoryLog { events: Vec::new(), max_events: 1000 }
    }

    pub fn log(&mut self, tick: u64, description: String, event_type: EventType) {
        self.events.push(HistoryEvent { tick, description, event_type });
        if self.events.len() > self.max_events {
            self.events.remove(0);
        }
    }

    pub fn detect_events(&mut self, ecs: &hecs::World, world: &crate::world::World, tick: u64) {
        // Check for large population changes
        let agent_count = ecs.query::<&crate::agents::Identity>().iter().count();
        if agent_count == 0 {
            let already_logged = self.events.iter().any(|e| e.description == "All agents have perished.");
            if !already_logged {
                self.log(tick, "All agents have perished.".to_string(), EventType::Custom);
            }
        }

        // Check for settlement milestones
        for s in &world.settlements {
            if s.founded_tick == tick {
                self.log(tick,
                    format!("{} was founded at ({:.0},{:.0})", s.name, s.x, s.y),
                    EventType::SettlementFounded);
            }
        }

        // Climate events
        let avg_temp = world.tiles.iter().map(|t| t.temperature).sum::<f32>() / world.tiles.len() as f32;
        if tick % 8760 == 0 && tick > 0 {
            self.log(tick,
                format!("Year {} ended. Avg temperature: {:.1}°C", tick / 8760, avg_temp),
                EventType::ClimateShift);
        }
    }
}
