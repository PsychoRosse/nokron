use crate::{Time, TimeDriver};

use ecs::{Plugin, PreUpdateStage, ResMut, Scene};

pub struct TimePlugin;

impl Plugin for TimePlugin {
    fn build(&self, scene: &mut Scene) {
        let _ = scene.insert_res(Time::default());
        let _ = scene.insert_res(TimeDriver::default());

        scene.has_system(PreUpdateStage, time_system);
    }
}

fn time_system(mut time: ResMut<Time>, mut driver: ResMut<TimeDriver>) {
    let (delta, elapsed) = driver.update();

    time.update(delta, elapsed);
}
