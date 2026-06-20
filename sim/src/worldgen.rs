use fastnoise_lite::{FastNoiseLite, NoiseType, FractalType};
use crate::world::{World, Tile, Biome};
use rand::Rng;

pub fn generate_world(width: u32, height: u32, seed: u32, rng: &mut impl Rng) -> World {
    let mut world = World::new(width, height);

    // --- Elevation ---
    let mut elev_noise = FastNoiseLite::with_seed(seed as i32);
    elev_noise.set_noise_type(Some(NoiseType::OpenSimplex2));
    elev_noise.set_fractal_type(Some(FractalType::FBm));
    elev_noise.set_fractal_octaves(Some(6));
    elev_noise.set_fractal_lacunarity(Some(2.0));
    elev_noise.set_fractal_gain(Some(0.5));
    elev_noise.set_frequency(Some(0.003));

    // --- Temperature (latitude-based + noise) ---
    let mut temp_noise = FastNoiseLite::with_seed((seed + 1000) as i32);
    temp_noise.set_noise_type(Some(NoiseType::OpenSimplex2));
    temp_noise.set_frequency(Some(0.005));

    // --- Rainfall ---
    let mut rain_noise = FastNoiseLite::with_seed((seed + 2000) as i32);
    rain_noise.set_noise_type(Some(NoiseType::OpenSimplex2));
    rain_noise.set_fractal_type(Some(FractalType::FBm));
    rain_noise.set_fractal_octaves(Some(4));
    rain_noise.set_frequency(Some(0.004));

    let w = width as f32;
    let h = height as f32;

    // Step 1: Sample raw noise
    let mut elevations: Vec<f32> = vec![0.0; (width * height) as usize];
    let mut temperatures: Vec<f32> = vec![0.0; (width * height) as usize];
    let mut rainfalls: Vec<f32> = vec![0.0; (width * height) as usize];

    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) as usize;
            let fx = x as f32;
            let fy = y as f32;

            // Elevation: blend with radial gradient (island shape)
            let raw_elev = elev_noise.get_noise_2d(fx, fy);
            let cx = (fx / w - 0.5) * 2.0;
            let cy = (fy / h - 0.5) * 2.0;
            let dist = (cx * cx + cy * cy).sqrt().min(1.0);
            let island_falloff = 1.0 - dist * dist;
            elevations[i] = (raw_elev * 0.5 + 0.5) * island_falloff;

            // Temperature: hotter at center (equator), cooler at edges
            let lat_temp = 1.0 - (fy / h - 0.5).abs() * 2.0;
            let temp_noise_val = temp_noise.get_noise_2d(fx, fy) * 0.3;
            temperatures[i] = (lat_temp + temp_noise_val).clamp(0.0, 1.0);

            // Rainfall
            let rain_raw = rain_noise.get_noise_2d(fx, fy);
            rainfalls[i] = (rain_raw * 0.5 + 0.5).clamp(0.0, 1.0);
        }
    }

    // Step 2: Hydraulic erosion (simplified particle-based)
    hydraulic_erosion(&mut elevations, width, height, 15000, rng);

    // Step 3: River tracing (flow accumulation)
    let rivers = trace_rivers(&elevations, width, height);

    // Step 4: Assign biomes + resources
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) as usize;
            let elev = elevations[i];
            let temp = temperatures[i];
            let rain = rainfalls[i];

            let biome = assign_biome(elev, temp, rain, rivers[i]);
            let tile = assign_tile_properties(elev, temp, rain, biome, rivers[i], rng);
            world.tiles[i] = tile;
        }
    }

    world
}

