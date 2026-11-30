use std::time::{Duration, Instant};

#[allow(dead_code)]
pub struct Time {
    start_time: Instant,
    last_frame: Instant,
    delta_time: f32,
    elapsed_time: f32,
    frame_count: u64,

    fps: f32,
    fps_timer: Instant,
    fps_frame_count: u64,
}

#[allow(dead_code)]
impl Time {
    pub fn new() -> Self {
        let now = Instant::now();

        Self {
            start_time: now,
            last_frame: now,
            delta_time: 0.0,
            elapsed_time: 0.0,
            frame_count: 0,

            fps: 0.0,
            fps_timer: now,
            fps_frame_count: 0,
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();

        self.delta_time = now
            .duration_since(self.last_frame)
            .as_secs_f32();

        self.elapsed_time = now
            .duration_since(self.start_time)
            .as_secs_f32();

        self.last_frame = now;
        self.frame_count += 1;
        self.fps_frame_count += 1;

        let fps_elapsed = now.duration_since(self.fps_timer);

        if fps_elapsed >= Duration::from_millis(500) {
            self.fps = self.fps_frame_count as f32
                / fps_elapsed.as_secs_f32();

            self.fps_frame_count = 0;
            self.fps_timer = now;
        }
    }

    pub fn delta_time(&self) -> f32 {
        self.delta_time
    }

    pub fn elapsed_time(&self) -> f32 {
        self.elapsed_time
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn fps(&self) -> f32 {
        self.fps
    }
}