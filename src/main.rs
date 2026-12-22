#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod controller;
mod stuck;

use config::Config;
use controller::{GameController, randomize_delay};
use stuck::StuckDetector;
use eframe::egui;
use std::time::Instant;
use vigem_client::XButtons;

struct PoE2FollowerApp {
    config: Config,
    running: bool,
    last_frame: Instant,
    stuck_detector: StuckDetector,
    // Add your vision/log parsing state here later
}

impl PoE2FollowerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load("config.toml").expect("Failed to load config.toml");
        Self {
            config,
            running: false,
            last_frame: Instant::now(),
            stuck_detector: StuckDetector::new(),
        }
    }
}

impl eframe::App for PoE2FollowerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PoE 2 Follower Controller");

            ui.checkbox(&mut self.running, "Auto-Follow Running");

            ui.separator();
            ui.label(format!("Target: {}", self.config.leader_name));
            ui.label(format!("Follow Distance: {}m", self.config.follow_distance_meters));

            ui.separator();
            ui.label("Status:");
            if self.running {
                ui.colored_label(egui::Color32::GREEN, "● Active");

                // --- SIMULATED GAME LOOP LOGIC ---
                // Replace this with your actual distance calculation from vision.rs
                let simulated_current_distance = 10.0;

                if self.stuck_detector.update(simulated_current_distance, delta_time) {
                    ui.colored_label(egui::Color32::YELLOW, "⚠ RECOVERY MODE (Stuck!)");
                    // TODO: Trigger jump/dodge via GameController here
                } else {
                    ui.colored_label(egui::Color32::GREEN, "✓ Following normally");
                    // TODO: Calculate joystick X/Y and apply via GameController
                }

                ctx.request_repaint(); // Keep looping while running
            } else {
                ui.colored_label(egui::Color32::GRAY, "○ Paused");
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PoE 2 Follower",
        options,
        Box::new(|cc| Ok(Box::new(PoE2FollowerApp::new(cc)))),
    )
}