fn hydraulic_erosion(heightmap: &mut Vec<f32>, width: u32, height: u32, iterations: u32, rng: &mut impl Rng) {
    let w = width as usize;
    let h = height as usize;

    for _ in 0..iterations {
        let mut px: f32 = rng.gen::<f32>() * (width - 2) as f32 + 1.0;
        let mut py: f32 = rng.gen::<f32>() * (height - 2) as f32 + 1.0;
        let mut water = 1.0f32;
        let mut sediment = 0.0f32;
        let mut speed = 0.0f32;
        let erosion_rate = 0.3f32;
        let deposition_rate = 0.3f32;
        let evaporation_rate = 0.02f32;
        let min_slope = 0.001f32;

        for _ in 0..64 {
            let ix = px as usize;
            let iy = py as usize;
            if ix < 1 || iy < 1 || ix >= w - 1 || iy >= h - 1 { break; }

            let idx = iy * w + ix;
            let h00 = heightmap[idx];
            let h10 = heightmap[idx + 1];
            let h01 = heightmap[idx + w];

            let grad_x = h10 - h00;
            let grad_y = h01 - h00;
            let slope = (grad_x * grad_x + grad_y * grad_y).sqrt().max(min_slope);

            // Move in direction of steepest descent
            px -= grad_x / slope * 0.8;
            py -= grad_y / slope * 0.8;

            if px < 0.0 || py < 0.0 { break; }

            speed = (speed + slope).min(4.0);
            let capacity = slope * speed * water;
            
            if sediment > capacity {
                let deposit = (sediment - capacity) * deposition_rate;
                sediment -= deposit;
                heightmap[idx] = (heightmap[idx] + deposit).min(1.0);
            } else {
                let erode = (capacity - sediment) * erosion_rate * water;
                sediment += erode;
                heightmap[idx] = (heightmap[idx] - erode).max(0.0);
            }

            water *= 1.0 - evaporation_rate;
            if water < 0.01 { break; }
        }
    }
}

fn trace_rivers(heightmap: &[f32], width: u32, height: u32) -> Vec<bool> {
    let n = (width * height) as usize;
    let mut flow_accum = vec![1u32; n];
    
    // Build drainage direction for each cell
    let mut sorted_by_height: Vec<usize> = (0..n).collect();
    sorted_by_height.sort_by(|&a, &b| heightmap[b].partial_cmp(&heightmap[a]).unwrap());

    for &i in &sorted_by_height {
        let x = (i as u32) % width;
        let y = (i as u32) / width;
        if x == 0 || y == 0 || x == width - 1 || y == height - 1 { continue; }
        
        // Find steepest descent neighbor
        let mut lowest_h = heightmap[i];
        let mut lowest_ni = None;
        for (nx, ny) in neighbors_4_raw(x, y, width, height) {
            let ni = (ny * width + nx) as usize;
            if heightmap[ni] < lowest_h {
                lowest_h = heightmap[ni];
                lowest_ni = Some(ni);
            }
        }
        
        if let Some(ni) = lowest_ni {
            flow_accum[ni] += flow_accum[i];
        }
    }

    // Cells with high flow accumulation become rivers
    let river_threshold = 120u32;
    flow_accum.iter().map(|&f| f >= river_threshold).collect()
}

fn neighbors_4_raw(x: u32, y: u32, width: u32, height: u32) -> Vec<(u32, u32)> {
    let mut r = Vec::new();
    if x > 0 { r.push((x-1, y)); }
    if y > 0 { r.push((x, y-1)); }
    if x + 1 < width { r.push((x+1, y)); }
    if y + 1 < height { r.push((x, y+1)); }
    r
}

fn assign_biome(elev: f32, temp: f32, rain: f32, is_river: bool) -> Biome {
    if is_river { return Biome::River; }
    if elev < 0.1 { return Biome::Ocean; }
    if elev < 0.15 { return Biome::Coast; }
    if elev > 0.75 { return Biome::Mountains; }
    
    // Whittaker biome chart approximation
    if temp < 0.2 { return Biome::Tundra; }
    if temp > 0.7 && rain < 0.25 { return Biome::Desert; }
    if rain > 0.75 && temp > 0.6 { return Biome::Jungle; }
    if rain > 0.55 { return Biome::Forest; }
    if rain > 0.35 { return Biome::Plains; }
    if rain < 0.2 { return Biome::Desert; }
    if rain > 0.5 && temp < 0.4 { return Biome::Wetlands; }
    Biome::Plains
}

