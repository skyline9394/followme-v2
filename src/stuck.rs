pub struct StuckDetector {
    last_distance: f32,
    stuck_timer: f32,
    is_stuck: bool,
    recovery_timer: f32,
}

impl StuckDetector {
    pub fn new() -> Self {
        Self {
            last_distance: 0.0,
            stuck_timer: 0.0,
            is_stuck: false,
            recovery_timer: 0.0,
        }
    }

    /// Call this every frame. Returns `true` if the bot should perform a recovery action (e.g., jump/dodge).
    pub fn update(&mut self, current_distance: f32, delta_time: f32) -> bool {
        if self.is_stuck {
            self.recovery_timer -= delta_time;
            if self.recovery_timer <= 0.0 {
                self.is_stuck = false;
                self.stuck_timer = 0.0;
            }
            return true;
        }

        // If we are moving closer to the leader (by at least 0.5m), reset the stuck timer
        if current_distance < self.last_distance - 0.5 {
            self.stuck_timer = 0.0;
        } else {
            self.stuck_timer += delta_time;
        }

        self.last_distance = current_distance;

        // If we haven't moved closer for 2.0 seconds, we are stuck!
        if self.stuck_timer > 2.0 {
            self.is_stuck = true;
            self.recovery_timer = 1.5; // Recover for 1.5 seconds
            return true;
        }

        false
    }
}
