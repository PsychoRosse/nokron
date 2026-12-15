use {std::panic::Location, thiserror::Error};

#[derive(Error, Debug)]
pub enum SystemParamError {
    #[error(
        "Resource is not found\n\
        \t\tResource: {resource}\n\
        \t\t\tLocation: {location}"
    )]
    ResourceNotFound {
        resource: &'static str,
        location: &'static Location<'static>,
    },
    #[error(
        "Event is not registered\n\
        \t\tEvent: {event}\n\
        \t\t\tLocation: {location}"
    )]
    EventNotRegistered {
        event: &'static str,
        location: &'static Location<'static>,
    },
}