fn assign_tile_properties(elev: f32, temp: f32, rain: f32, biome: Biome, is_river: bool, rng: &mut impl Rng) -> Tile {
    let mut noise_jitter = || rng.gen::<f32>() * 0.2 - 0.1;
    
    let (wood, stone, clay, iron, copper, gold, coal, fish, wildlife, fresh_water) = match biome {
        Biome::Ocean | Biome::Coast => (0.0, 0.1, 0.2, 0.0, 0.0, 0.0, 0.0, 0.8, 0.3, 0.9),
        Biome::Plains => (0.1, 0.3, 0.4, 0.2, 0.1, 0.0, 0.1, 0.0, 0.4, 0.3),
        Biome::Forest => (0.9, 0.2, 0.2, 0.2, 0.1, 0.0, 0.0, 0.0, 0.7, 0.4),
        Biome::Jungle => (0.8, 0.1, 0.3, 0.1, 0.1, 0.0, 0.0, 0.1, 0.8, 0.6),
        Biome::Wetlands => (0.3, 0.0, 0.6, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.9),
        Biome::Desert => (0.0, 0.5, 0.1, 0.3, 0.2, 0.1, 0.0, 0.0, 0.1, 0.05),
        Biome::Mountains => (0.2, 0.9, 0.0, 0.7, 0.4, 0.2, 0.5, 0.0, 0.2, 0.5),
        Biome::Tundra => (0.1, 0.4, 0.1, 0.3, 0.2, 0.0, 0.1, 0.1, 0.3, 0.4),
        Biome::River => (0.2, 0.2, 0.5, 0.1, 0.0, 0.0, 0.0, 0.7, 0.4, 1.0),
    };

    let fertility = match biome {
        Biome::Plains => 0.7 + noise_jitter(),
        Biome::Forest => 0.5 + noise_jitter(),
        Biome::Jungle => 0.8 + noise_jitter(),
        Biome::Wetlands => 0.6 + noise_jitter(),
        _ => 0.2 + noise_jitter(),
    };

    let veg_density = match biome {
        Biome::Forest => 0.9,
        Biome::Jungle => 1.0,
        Biome::Plains => 0.5,
        Biome::Wetlands => 0.6,
        Biome::Desert => 0.05,
        Biome::Tundra => 0.2,
        _ => 0.1,
    };

    let soil_quality = (fertility * 0.7 + rain * 0.3).clamp(0.0, 1.0);

    Tile {
        elevation: elev,
        temperature: temp * 40.0 - 10.0, // -10 to 30 celsius range
        rainfall: rain,
        humidity: (rain * 0.7 + 0.1).clamp(0.0, 1.0),
        soil_quality,
        vegetation_density: veg_density,
        water_availability: fresh_water,
        fertility: fertility.clamp(0.0, 1.0),
        biome,
        wood: (wood + noise_jitter()).clamp(0.0, 1.0),
        stone: (stone + noise_jitter()).clamp(0.0, 1.0),
        clay: (clay + noise_jitter()).clamp(0.0, 1.0),
        iron: (iron + noise_jitter()).clamp(0.0, 1.0),
        copper: (copper + noise_jitter()).clamp(0.0, 1.0),
        gold: (gold + noise_jitter() * 0.5).clamp(0.0, 0.3),
        coal: (coal + noise_jitter()).clamp(0.0, 1.0),
        fish: (fish + noise_jitter()).clamp(0.0, 1.0),
        wildlife: (wildlife + noise_jitter()).clamp(0.0, 1.0),
        fresh_water: fresh_water,
        is_river,
        pollution: 0.0,
        agent_count: 0,
    }
}
