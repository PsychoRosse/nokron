use crate::{InputPlugin, TimePlugin, WindowEventPlugin};

pub use ecs::{Plugin, Scene};

pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, scene: &mut Scene) {
        scene
            .has_plugin(TimePlugin)
            .has_plugin(WindowEventPlugin)
            .has_plugin(InputPlugin);
    }
}
