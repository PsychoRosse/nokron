use crate::{
    CloseEvent, KeyboardEvent, MouseEvent, MousePositionEvent, MouseWheelEvent, RedrawEvent,
    WindowResizedEvent,
};

use ecs::{Plugin, Registry};

pub struct WindowEventPlugin;

impl Plugin for WindowEventPlugin {
    fn build(&self, registry: &mut Registry) {
        registry
            .reg_event::<CloseEvent>()
            .reg_event::<RedrawEvent>()
            .reg_event::<WindowResizedEvent>();

        registry
            .reg_event::<KeyboardEvent>()
            .reg_event::<MouseEvent>()
            .reg_event::<MousePositionEvent>()
            .reg_event::<MouseWheelEvent>();
    }
}
