use {std::panic::Location, thiserror::Error};

#[derive(Error, Debug)]
pub enum SystemParamError {
    #[error("Resource `{resource}` not found at {location}")]
    ResourceNotFound {
        resource: &'static str,
        location: &'static Location<'static>,
    },
    #[error("Event `{event}` is not registered at {location}")]
    EventNotRegistered {
        event: &'static str,
        location: &'static Location<'static>,
    },
}
