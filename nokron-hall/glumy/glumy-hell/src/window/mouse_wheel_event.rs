use math::MouseScroll;

#[derive(Debug, Clone, Copy)]
pub struct MouseWheelEvent {
    scroll: MouseScroll,
}

impl MouseWheelEvent {
    #[inline]
    #[must_use]
    pub fn from_mouse_scroll(scroll: MouseScroll) -> Self {
        Self { scroll }
    }

    #[inline]
    #[must_use]
    pub const fn scroll(&self) -> MouseScroll {
        self.scroll
    }
}
