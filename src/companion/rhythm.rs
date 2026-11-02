#[derive(Default)]
pub struct Rhythm {
    ready_at: f64,
}

impl Rhythm {
    pub fn next_ready(&self) -> f64 {
        self.ready_at
    }
    pub fn ready(&self, now: f64) -> bool {
        now >= self.ready_at
    }
    pub fn settle(&mut self, now: f64, quiet: f64) {
        self.ready_at = now + quiet.max(45.);
    }
    pub fn hold(&mut self, elapsed: f64) {
        self.ready_at += elapsed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_attention_and_menu_time_leave_a_real_quiet_gap() {
        let mut rhythm = Rhythm::default();
        rhythm.settle(10., 60.);
        assert!(!rhythm.ready(69.));
        rhythm.hold(20.);
        assert!(!rhythm.ready(89.));
        assert!(rhythm.ready(90.));
        rhythm.settle(100., 5.);
        assert!(!rhythm.ready(144.));
    }
}
