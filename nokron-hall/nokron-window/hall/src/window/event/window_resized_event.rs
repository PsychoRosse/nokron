use math::Extent;

#[derive(Debug, Clone, Copy)]
pub struct WindowResizedEvent {
    size: Extent,
}

impl WindowResizedEvent {
    pub fn new(size: Extent) -> Self {
        Self { size }
    }
}

impl WindowResizedEvent {
    pub fn size(&self) -> Extent {
        self.size
    }
}
