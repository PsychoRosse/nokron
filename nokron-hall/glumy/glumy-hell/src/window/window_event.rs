use crate::{KeyboardEvent, MouseEvent, MouseWheelEvent, WindowResizedEvent};

use math::MousePosition;

#[derive(Debug, Clone, Copy)]
pub enum WindowEvent {
    CloseRequested,
    RedrawRequested,
    SurfaceResized(WindowResizedEvent),
    KeyboardInput(KeyboardEvent),
    MouseInput(MouseEvent),
    PointerMoved(MousePosition),
    MouseWheel(MouseWheelEvent),
}
