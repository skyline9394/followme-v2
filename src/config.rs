use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Config {
    pub leader_name: String,
    pub target_window_title: String,
    pub auto_focus: bool,
    pub mirror_p2: bool,
    pub follow_distance_meters: f32,
    pub full_speed_meters: f32,
    pub catchup_roll_meters: f32,
    pub yield_distance_meters: f32,
    pub pixels_per_meter: f32,
    pub crop_size: u32,
    pub font_size_px: u32,
    pub similarity_threshold: f32,
    pub name_y_offset_px: f32,
    pub client_txt_path: String,
    pub portal_interact_delay_ms: u64,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}
