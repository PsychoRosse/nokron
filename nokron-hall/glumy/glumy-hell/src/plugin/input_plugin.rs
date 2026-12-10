use crate::Input;

use ecs::{Plugin, PostUpdateStage, PreUpdateStage, Scene};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, scene: &mut Scene) {
        let _ = scene.insert_res(Input::default());

        scene
            .has_system(PreUpdateStage, Input::pre_input_system)
            .has_system(PreUpdateStage, Input::update_input_time)
            .has_system(PostUpdateStage, Input::post_input_system);
    }
}
