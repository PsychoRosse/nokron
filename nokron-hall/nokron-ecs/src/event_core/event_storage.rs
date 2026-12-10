use crate::EventBufferError;

use std::any::Any;

pub trait EventStorage: Any {
    fn as_any(&self) -> &dyn Any;

    fn update(&self) -> Result<(), EventBufferError>;
}
