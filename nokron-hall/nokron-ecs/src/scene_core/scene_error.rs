use crate::{
    ComponentRegistryError, EntityAllocatorError, EventRegistryError, ResourceRegistryError,
    SystemParamError,
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneError {
    #[error(transparent)]
    Entity(#[from] EntityAllocatorError),

    #[error(transparent)]
    Component(#[from] ComponentRegistryError),

    #[error(transparent)]
    Resource(#[from] ResourceRegistryError),

    #[error(transparent)]
    Event(#[from] EventRegistryError),

    #[error(transparent)]
    System(#[from] SystemParamError),
}
