use std::{
    cell::{BorrowError, BorrowMutError},
    panic::Location,
};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ComponentRegistryError {
    #[error("Failed to immutably borrow `{component}` at {location}: {source}")]
    Borrow {
        component: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowError,
    },

    #[error("Failed to mutably borrow `{component}` at {location}: {source}")]
    BorrowMut {
        component: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowMutError,
    },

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
