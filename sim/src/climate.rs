use crate::world::World;

pub fn climate_tick(world: &mut World, tick: u64) {
    let ticks_per_year = 365.0 * 24.0;
    let season_factor = ((tick as f32 / ticks_per_year) * std::f32::consts::TAU).sin();
    let season_offset = season_factor * 8.0; // ±8°C seasonal variation

    let w = world.width as usize;
    let h = world.height as usize;
    
    // Long-term temperature drift
    let year_drift = (tick as f32 / (ticks_per_year * 100.0)) * 0.5;

    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let tile = &mut world.tiles[i];

            // Latitude temperature (center = equatorial)
            let lat_factor = 1.0 - (y as f32 / h as f32 - 0.5).abs() * 2.0;
            let base_temp = lat_factor * 35.0 - 5.0; // -5°C to 30°C range
            let elev_penalty = tile.elevation * 15.0; // High altitude = colder

            tile.temperature = base_temp - elev_penalty + season_offset + year_drift;

            // Humidity advection (simplified)
            if tile.is_river || tile.biome == crate::world::Biome::Ocean {
                tile.humidity = (tile.humidity + 0.01).min(1.0);
            } else if tile.temperature > 25.0 {
                tile.humidity = (tile.humidity - 0.005).max(0.0);
            }

            // Precipitation from humidity
            let carrying_capacity = (0.1 + 0.9 * (tile.temperature / 40.0).clamp(0.0, 1.0)).max(0.05);
            if tile.humidity > carrying_capacity {
                tile.rainfall = (tile.humidity - carrying_capacity) * 5.0;
                tile.humidity = carrying_capacity;
            }
        }
    }
}
