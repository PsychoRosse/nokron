use std::{
    cell::{BorrowError, BorrowMutError},
    panic::Location,
};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ResourceRegistryError {
    #[error("Failed to borrow resource `{resource}` at {location}: {source}")]
    Borrow {
        resource: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowError,
    },

    #[error("Failed to mutably borrow resource `{resource}` at {location}: {source}")]
    BorrowMut {
        resource: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowMutError,
    },

    #[error("Resource type mismatch for `{resource}` at {location}")]
    TypeMismatch {
        resource: &'static str,
        location: &'static Location<'static>,
    },
}
