use crate::{ApplicationError, EventLoopError, WindowError};

#[derive(Debug)]
pub enum WindowApplicationError {
    EventLoop(EventLoopError),
    Window(WindowError),
    Application(ApplicationError),
}
