use crate::{Event, EventBuffer, Scene, SystemParam, SystemParamError, UnsafeScene};

use std::{any::type_name, panic::Location};

pub struct Speaker<'w, E: Event> {
    buffer: &'w mut EventBuffer<E>,
}

impl<'w, E: Event> Speaker<'w, E> {
    pub(crate) fn new(buffer: &'w mut EventBuffer<E>) -> Self {
        Self { buffer }
    }
}

impl<E: Event> Speaker<'_, E> {
    pub fn send(&mut self, event: E) {
        self.buffer.send(event);
    }
}

impl<E: Event> SystemParam for Speaker<'_, E> {
    type Item<'w> = Speaker<'w, E>;

    fn init(scene: &mut Scene) {
        scene.reg_event::<E>();
    }

    #[track_caller]
    fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<Speaker<'w, E>, SystemParamError> {
        let buffer = scene
            .get_event_mut::<E>()
            .ok_or(SystemParamError::EventNotRegistered {
                event: type_name::<E>(),
                location: Location::caller(),
            })?;

        Ok(Speaker::new(buffer))
    }
}
