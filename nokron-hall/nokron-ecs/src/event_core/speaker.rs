use crate::{Event, EventBuffer, EventBufferError, Scene, SystemParam, SystemParamError};

use std::panic::Location;

pub struct Speaker<'w, E: Event> {
    buffer: &'w EventBuffer<E>,
}

impl<'w, E: Event> Speaker<'w, E> {
    pub(crate) fn new(buffer: &'w EventBuffer<E>) -> Self {
        Self { buffer }
    }
}

impl<E: Event> Speaker<'_, E> {
    pub fn send(&self, event: E) -> Result<(), EventBufferError> {
        self.buffer.send(event)
    }
}

impl<E: Event> SystemParam for Speaker<'_, E> {
    type Item<'w> = Speaker<'w, E>;

    fn init(scene: &mut Scene) {
        scene.register_event::<E>();
    }

    #[track_caller]
    fn fetch(scene: &Scene) -> Result<Self::Item<'_>, SystemParamError> {
        let location = Location::caller();

        let buffer = scene
            .get_event::<E>()?
            .ok_or(SystemParamError::EventNotRegistered {
                event: std::any::type_name::<E>(),
                location,
            })?;

        Ok(Speaker::new(buffer))
    }
}
