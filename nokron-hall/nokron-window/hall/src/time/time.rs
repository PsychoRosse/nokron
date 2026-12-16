use std::time::Instant;

#[derive(Debug)]
pub struct Time {
    pub(crate) startup: Instant,
    pub(crate) last: Instant,
    pub(crate) delta: f32,
    pub(crate) elapsed: f32,
    pub(crate) max_delta: f32,
}

impl Default for Time {
    fn default() -> Self {
        let now = Instant::now();

        Self {
            startup: now,
            last: now,

            delta: 0.0,
            elapsed: 0.0,
            max_delta: Self::DEFAULT_MAX_DELTA,
        }
    }
}

impl Time {
    pub const DEFAULT_MAX_DELTA: f32 = 0.2;
}

impl Time {
    pub fn delta(&self) -> f32 {
        self.delta
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn max_delta(&self) -> f32 {
        self.max_delta
    }

    pub fn set_max_delta(&mut self, max_delta: f32) -> bool {
        if !max_delta.is_finite() || max_delta < 0.0 {
            return false;
        }

        self.max_delta = max_delta;
        self.delta = self.delta.min(max_delta);

        true
    }
}
