use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::{Duration, Instant};

pub struct LogWatcher {
    path: String,
    last_read_pos: u64,
    last_trigger_time: Instant,
    cooldown: Duration,
}

impl LogWatcher {
    pub fn new(path: String) -> Self {
        let pos = Path::new(&path).metadata().map(|m| m.len()).unwrap_or(0);
        Self {
            path,
            last_read_pos: pos,
            last_trigger_time: Instant::now() - Duration::from_secs(60),
            cooldown: Duration::from_secs(3),
        }
    }

    pub fn check_for_portal(&mut self) -> bool {
        if self.last_trigger_time.elapsed() < self.cooldown {
            return false;
        }

        if let Ok(mut file) = File::open(&self.path) {
            if file.seek(SeekFrom::Start(self.last_read_pos)).is_ok() {
                let mut buffer = String::new();
                if file.read_to_string(&mut buffer).is_ok() {
                    self.last_read_pos += buffer.len() as u64;
                    if buffer.to_lowercase().contains("portal") {
                        self.last_trigger_time = Instant::now();
                        return true;
                    }
                }
            }
        }
        false
    }
}
