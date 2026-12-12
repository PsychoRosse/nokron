use {ecs::Unique, math::MouseScroll};

#[derive(Unique, Debug, Clone, Copy)]
pub struct MouseWheelEvent {
    scroll: MouseScroll,
}

impl MouseWheelEvent {
    pub fn from_mouse_scroll(scroll: MouseScroll) -> Self {
        Self { scroll }
    }

    pub fn scroll(&self) -> MouseScroll {
        self.scroll
    }
}
