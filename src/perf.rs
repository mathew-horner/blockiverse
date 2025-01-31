use std::time::{Duration, Instant};

#[derive(Default)]
pub struct FpsTracker {
    frames: u32,
    average_delta_time: f64,
}

impl FpsTracker {
    const REPORT_AFTER_FRAME_COUNT: u32 = 50;

    pub fn frame(&mut self, delta_time: Duration) -> Option<f64> {
        let delta_secs = delta_time.as_secs_f64();
        self.average_delta_time = (self.average_delta_time * self.frames as f64 + delta_secs)
            / (self.frames as f64 + 1.0);
        self.frames += 1;

        if self.frames == Self::REPORT_AFTER_FRAME_COUNT {
            let fps = 1.0 / self.average_delta_time;
            self.frames = 0;
            self.average_delta_time = 0.0;
            Some(fps)
        } else {
            None
        }
    }
}

#[cfg(benchmarks)]
pub struct StartupBencher {
    checkpoints: Vec<(&'static str, Instant)>,
}

#[cfg(benchmarks)]
impl StartupBencher {
    pub fn new() -> Self {
        Self { checkpoints: vec![("", Instant::now())] }
    }

    pub fn checkpoint(&mut self, label: &'static str) {
        self.checkpoints.push((label, Instant::now()));
    }

    pub fn report(&self) {
        for idx in 1..self.checkpoints.len() {
            let delta_time = self.checkpoints[idx].1 - self.checkpoints[idx - 1].1;
            log::info!("{}: {delta_time:?}", self.checkpoints[idx].0);
        }
    }
}

pub struct TrackedVec<T> {
    pub label: &'static str,
    pub inner: Vec<T>,
}

impl<T> TrackedVec<T> {
    pub fn new(label: &'static str, inner: Vec<T>) -> Self {
        Self { label, inner }
    }

    pub fn push(&mut self, value: T) {
        let capacity_before = self.inner.capacity();
        self.inner.push(value);
        let capacity_after = self.inner.capacity();
        if capacity_after != capacity_before {
            log::info!("vec {} was resized from {capacity_before} to {capacity_after}", self.label);
        }
    }
}

impl<T> std::ops::Deref for TrackedVec<T> {
    type Target = Vec<T>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
