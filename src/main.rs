#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod controller;
mod stuck;
mod vision; // <-- NEW MODULE

use config::Config;
use controller::{GameController, randomize_delay};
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
}

impl PoE2FollowerApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load("config.toml").expect("Failed to load config.toml");
        Self {
            config: config.clone(),
            running: false,
            last_frame: Instant::now(),
            stuck_detector: StuckDetector::new(),
            vision_tracker: Some(VisionTracker::new(config)),
            game_controller: Some(GameController::new()),
            status_message: String::from("Ready"),
        }
    }
}

impl eframe::App for PoE2FollowerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PoE 2 Follower v2");
            
            ui.checkbox(&mut self.running, "Auto-Follow Running");
            
            ui.separator();
            ui.label(format!("Target: {}", self.config.leader_name));
            ui.label(format!("Follow Distance: {}m", self.config.follow_distance_meters));
            
            ui.separator();
            ui.label("Status:");
            
            if self.running {
                ui.colored_label(egui::Color32::GREEN, "● Active");
                
                // 1. Get vision data
                if let (Some(vision), Some(controller)) = (&mut self.vision_tracker, &mut self.game_controller) {
                    let (offset_x_px, offset_y_px, is_visible) = vision.get_leader_offset();
                    
                    let distance_x_m = vision.pixels_to_meters(offset_x_px.abs());
                    let distance_y_m = vision.pixels_to_meters(offset_y_px.abs());
                    let current_distance = (distance_x_m.powi(2) + distance_y_m.powi(2)).sqrt();

                    // 2. Check if stuck
                    if self.stuck_detector.update(current_distance, delta_time) {
                        self.status_message = format!("⚠ RECOVERY MODE (Stuck! Dist: {:.1}m)", current_distance);
                        ui.colored_label(egui::Color32::YELLOW, &self.status_message);
                        
                        // Recovery action: Jump and move slightly right
                        controller.press_button(XButtons::A); // Jump
                        controller.set_movement(0.8, 0.0);    // Move right
                        
                        // Release jump after a short randomized delay
                        // Note: In a real loop, you'd manage this with a timer, 
                        // but for simplicity, we release it next frame if not stuck.
                        controller.release_button(XButtons::A);
                        
                    } else {
                        // 3. Normal Following Logic
                        if current_distance > self.config.follow_distance_meters {
                            self.status_message = format!("✓ Following (Dist: {:.1}m)", current_distance);
                            ui.colored_label(egui::Color32::GREEN, &self.status_message);

                            // Calculate joystick values (-1.0 to 1.0)
                            // Normalize by full_speed_meters to get a 0.0 to 1.0 magnitude
                            let magnitude = (current_distance / self.config.full_speed_meters).clamp(0.1, 1.0);
                            
                            let dir_x = (offset_x_px / current_distance.max(0.1)) * magnitude;
                            let dir_y = (offset_y_px / current_distance.max(0.1)) * magnitude; // Note: Y might need inverting depending on screen coords

                            controller.set_movement(dir_x as f32, dir_y as f32);
                        } else {
                            self.status_message = format!("✓ In Position (Dist: {:.1}m)", current_distance);
                            ui.colored_label(egui::Color32::BLUE, &self.status_message);
                            controller.set_movement(0.0, 0.0); // Stop moving
                        }
                    }
                }
                
                ctx.request_repaint(); // Keep looping while running
            } else {
                self.status_message = String::from("○ Paused");
                ui.colored_label(egui::Color32::GRAY, &self.status_message);
                
                // Ensure controller is released when paused
                if let Some(controller) = &mut self.game_controller {
                    controller.set_movement(0.0, 0.0);
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([350.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PoE 2 Follower v2",
        options,
        Box::new(|cc| Ok(Box::new(PoE2FollowerApp::new(cc)))),
    )
}