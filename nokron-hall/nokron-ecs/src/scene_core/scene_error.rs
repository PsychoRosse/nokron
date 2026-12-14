use crate::{EntityAllocatorError, SystemParamError};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneError {
    #[error(transparent)]
    Entity(#[from] EntityAllocatorError),
    #[error(transparent)]
    System(#[from] SystemParamError),
}
