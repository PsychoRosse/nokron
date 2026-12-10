#[derive(Debug, Clone, Copy)]
pub struct SurfaceTarget {
    raw_display: raw_window_handle::RawDisplayHandle,
    raw_window: raw_window_handle::RawWindowHandle,
}

impl SurfaceTarget {
    pub fn new(
        raw_display: raw_window_handle::RawDisplayHandle,
        raw_window: raw_window_handle::RawWindowHandle,
    ) -> Self {
        Self {
            raw_display,
            raw_window,
        }
    }
}

impl SurfaceTarget {
    pub fn raw_display(&self) -> raw_window_handle::RawDisplayHandle {
        self.raw_display
    }

    pub fn raw_window(&self) -> raw_window_handle::RawWindowHandle {
        self.raw_window
    }
}
