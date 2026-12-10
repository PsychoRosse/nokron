use {crate::Entity, std::panic::Location, thiserror::Error};

#[derive(Error, Debug)]
pub enum EntityAllocatorError {
    #[error("Entity capacity exhausted at {location}")]
    CapacityExhausted {
        location: &'static Location<'static>,
    },

    #[error("Entity {entity:?} is not alive at {location}")]
    EntityNotAlive {
        entity: Entity,
        location: &'static Location<'static>,
    },
}
