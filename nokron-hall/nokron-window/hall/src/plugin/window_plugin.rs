use crate::{InputPlugin, TimePlugin, WindowEventPlugin};

use ecs::{Plugin, Registry};

pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, registry: &mut Registry) {
        registry
            .has_plugin(TimePlugin)
            .has_plugin(WindowEventPlugin)
            .has_plugin(InputPlugin);
    }
}
