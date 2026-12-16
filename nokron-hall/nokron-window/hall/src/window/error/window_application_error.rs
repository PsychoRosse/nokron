use crate::{ApplicationError, EventLoopError, WindowError};

#[derive(Debug, Clone, Copy)]
pub enum WindowApplicationError {
    EventLoop(EventLoopError),
    Window(WindowError),
    Application(ApplicationError),
}
