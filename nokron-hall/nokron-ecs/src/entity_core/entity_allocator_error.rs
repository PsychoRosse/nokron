use crate::Entity;

use {std::panic::Location, thiserror::Error};

#[derive(Error, Debug)]
pub enum EntityAllocatorError {
    #[error(
        "Entity capacity exhausted\n\
        \t\tLocation: {location}"
    )]
    CapacityExhausted {
        location: &'static Location<'static>,
    },
    #[error(
        "Entity is not alive\n\
        \t\tEntity: {entity:?}\n\
        \t\t\tLocation: {location}"
    )]
    EntityNotAlive {
        entity: Entity,
        location: &'static Location<'static>,
    },
}
