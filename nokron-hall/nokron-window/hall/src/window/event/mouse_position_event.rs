use {ecs::Unique, math::MousePosition};

#[derive(Unique, Debug, Clone, Copy)]
pub struct MousePositionEvent {
    position: MousePosition,
}

impl MousePositionEvent {
    pub fn new(position: MousePosition) -> Self {
        Self { position }
    }
}

impl MousePositionEvent {
    pub fn position(&self) -> MousePosition {
        self.position
    }
}
