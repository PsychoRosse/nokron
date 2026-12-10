use crate::EventBufferError;

use {std::panic::Location, thiserror::Error};

#[derive(Error, Debug)]
pub enum EventRegistryError {
    #[error("Event storage type mismatch for `{event}` at {location}")]
    TypeMismatch {
        event: &'static str,
        location: &'static Location<'static>,
    },

    #[error(transparent)]
    Buffer(#[from] EventBufferError),
}
