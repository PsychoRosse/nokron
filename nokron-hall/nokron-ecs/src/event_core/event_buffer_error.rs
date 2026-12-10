use std::{
    cell::{BorrowError, BorrowMutError},
    panic::Location,
};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum EventBufferError {
    #[error("Failed to borrow event buffer `{event}` at {location}: {source}")]
    Borrow {
        event: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowError,
    },

    #[error("Failed to mutably borrow event buffer `{event}` at {location}: {source}")]
    BorrowMut {
        event: &'static str,
        location: &'static Location<'static>,
        #[source]
        source: BorrowMutError,
    },
}
