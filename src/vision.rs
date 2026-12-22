use crate::config::Config;
use image::RgbaImage;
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

    /// Returns (offset_x, offset_y, is_visible, debug_crop_image)
    pub fn get_leader_offset(&mut self) -> (f32, f32, bool, Option<RgbaImage>) {
        let windows = Window::all().unwrap_or_default();
        let game_window = windows
            .into_iter()
            .find(|w| w.title().contains(&self.config.target_window_title));

        if let Some(window) = game_window {
            if let Ok(dyn_img) = window.capture_image() {
                let width = dyn_img.width() as f32;
                let height = dyn_img.height() as f32;
                let center_x = width / 2.0;
                let center_y = height / 2.0;

                let roi_half_w = self.config.crop_size as f32 / 2.0;
                let roi_h = self.config.crop_size as f32;

                let roi_x_start = (center_x - roi_half_w).max(0.0) as u32;
                let roi_x_end = (center_x + roi_half_w).min(width) as u32;
                let roi_y_end = (center_y - self.config.name_y_offset_px).max(0.0) as u32;
                let roi_y_start = (roi_y_end as f32 - roi_h).max(0.0) as u32;

                let mut sum_x = 0.0;
                let mut sum_y = 0.0;
                let mut count = 0;

                let target_r = 255.0;
                let target_g = 255.0;
                let target_b = 255.0;
                let max_distance = 441.67;

                for y in roi_y_start..roi_y_end {
                    for x in roi_x_start..roi_x_end {
                        let pixel = dyn_img.get_pixel(x, y);
                        let r = pixel[0] as f32;
                        let g = pixel[1] as f32;
                        let b = pixel[2] as f32;

                        let dr = r - target_r;
                        let dg = g - target_g;
                        let db = b - target_b;
                        let distance = (dr * dr + dg * dg + db * db).sqrt();
                        let similarity = 1.0 - (distance / max_distance);

                        if similarity > self.config.similarity_threshold {
                            sum_x += x as f32;
                            sum_y += y as f32;
                            count += 1;
                        }
                    }
                }

                let crop_w = roi_x_end - roi_x_start;
                let crop_h = roi_y_end - roi_y_start;
                let crop_img =
                    image::imageops::crop_imm(&dyn_img, roi_x_start, roi_y_start, crop_w, crop_h)
                        .to_image();

                if count > 20 {
                    let centroid_x = sum_x / count as f32;
                    let centroid_y = sum_y / count as f32;
                    let offset_x = centroid_x - center_x;
                    let offset_y = centroid_y - center_y;

                    self.last_valid_offset_x = offset_x;
                    self.last_valid_offset_y = offset_y;
                    self.last_seen_time = Instant::now();

                    return (offset_x, offset_y, true, Some(crop_img));
                }

                return (
                    self.last_valid_offset_x,
                    self.last_valid_offset_y,
                    false,
                    Some(crop_img),
                );
            }
        }
        (
            self.last_valid_offset_x,
            self.last_valid_offset_y,
            false,
            None,
        )
    }

    pub fn pixels_to_meters(&self, pixels: f32) -> f32 {
        pixels / self.config.pixels_per_meter
    }
}
