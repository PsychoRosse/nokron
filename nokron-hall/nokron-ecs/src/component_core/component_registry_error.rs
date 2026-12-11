use std::panic::Location;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ComponentRegistryError {
    #[error("Component `{component}` is not registered at {location}")]
    NotRegistered {
        component: &'static str,
        location: &'static Location<'static>,
    },

    #[error("Component storage type mismatch for `{component}` at {location}")]
    TypeMismatch {
        component: &'static str,
        location: &'static Location<'static>,
    },
}
