use std::panic::Location;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ResourceRegistryError {
    #[error("Resource type mismatch for `{resource}` at {location}")]
    TypeMismatch {
        resource: &'static str,
        location: &'static Location<'static>,
    },
}
