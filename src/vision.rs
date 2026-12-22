use crate::config::Config;
use std::time::Instant;
use xcap::Window;

pub struct VisionTracker {
    pub config: Config,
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

    pub fn get_leader_offset(&mut self) -> (f32, f32, bool) {
        let windows = Window::all().unwrap_or_default();
        let game_window = windows.into_iter().find(|w| {
            w.title().contains(&self.config.target_window_title)
        });

        if let Some(window) = game_window {
            if let Ok(dyn_img) = window.capture_image() {
                // Use .width() and .height() directly to avoid trait import issues
                let width = dyn_img.width() as f32;
                let height = dyn_img.height() as f32;

                // Simulated offset for testing (replace with actual pixel matching later)
                let simulated_find_x = (width / 2.0) + 50.0;
                let simulated_find_y = height - 100.0;

                let offset_x = simulated_find_x - (width / 2.0);
                let offset_y = simulated_find_y - (height - 50.0);

                self.last_valid_offset_x = offset_x;
                self.last_valid_offset_y = offset_y;
                self.last_seen_time = Instant::now();

                return (offset_x, offset_y, true);
            }
        }

        (self.last_valid_offset_x, self.last_valid_offset_y, false)
    }

    pub fn pixels_to_meters(&self, pixels: f32) -> f32 {
        pixels / self.config.pixels_per_meter
    }
}
