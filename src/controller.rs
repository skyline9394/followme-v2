use rand::Rng;
use std::time::Duration;

pub struct GameController {
    // Note: Adjust these types based on your exact vigem-client version
    client: vigem_client::Client,
    target: vigem_client::targets::Xbox360Wired,
}

impl GameController {
    pub fn new() -> Self {
        let mut client = vigem_client::Client::connect().expect("Failed to connect to ViGEm");
        let target = client.plugin(vigem_client::TargetId::Xbox360Wired).expect("Failed to plugin target");
        Self { client, target }
    }

    /// Sets the left stick with built-in humanization (jitter)
    pub fn set_movement(&mut self, x: f32, y: f32) {
        let mut rng = rand::thread_rng();
        // Add up to 5% jitter to make it look human
        let final_x = (x + rng.gen_range(-0.05..=0.05)).clamp(-1.0, 1.0);
        let final_y = (y + rng.gen_range(-0.05..=0.05)).clamp(-1.0, 1.0);

        // Update virtual controller (method names may vary slightly by vigem-client version)
        self.target.set_value(vigem_client::XGamepad::LeftThumbX, final_x);
        self.target.set_value(vigem_client::XGamepad::LeftThumbY, final_y);
        self.target.update();
    }

    pub fn press_button(&mut self, button: vigem_client::XButtons) {
        self.target.set_button_state(button, true);
        self.target.update();
    }

    pub fn release_button(&mut self, button: vigem_client::XButtons) {
        self.target.set_button_state(button, false);
        self.target.update();
    }
}

/// Randomizes a delay in milliseconds (e.g., base 600ms ± 150ms)
pub fn randomize_delay(base_ms: u64, variance_ms: u64) -> Duration {
    let mut rng = rand::thread_rng();
    let variance = rng.gen_range(0..=variance_ms);
    let actual_ms = if rng.gen_bool(0.5) {
        base_ms.saturating_sub(variance)
    } else {
        base_ms + variance
    };
    Duration::from_millis(actual_ms)
}
