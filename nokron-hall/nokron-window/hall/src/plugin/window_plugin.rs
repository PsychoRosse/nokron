use crate::{InputPlugin, TimePlugin, WindowEventPlugin};

use ecs::{Plugin, PluginRegistry, Scene, Scheduler};

pub struct WindowPlugin;

impl Plugin for WindowPlugin {
    fn build(&self, scene: &mut Scene, scheduler: &mut Scheduler, plugins: &mut PluginRegistry) {
        plugins
            .has_plugin(TimePlugin, scene, scheduler, plugins)
            .has_plugin(WindowEventPlugin, scene, scheduler, plugins)
            .has_plugin(InputPlugin, scene, scheduler, plugins);
    }
}
