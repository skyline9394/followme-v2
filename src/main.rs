#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod controller;
mod stuck;
mod vision;

use config::Config;
use controller::GameController;
use stuck::StuckDetector;
use vision::VisionTracker;
use eframe::egui;
use std::time::Instant;
use vigem_client::XButtons;

struct PoE2FollowerApp {
    config: Config,
    running: bool,
    last_frame: Instant,
    stuck_detector: StuckDetector,
    vision_tracker: Option<VisionTracker>,
    game_controller: Option<GameController>,
    status_message: String,
    save_message: String,
}

impl PoE2FollowerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // --- FIX: Load Chinese Font (Microsoft YaHei) ---
        let mut fonts = egui::FontDefinitions::default();
        let font_path = "C:\\Windows\\Fonts\\msyh.ttc"; // Microsoft YaHei
        if let Ok(font_bytes) = std::fs::read(font_path) {
            fonts.font_data.insert("msyh".to_owned(), egui::FontData::from_owned(font_bytes));
            // Insert at the beginning of the font list so it takes priority
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "msyh".to_owned());
            fonts.families.get_mut(&egui::FontFamily::Monospace).unwrap().insert(0, "msyh".to_owned());
        }
        cc.egui_ctx.set_fonts(fonts);
        // ------------------------------------------------

        let config = Config::load("config.toml").expect("Failed to load config.toml");
        Self {
            config: config.clone(),
            running: false,
            last_frame: Instant::now(),
            stuck_detector: StuckDetector::new(),
            vision_tracker: Some(VisionTracker::new(config)),
            game_controller: Some(GameController::new()),
            status_message: String::from("Ready"),
            save_message: String::new(),
        }
    }
}

impl eframe::App for PoE2FollowerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        // --- RIGHT SIDE PANEL: CONFIGURATION ---
        egui::SidePanel::right("config_panel").show(ctx, |ui| {
            ui.heading("Configuration");
            ui.separator();

            ui.label("Leader Name:");
            ui.text_edit_singleline(&mut self.config.leader_name);

            ui.label("Window Title:");
            ui.text_edit_singleline(&mut self.config.target_window_title);

            ui.separator();
            ui.label("Movement Settings:");
            ui.add(egui::Slider::new(&mut self.config.follow_distance_meters, 1.0..=30.0).text("Follow Dist (m)"));
            ui.add(egui::Slider::new(&mut self.config.full_speed_meters, 5.0..=50.0).text("Full Speed (m)"));
            ui.add(egui::Slider::new(&mut self.config.catchup_roll_meters, 5.0..=50.0).text("Catchup Roll (m)"));
            ui.add(egui::Slider::new(&mut self.config.yield_distance_meters, 1.0..=10.0).text("Yield Dist (m)"));

            ui.separator();
            ui.label("Vision Settings:");
            ui.add(egui::Slider::new(&mut self.config.pixels_per_meter, 1.0..=20.0).text("Pixels/Meter"));
            ui.add(egui::Slider::new(&mut self.config.crop_size, 100..=1000).text("Crop Size (px)"));
            ui.add(egui::Slider::new(&mut self.config.similarity_threshold, 0.1..=0.9).text("Similarity Thresh"));
            ui.add(egui::Slider::new(&mut self.config.name_y_offset_px, 0.0..=100.0).text("Name Y Offset (px)"));

            ui.separator();
            ui.label("Toggles:");
            ui.checkbox(&mut self.config.auto_focus, "Auto Focus");
            ui.checkbox(&mut self.config.mirror_p2, "Mirror P2");

            ui.separator();
            if ui.button("💾 Save to config.toml").clicked() {
                match toml::to_string(&self.config) {
                    Ok(toml_str) => {
                        if let Err(e) = std::fs::write("config.toml", toml_str) {
                            self.save_message = format!("❌ Error: {}", e);
                        } else {
                            self.save_message = "✅ Saved successfully!".to_string();
                        }
                    }
                    Err(e) => self.save_message = format!("❌ Serialize error: {}", e),
                }
            }
            if !self.save_message.is_empty() {
                ui.colored_label(egui::Color32::LIGHT_GREEN, &self.save_message);
            }
        });

        // --- CENTRAL PANEL: STATUS & CONTROLS ---
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PoE 2 Follower v2");

            ui.checkbox(&mut self.running, "Auto-Follow Running");

            ui.separator();
            ui.label(format!("Target: {}", self.config.leader_name));
            ui.label(format!("Follow Distance: {:.1}m", self.config.follow_distance_meters));

            ui.separator();
            ui.label("Status:");

            if self.running {
                ui.colored_label(egui::Color32::GREEN, "● Active");

                if let (Some(vision), Some(controller)) = (&mut self.vision_tracker, &mut self.game_controller) {
                    vision.config = self.config.clone();

                    let (offset_x_px, offset_y_px, _is_visible) = vision.get_leader_offset();

                    let distance_x_m = vision.pixels_to_meters(offset_x_px.abs());
                    let distance_y_m = vision.pixels_to_meters(offset_y_px.abs());
                    let current_distance = (distance_x_m.powi(2) + distance_y_m.powi(2)).sqrt();

                    if self.stuck_detector.update(current_distance, delta_time) {
                        self.status_message = format!("⚠ RECOVERY MODE (Stuck! Dist: {:.1}m)", current_distance);
                        ui.colored_label(egui::Color32::YELLOW, &self.status_message);

                        controller.press_button(XButtons::A);
                        controller.set_movement(0.8, 0.0);
                        controller.release_button(XButtons::A);

                    } else {
                        if current_distance > self.config.follow_distance_meters {
                            self.status_message = format!("✓ Following (Dist: {:.1}m)", current_distance);
                            ui.colored_label(egui::Color32::GREEN, &self.status_message);

                            let magnitude = (current_distance / self.config.full_speed_meters).clamp(0.1, 1.0);
                            let dir_x = (offset_x_px / current_distance.max(0.1)) * magnitude;
                            let dir_y = (offset_y_px / current_distance.max(0.1)) * magnitude;

                            controller.set_movement(dir_x as f32, dir_y as f32);
                        } else {
                            self.status_message = format!("✓ In Position (Dist: {:.1}m)", current_distance);
                            ui.colored_label(egui::Color32::BLUE, &self.status_message);
                            controller.set_movement(0.0, 0.0);
                        }
                    }
                }

                ctx.request_repaint();
            } else {
                self.status_message = String::from("○ Paused");
                ui.colored_label(egui::Color32::GRAY, &self.status_message);

                if let Some(controller) = &mut self.game_controller {
                    controller.set_movement(0.0, 0.0);
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PoE 2 Follower v2",
        options,
        Box::new(|cc| Ok(Box::new(PoE2FollowerApp::new(cc)))),
    )
}
