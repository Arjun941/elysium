use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CulturalValues {
    pub martial: f32,       // 0.0 to 1.0 (peaceful to warlike)
    pub spiritual: f32,     // 0.0 to 1.0 (secular to highly religious)
    pub communal: f32,      // 0.0 to 1.0 (individualistic to collectivist)
    pub mercantile: f32,    // 0.0 to 1.0 (subsistence to trade-focused)
    pub exploratory: f32,   // 0.0 to 1.0 (sedentary to nomadic/exploratory)
}

impl Default for CulturalValues {
    fn default() -> Self {
        CulturalValues {
            martial: 0.5,
            spiritual: 0.5,
            communal: 0.5,
            mercantile: 0.5,
            exploratory: 0.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Culture {
    pub culture_id: String,
    pub values: CulturalValues,
    pub generation: u32,
}

impl Culture {
    pub fn new(id: String) -> Self {
        Culture {
            culture_id: id,
            values: CulturalValues::default(),
            generation: 1,
        }
    }

    /// When inheriting culture, values drift slightly
    pub fn inherit(parent: &Culture, rand_variance: [f32; 5]) -> Self {
        Culture {
            culture_id: parent.culture_id.clone(),
            values: CulturalValues {
                martial: (parent.values.martial + rand_variance[0] * 0.05).clamp(0.0, 1.0),
                spiritual: (parent.values.spiritual + rand_variance[1] * 0.05).clamp(0.0, 1.0),
                communal: (parent.values.communal + rand_variance[2] * 0.05).clamp(0.0, 1.0),
                mercantile: (parent.values.mercantile + rand_variance[3] * 0.05).clamp(0.0, 1.0),
                exploratory: (parent.values.exploratory + rand_variance[4] * 0.05).clamp(0.0, 1.0),
            },
            generation: parent.generation + 1,
        }
    }
}
