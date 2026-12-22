use crate::config::Config;
use image::GenericImageView; // <-- REQUIRED for .dimensions() to work in image 0.25
use std::time::Instant;
use xcap::Window;

pub struct VisionTracker {
    config: Config,
    last_valid_offset_x: f32,
    last_valid_offset_y: f32,
    last_seen_time: Instant,
}

impl VisionTracker {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            last_valid_offset_x: 0.0,
            last_valid_offset_y: 0.0,
            last_seen_time: Instant::now(),
        }
    }

    /// Captures the screen and calculates the distance/offset to the leader.
    /// Returns (offset_x_pixels, offset_y_pixels, is_visible)
    pub fn get_leader_offset(&mut self) -> (f32, f32, bool) {
        // 1. Find the game window
        let windows = Window::all().unwrap_or_default();
        let game_window = windows.into_iter().find(|w| {
            w.title().contains(&self.config.target_window_title)
        });

        if let Some(window) = game_window {
            // 2. Capture the screen (xcap returns image::DynamicImage directly)
            if let Ok(dyn_img) = window.capture_image() {
                // 3. Get dimensions (works now because of GenericImageView import)
                let (width, height) = dyn_img.dimensions();
                
                // 4. Define Region of Interest (ROI)
                let crop_w = self.config.crop_size;
                let crop_h = self.config.crop_size;
                let _start_x = (width / 2).saturating_sub(crop_w / 2);
                let _start_y = height.saturating_sub(crop_h).saturating_sub(self.config.name_y_offset_px as u32);

                // TODO: Insert actual pixel-matching logic here.
                // For now, we simulate finding the leader slightly off-center
                // to prove the controller and stuck detection work.
                let simulated_find_x = (width / 2) as f32 + 50.0; // 50 pixels right
                let simulated_find_y = (height - 100) as f32;

                let offset_x = simulated_find_x - (width / 2) as f32;
                let offset_y = simulated_find_y - (height - 50) as f32;

                self.last_valid_offset_x = offset_x;
                self.last_valid_offset_y = offset_y;
                self.last_seen_time = Instant::now();

                return (offset_x, offset_y, true);
            }
        }

        // Fallback to last known position if window not found
        (self.last_valid_offset_x, self.last_valid_offset_y, false)
    }

    pub fn pixels_to_meters(&self, pixels: f32) -> f32 {
        pixels / self.config.pixels_per_meter
    }
}
