use math::Extent;

#[derive(Debug, Clone, Copy)]
pub struct WindowResizedEvent {
    size: Extent,
}

impl WindowResizedEvent {
    #[inline]
    #[must_use]
    pub fn new(size: Extent) -> Self {
        Self { size }
    }
}

impl WindowResizedEvent {
    #[inline]
    #[must_use]
    pub fn size(&self) -> Extent {
        self.size
    }
}
