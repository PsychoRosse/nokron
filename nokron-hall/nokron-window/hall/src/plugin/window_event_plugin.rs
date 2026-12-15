use crate::{
    CloseEvent, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent, RedrawEvent,
    WindowResizedEvent,
};

use ecs::{Plugin, PluginRegistry, Scene, Scheduler};

pub struct WindowEventPlugin;

impl Plugin for WindowEventPlugin {
    fn build(&self, scene: &mut Scene, _: &mut Scheduler, _: &mut PluginRegistry) {
        scene
            .register_event::<CloseEvent>()
            .register_event::<RedrawEvent>()
            .register_event::<WindowResizedEvent>();

        scene
            .register_event::<KeyboardEvent>()
            .register_event::<MouseEvent>()
            .register_event::<MousePositionEvent>()
            .register_event::<MouseWheelEvent>();
    }
}
