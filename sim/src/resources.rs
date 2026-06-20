use crate::world::World;

pub fn resource_tick(world: &mut World, tick: u64) {
    // Resources regenerate slowly, modified by agent activity
    let regen_rate = if tick % 100 == 0 { 0.01 } else { return };
    
    for tile in world.tiles.iter_mut() {
        // Vegetation-based resources regenerate
        tile.wood = (tile.wood + regen_rate * tile.vegetation_density).min(1.0);
        tile.wildlife = (tile.wildlife + regen_rate * tile.vegetation_density * 0.5).min(1.0);
        tile.fish = (tile.fish + regen_rate * tile.water_availability * 0.8).min(1.0);
        
        // Soil fertility slowly improves with rain
        tile.fertility = (tile.fertility + regen_rate * tile.rainfall * 0.3).min(1.0);
        
        // Agent activity depletes resources (already handled by action effects)
        // High agent count degrades nearby resources
        if tile.agent_count > 3 {
            let depletion = (tile.agent_count as f32 - 3.0) * 0.0005;
            tile.wood = (tile.wood - depletion).max(0.0);
            tile.wildlife = (tile.wildlife - depletion * 0.5).max(0.0);
        }
    }
}
