use ecs::{PreUpdateStage, UniqueViewMut};

use crate::Time;

use {
    ecs::{Plugin, Scene},
    std::time::{Duration, Instant},
};

pub struct TimePlugin;

impl Plugin for TimePlugin {
    fn build(&self, scene: &mut Scene) {
        scene.has_res(Time::default());
        scene.has_system(PreUpdateStage, time_system);
    }
}

fn time_system(mut time: UniqueViewMut<Time>) {
    let now = Instant::now();

    let raw_delta = now
        .checked_duration_since(time.last)
        .unwrap_or(Duration::ZERO);

    let elapsed = now
        .checked_duration_since(time.startup)
        .unwrap_or(Duration::ZERO);

    time.last = now;

    time.delta = raw_delta.as_secs_f32().min(time.max_delta);
    time.elapsed = elapsed.as_secs_f32();
}
