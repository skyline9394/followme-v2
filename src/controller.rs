use rand::Rng;
use std::rc::Rc;
use std::time::Duration;
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

pub struct GameController {
    target: Xbox360Wired,
    gamepad: XGamepad,
}

impl GameController {
    pub fn new() -> Self {
        // Use Rc to share the client connection with the target
        let client = Rc::new(Client::connect().expect("Failed to connect to ViGEm"));
        let mut target = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);

        target.plugin().expect("Failed to plugin target");
        target.wait_ready().expect("Target not ready");

        Self {
            target,
            gamepad: XGamepad::default(),
        }
    }

    /// Sets the left stick with built-in humanization (jitter)
    pub fn set_movement(&mut self, x: f32, y: f32) {
        let mut rng = rand::thread_rng();
        // Add up to 5% jitter to make it look human
        let final_x = (x + rng.gen_range(-0.05..=0.05)).clamp(-1.0, 1.0);
        let final_y = (y + rng.gen_range(-0.05..=0.05)).clamp(-1.0, 1.0);

        // XGamepad expects i16 for thumbsticks, range is -32768 to 32767
        self.gamepad.thumb_lx = (final_x * 32767.0) as i16;
        self.gamepad.thumb_ly = (final_y * 32767.0) as i16;

        let _ = self.target.update(&self.gamepad);
    }

    /// Takes a u16 button flag (e.g., XButtons::A)
    pub fn press_button(&mut self, button: u16) {
        self.gamepad.buttons = XButtons { raw: self.gamepad.buttons.raw | button };
        let _ = self.target.update(&self.gamepad);
    }

    pub fn release_button(&mut self, button: u16) {
        self.gamepad.buttons = XButtons { raw: self.gamepad.buttons.raw & !button };
        let _ = self.target.update(&self.gamepad);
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
